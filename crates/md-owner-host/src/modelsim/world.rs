//! Owner unit: md-p58-sim
//! The simulated world: the server handle, the households with their owner and driver devices (each a real `OwnerSim` or `DriverSim` over
//! a `FaultTransport` and a key file), the light reference model, and the household's setup (sign-up, invites, joins, acceptance, wages).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, Instant};

use md_client::ClientError;
use md_types::ids::{DeviceId, HouseholdId};
use serde_json::{Value, json};

use super::book::PropBook;
use super::faults::{FaultTransport, Link, Shared};
use super::ops::Spec;
use crate::driver_sim::DriverSim;
use crate::file_key_store::FileKeyStore;
use crate::owner_sim::OwnerSim;
use crate::sim::{SimError, id_of_name, now_ms};

pub type Owner = OwnerSim<FaultTransport, FileKeyStore>;
pub type Driver = DriverSim<FaultTransport, FileKeyStore>;

/// How the server is restarted by the simulation: a function that returns when the server is back.
pub type RestartHook = Arc<dyn Fn() -> Result<(), String> + Send + Sync>;

/// The server under test: its URL, its clock when the run controls it (time-travel mode), and how it is restarted.
#[derive(Clone)]
pub struct SimServer {
    pub url: String,
    /// The shared fake clock of the in-process server, Unix milliseconds. `None` in wall mode.
    pub clock: Option<Arc<AtomicI64>>,
    pub restart: Option<RestartHook>,
}

impl SimServer {
    pub fn now_ms(&self) -> i64 {
        self.clock.as_ref().map_or_else(now_ms, |c| c.load(Ordering::SeqCst))
    }

    pub fn can_travel(&self) -> bool {
        self.clock.is_some()
    }

    /// Moves the fake clock forward. Returns false when there is none.
    pub fn advance(&self, ms: i64) -> bool {
        match &self.clock {
            Some(c) => {
                c.fetch_add(ms, Ordering::SeqCst);
                true
            }
            None => false,
        }
    }
}

/// What every household of a run needs from outside.
pub struct Env {
    pub server: SimServer,
    pub shared: Arc<Shared>,
    pub data_dir: PathBuf,
    /// Time-travel mode: the fake clock moves this much after every operation.
    pub step_ms: i64,
    pub seed: u64,
    /// A deliberately broken property (a test only): the model is told one paisa too much of wages, so SP2 must fail.
    pub sabotage: bool,
}

// ---- calls with retry ----------------------------------------------------------------------------------------------------------

pub enum Call<R> {
    Ok(R),
    /// The device is offline: the call waits.
    Offline,
    /// The network failed and went on failing: the call waits.
    Down(String),
    /// The product answered with a refusal or an error that is not the network's.
    Refused(SimError),
}

const WINDOW_BUDGET: Duration = Duration::from_secs(120);

/// Runs `f` and tries it again while the failure is the network's: briefly outside a restart window, for up to two minutes inside one.
pub fn call<R>(env: &Env, link: &Link, mut f: impl FnMut() -> Result<R, SimError>) -> Call<R> {
    let began = Instant::now();
    let mut tries = 0u32;
    loop {
        if link.is_offline() {
            return Call::Offline;
        }
        match f() {
            Ok(v) => return Call::Ok(v),
            Err(e) if e.is_unavailable() => {
                if link.is_offline() {
                    return Call::Offline;
                }
                tries += 1;
                let allowed = env.shared.windows.failing_allowed_now();
                if (allowed && began.elapsed() > WINDOW_BUDGET) || (!allowed && tries >= 3) {
                    return Call::Down(e.to_string());
                }
                std::thread::sleep(Duration::from_millis(if allowed { 250 } else { 40 }));
            }
            Err(e) => return Call::Refused(e),
        }
    }
}

/// True when the failure is the server saying the session no longer holds (the token life ran out after a jump of the clock).
pub fn is_auth(e: &SimError) -> bool {
    matches!(e, SimError::Client(ClientError::Status(401 | 403))) || matches!(e, SimError::Cycle(c) if { let t = c.to_string(); t.contains("status 401") || t.contains("status 403") })
}

// ---- the devices ---------------------------------------------------------------------------------------------------------------

pub struct OwnerDev {
    pub sim: Owner,
    pub link: Arc<Link>,
    pub folder: PathBuf,
    pub key: PathBuf,
}

