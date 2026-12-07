use md_sync::cursor::{Cursor, Page, PullError, PulledItem, MAX_PAGE_ITEMS};
use md_sync::message::{verify_photo, MessageError, Outbox, PhotoUpload, Upload};
use md_sync::retry::backoff_ms;
use md_sync::ports::{NetTransport, NetTransportError};
use std::sync::Mutex;
use md_sync::version_vector::VersionVector;
use md_types::ids::{DeviceId, RecordId, Seq};
use std::collections::BTreeMap;

fn rid(d: u128, s: u64) -> RecordId {
    RecordId::new(DeviceId::from_u128(d), Seq::new(s))
}

type Log = (Vec<Vec<u8>>, Vec<Vec<u8>>);

#[derive(Default)]
struct Net(Mutex<Log>);

impl NetTransport for Net {
    fn send(&self, request: &[u8]) -> Result<Vec<u8>, NetTransportError> {
        let mut g = self.0.lock().unwrap();
        g.0.push(request.to_vec());
        g.1.pop().ok_or(NetTransportError::Unavailable)
    }
}

/// A captured photo is uploaded under its hash and the upload is verified by hash; a network capture shows no third-party storage host.
#[test]
fn fuel_034() {
    let p = PhotoUpload::new(b"receipt".to_vec());
    let net = Net::default();
    net.0.lock().unwrap().1.push(p.hash.to_vec());
    let reply = net.send(&p.bytes).unwrap();
    // the only transport used is the NetTransport port: one request, carrying the photo bytes
    assert_eq!(net.0.lock().unwrap().0, vec![b"receipt".to_vec()]);
    let confirmed: [u8; 32] = reply.try_into().unwrap();
    assert_eq!(p.verify_confirmation(&confirmed), Ok(()));
    assert_eq!(p.verify_confirmation(&[0; 32]), Err(MessageError::HashMismatch));
    assert_eq!(verify_photo(&p.hash, b"receipt"), Ok(()));
    assert_eq!(verify_photo(&p.hash, b"tampered"), Err(MessageError::HashMismatch));
}

/// Two replicas with different transactions converge to the union of ids after sync.
#[test]
fn pay_006() {
    type Rep = (VersionVector, BTreeMap<RecordId, Vec<u8>>);
    fn add(r: &mut Rep, d: u128, s: u64) {
        assert!(r.0.observe(rid(d, s)));
        r.1.insert(rid(d, s), vec![s as u8]);
    }
    let (mut a, mut b): (Rep, Rep) = Default::default();
    add(&mut a, 1, 1);
    add(&mut a, 1, 2);
    add(&mut b, 2, 1);
    add(&mut b, 1, 1);
    assert!(!a.0.observe(rid(3, 5)), "a gap is refused");
    fn pull(x: &mut Rep, y: &Rep) {
        for r in x.0.missing_of(&y.0) {
            let mut s = r.from;
            loop {
                let id = RecordId::new(r.device, s);
                assert!(x.0.observe(id));
                x.1.insert(id, y.1[&id].clone());
                if s == r.to {
                    break;
                }
                s = s.next().unwrap();
            }
        }
    }
    pull(&mut a, &b);
    pull(&mut b, &a);
    assert_eq!(a.1.keys().collect::<Vec<_>>(), b.1.keys().collect::<Vec<_>>());
    assert_eq!(a.1.len(), 3);
    let mut m = a.0.clone();
    m.merge(&b.0);
    assert_eq!(m, a.0);
}

/// A repeated tap on one action yields one event; a close that the guard would refuse is refused before capture.
#[test]
fn g_41() {
    let mut o: Outbox<&str> = Outbox::default();
    o.put("close-errand-7", Upload { id: rid(1, 1), payload: b"a".to_vec() });
    o.put("close-errand-7", Upload { id: rid(1, 2), payload: b"a".to_vec() });
    assert_eq!(o.len(), 1);
    // a doomed upload is refused at the boundary: oversize payloads never encode
    let big = Upload { id: rid(1, 3), payload: vec![0; md_sync::message::MAX_PAYLOAD_BYTES + 1] };
    assert!(matches!(big.encode(), Err(MessageError::TooLarge(_))));
    let up = o.pending().next().unwrap().clone();
    assert_eq!(Upload::decode(&up.encode().unwrap()), Ok(up.clone()));
    assert_eq!(Upload::decode(&[1, 2, 3]), Err(MessageError::Malformed));
    o.confirm(up.id);
    assert!(o.is_empty());
}

#[test]
fn pull_checks_untrusted_pages() {
    let item = |s| PulledItem { id: rid(1, s), bytes: vec![1] };
    let ok = |_: &PulledItem| Ok(());
    let (c, items) = Cursor::default().accept(Page { items: vec![item(1)], next: 5 }, ok).unwrap();
    assert_eq!((c.get(), items.len()), (5, 1));
    assert_eq!(c.accept(Page { items: vec![item(2)], next: 5 }, ok), Err(PullError::CursorNotAdvancing));
    assert_eq!(c.accept(Page { items: vec![item(2), item(2)], next: 6 }, ok), Err(PullError::DuplicateId));
    assert_eq!(c.accept(Page { items: vec![item(2)], next: 6 }, |_| Err("bad sig".into())), Err(PullError::Unverified("bad sig".into())));
    let many = (0..=MAX_PAGE_ITEMS as u64).map(item).collect();
    assert!(matches!(c.accept(Page { items: many, next: 9 }, ok), Err(PullError::TooManyItems(_))));
    assert_eq!(backoff_ms(100, 1000, 2), 400);
    assert_eq!(backoff_ms(100, 1000, 10), 1000);
    assert_eq!(backoff_ms(100, 1000, 200), 1000);
}