pub struct DriverSlot {
    pub sim: Driver,
    pub link: Arc<Link>,
    pub folder: PathBuf,
    pub key: PathBuf,
    pub who: String,
    pub device: DeviceId,
    /// The driver's own clock minus the server's, in ms (PLAN 4.3: 0, +-30 s, +-5 min, +3 h).
    pub offset_ms: i64,
    pub last_at: i64,
    /// When this device was opened (the driver sim counts elapsed time from it).
    pub started_ms: i64,
    /// Records this device has written (what the model expects its chain to hold).
    pub written: u64,
    pub terms_written: bool,
    pub accepted: bool,
    pub on_duty: bool,
    /// Operations of the household the device stays offline for.
    pub offline_left: u32,
    /// Chain lengths at which the device was restarted (SP8 checks the monotonic field between them).
    pub restart_marks: Vec<u64>,
    pub instance: u32,
    pub errand: BTreeMap<u32, u8>,
    pub errand_next: u32,
    /// The session no longer holds (an expired token after a jump of the clock): the device takes no more operations.
    pub stale: bool,
}

impl DriverSlot {
    /// The time of this device's next record: the server's time plus its offset, never going back.
    pub fn next_at(&mut self, server_now: i64, step: i64) -> i64 {
        let at = server_now.saturating_add(self.offset_ms).max(self.last_at.saturating_add(step));
        self.last_at = at;
        at
    }
}

// ---- the model -----------------------------------------------------------------------------------------------------------------

/// What the household should hold, by independent arithmetic (never a call to the pay function).
#[derive(Clone, Debug, Default)]
pub struct Model {
    /// Net of the drivers' wages-payable account (credits minus debits), in paisa.
    pub wages_payable: i64,
    /// Rows the pay book should list.
    pub pay_rows: u64,
    /// Flags confirmed as a deduction (their ids), and the deduction rows by flag.
    pub deductions: BTreeMap<u128, u128>,
    pub withdrawn: BTreeSet<u128>,
    /// The code the last valid join used, and the wrong tries spent on the live invite.
    pub used_code: Option<String>,
    /// Joins whose terms were written but whose profile is not accepted yet.
    pub pending_joins: u32,
    /// Unknown outcomes (an owner command that ended with the network down): the exact money checks wait.
    pub uncertain_money: u32,
    pub errand_seen: u32,
    /// The server time at which the last find session was opened, if one was.
    pub find_started: Option<i64>,
}

pub struct Hh {
    pub index: usize,
    pub spec: Spec,
    pub id: Option<HouseholdId>,
    pub owner: Option<OwnerDev>,
    pub drivers: Vec<DriverSlot>,
    pub model: Model,
    pub setup_error: Option<String>,
    pub strays: u32,
    /// Duty flags seen overlapping (SP10): drivers on duty at once.
    pub max_on_duty: usize,
    pub two_owner_noted: bool,
    /// The owner's session no longer holds (see `DriverSlot::stale`).
    pub owner_stale: bool,
}

pub const WAGES_SETUP_RUPEES: u32 = 50_000;
pub const DEDUCTION_RUPEES: i64 = 500;
pub const PAISA: i64 = 100;
const ZONE_LAT_E7: i32 = 247_000_000;
const ZONE_LON_E7: i32 = 673_000_000;

pub fn fix_json(lat_e7: i32, lon_e7: i32, accuracy: u16, mock: bool) -> Value {
    json!({ "position": { "lat_e7": lat_e7, "lon_e7": lon_e7 }, "accuracy_m": accuracy, "is_mock": mock, "provider": 1 })
}

pub fn home_fix(accuracy: u16, mock: bool) -> Value {
    fix_json(ZONE_LAT_E7, ZONE_LON_E7, accuracy, mock)
}

impl Hh {
    pub fn new(index: usize, spec: Spec) -> Self {
        Self {
            index,
            spec,
            id: None,
            owner: None,
            drivers: Vec::new(),
            model: Model::default(),
            setup_error: None,
            strays: 0,
            max_on_duty: 0,
            two_owner_noted: false,
            owner_stale: false,
        }
    }

    fn base(&self, env: &Env) -> PathBuf {
        env.data_dir.join(format!("h{:03}", self.index))
    }

    pub fn who_owner(&self) -> String {
        format!("h{}-owner", self.index)
    }

    /// Opens a driver device in a folder of its own (a stray device is one that is not a member of the household).
    pub fn open_driver(&self, env: &Env, name: &str, link: Option<Arc<Link>>) -> Result<(Driver, Arc<Link>, PathBuf, PathBuf), SimError> {
        let folder = self.base(env).join(name);
        let key = folder.with_extension("key");
        let who = format!("h{}-{name}", self.index);
        let link = link.unwrap_or_else(|| Link::new(&who));
        let net = FaultTransport::new(&env.server.url, link.clone(), env.shared.clone());
        let sim = Driver::open(&folder, net, FileKeyStore::new(&key))?;
        Ok((sim, link, folder, key))
    }

    fn fail_setup(&mut self, book: &mut PropBook, text: String) {
        book.fail("SETUP", format!("household {}: {text}", self.index));
        self.setup_error = Some(text);
    }

    /// Sign-up, the checklist template, and every driver joined, accepted and paid wages (PLAN 4.1). Failures are recorded and the household stays inert.
    pub fn setup(&mut self, env: &Env, book: &mut PropBook) {
        let who = self.who_owner();
        let base = self.base(env).join("owner");
        let key = base.with_extension("key");
        let link = Link::new(&who);
        let net = FaultTransport::new(&env.server.url, link.clone(), env.shared.clone());
        let mut sim = match Owner::open(&base, net, FileKeyStore::new(&key)) {
            Ok(s) => s,
            Err(e) => return self.fail_setup(book, format!("owner open: {e}")),
        };
        match call(env, &link, || sim.sign_up()) {
            Call::Ok(_) => {}
            Call::Refused(e) => return self.fail_setup(book, format!("owner sign-up refused: {e}")),
            Call::Offline | Call::Down(_) => return self.fail_setup(book, "owner sign-up: the server did not answer".to_owned()),
        }
        self.id = sim.household();
        let template = id_of_name(&format!("sim-checklist-{}-{}", env.seed, self.index)).as_u128();
        let steps = [(1u8, "Tyres are fine".to_owned()), (1, "Fuel is enough".to_owned())];
        match call(env, &link, || sim.publish_template(template, "Morning check", &steps)) {
            Call::Ok(()) => {}
            Call::Refused(e) => return self.fail_setup(book, format!("checklist refused: {e}")),
            Call::Offline | Call::Down(_) => return self.fail_setup(book, "checklist: the server did not answer".to_owned()),
        }
        self.owner = Some(OwnerDev { sim, link, folder: base, key });
        for k in 0..usize::from(self.spec.drivers) {
            if let Err(e) = self.join_and_accept(env, book, k) {
                return self.fail_setup(book, e);
            }
        }
        // Wages for every driver, so a deduction or a payout has something to take from.
        if env.sabotage {
            self.model.wages_payable += 1;
        }
        for k in 0..self.drivers.len() {
            let Some(driver) = self.drivers.get(k).map(|d| d.device) else { continue };
            let id = id_of_name(&format!("wages-{}-{}-{k}", env.seed, self.index)).as_u128();
            let Some(o) = self.owner.as_mut() else { continue };
            let link = o.link.clone();
            match call(env, &link, || o.sim.post_wages(driver, id, i64::from(WAGES_SETUP_RUPEES) * PAISA, "wages")) {
                Call::Ok(()) => {
                    self.model.wages_payable += i64::from(WAGES_SETUP_RUPEES) * PAISA;
                    self.model.pay_rows += 1;
                }
                Call::Refused(e) => return self.fail_setup(book, format!("wages refused: {e}")),
                Call::Offline | Call::Down(_) => return self.fail_setup(book, "wages: the server did not answer".to_owned()),
            }
        }
    }

    /// One new driver: the owner's invite, the device enrols, writes its terms, uploads; then the owner accepts. Used by setup.
    fn join_and_accept(&mut self, env: &Env, book: &mut PropBook, k: usize) -> Result<(), String> {
        self.join_new(env, book, &format!("driver{k}")).map_err(|e| format!("join of driver {k}: {e}"))?;
        self.accept_pending(env, book).map_err(|e| format!("acceptance of driver {k}: {e}"))
    }

    /// An invite, a fresh device that enrols with it, its terms, contract and consents written and uploaded. The slot is added unaccepted.
    pub fn join_new(&mut self, env: &Env, book: &mut PropBook, name: &str) -> Result<usize, String> {
        let code = self.make_invite(env)?;
        let (mut sim, link, folder, key) = self.open_driver(env, name, None).map_err(|e| e.to_string())?;
        match call(env, &link, || sim.enrol(&code)) {
            Call::Ok(()) => {}
            Call::Refused(e) => return Err(format!("enrol refused: {e}")),
            Call::Offline | Call::Down(_) => return Err("enrol: the server did not answer".to_owned()),
        }
        self.finish_join(env, book, name, sim, link, folder, key, code)
    }

    /// The owner makes an invite and the server names its code.
    pub fn make_invite(&mut self, env: &Env) -> Result<String, String> {
        let owner = self.owner.as_mut().ok_or("no owner")?;
        let olink = owner.link.clone();
        match call(env, &olink, || owner.sim.invite()) {
            Call::Ok(c) => Ok(c),
            Call::Refused(e) => Err(format!("invite refused: {e}")),
            Call::Offline | Call::Down(_) => Err("invite: the server did not answer".to_owned()),
        }
    }

    /// A device that has enrolled becomes a driver of the household: its slot, and its terms written.
    #[allow(clippy::too_many_arguments)]
    pub fn finish_join(&mut self, env: &Env, book: &mut PropBook, name: &str, sim: Driver, link: Arc<Link>, folder: PathBuf, key: PathBuf, code: String) -> Result<usize, String> {
        let device = sim.device_id().map_err(|e| e.to_string())?;
        self.model.used_code = Some(code);
        let who = format!("h{}-{name}", self.index);
        let mut slot = DriverSlot {
            sim,
            link,
            folder,
            key,
            who,
            device,
            offset_ms: 0,
            last_at: 0,
            started_ms: now_ms(),
            written: 0,
            terms_written: false,
            accepted: false,
            on_duty: false,
            offline_left: 0,
            restart_marks: Vec::new(),
            instance: 0,
            errand: BTreeMap::new(),
            errand_next: 0,
            stale: false,
        };
        self.write_terms(env, &mut slot)?;
        self.model.pending_joins += 1;
        self.drivers.push(slot);
        let _ = book;
        Ok(self.drivers.len() - 1)
    }

    /// Terms, contract and the two consents of the ordinary day, then an upload.
    pub fn write_terms(&self, env: &Env, slot: &mut DriverSlot) -> Result<(), String> {
        let steps: [(&str, Value); 4] = [
            ("terms_accept", json!({})),
            ("contract_sign", json!({})),
            ("consent_decide", json!({ "purpose": 0, "given": true })),
            ("consent_decide", json!({ "purpose": 6, "given": true })),
        ];
        for (writer, args) in steps {
            slot.driver_write(env, writer, &args).map_err(|e| format!("{writer}: {e}"))?;
        }
        slot.terms_written = true;
        match call(env, &slot.link.clone(), || slot.sim.upload()) {
            Call::Ok(_) | Call::Offline | Call::Down(_) => Ok(()),
            Call::Refused(e) => Err(format!("upload: {e}")),
        }
    }

    /// The owner pulls, sees the pending profiles and approves each (`decide`); the drivers whose terms came earlier become accepted.
    pub fn accept_pending(&mut self, env: &Env, book: &mut PropBook) -> Result<(), String> {
        let owner = self.owner.as_mut().ok_or("no owner")?;
        let link = owner.link.clone();
        match call(env, &link, || owner.sim.sync()) {
            Call::Ok(_) => {}
            Call::Refused(e) => return Err(format!("sync refused: {e}")),
            Call::Offline | Call::Down(_) => return Err("sync: the server did not answer".to_owned()),
        }
        let pending: Vec<String> = owner.sim.replica().home2.decisions.iter().filter(|d| d.status == md_owner::replica::DecisionStatus::Pending).map(|d| d.id.clone()).collect();
        for id in pending {
            let command = json!({ "cmd": "decide", "id": id, "outcome": "approve" });
            match call(env, &link, || owner.sim.handle(&command)) {
                Call::Ok(answer) if answer.get("ok") == Some(&Value::Bool(true)) => {}
                Call::Ok(answer) if answer.get("error").and_then(Value::as_str) == Some("already_decided") => {}
                Call::Ok(answer) => return Err(format!("decide refused: {answer}")),
                Call::Refused(e) => return Err(format!("decide: {e}")),
                Call::Offline | Call::Down(_) => return Err("decide: the server did not answer".to_owned()),
            }
        }
        let _ = call(env, &link, || owner.sim.sync());
        for slot in &mut self.drivers {
            if slot.terms_written {
                slot.accepted = true;
            }
        }
        self.model.pending_joins = 0;
        let _ = book;
        Ok(())
    }
}

impl DriverSlot {
    /// One driver writer at this device's next time. The model's count of the device's records moves only when the writer wrote.
    pub fn driver_write(&mut self, env: &Env, writer: &str, args: &Value) -> Result<(), String> {
        let at = self.next_at(env.server.now_ms(), 1_000);
        let link = self.link.clone();
        match call(env, &link, || self.sim.write(writer, args, at)) {
            Call::Ok(()) => {
                // `duty_start_check` writes nothing. A parked fix with no usable trail writes nothing either (the writer answers
                // false); the model cannot know that without the writer's rule, so for it alone the chain's own length says.
                if writer == "write_parked_fix" {
                    let held = self.sim.device().records_of(self.device).map_or(self.written, |r| r.len() as u64);
                    self.written = held;
                } else if writer != "duty_start_check" {
                    self.written += 1;
                }
                Ok(())
            }
            Call::Refused(e) => Err(e.to_string()),
            Call::Offline | Call::Down(_) => Err("the device could not reach the server for a read it needed".to_owned()),
        }
    }
}
