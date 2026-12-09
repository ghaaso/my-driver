/* =====================================================================
   My Driver owner-UI prototype: stand-in data (one Lahore household,
   one driver, one car) and the view builders behind MD_FFI.query().

   PROTOTYPE ONLY. Urdu text is a DRAFT for layout; not reviewed.
   Classic script, global `MD_STANDIN`. Loaded after data/ffi-stub.js.
   Pages never call this file; they call MD_FFI.query(viewId, params).

   CONVENTIONS (UI-PLAN B4.3)
   - t = {en, ur}.  Money = integer PKR.  Times = ISO strings, +05:00.
   - Any field may be null = "not known yet": render neutral, never 0.
   - Extra fields beyond B4.3 are listed below as "(extra)".
   - Snapshots: fresh, midSetup, ordinaryDay, urgentFlag, payday.
     Clock: ordinaryDay/urgentFlag/midSetup 2026-12-08 (Tue), payday 2026-12-31 (Thu).
   - Item ids: flags f-*, decisions dec-*, payments pm-*, trips tr-*,
     errands er-*, checklist runs cr-*, vehicle v-1, places p-*, shifts sh-1.
   - Flag kind groups of LR 1.4a (all present across snapshots; flag.group):
     location, integrity, fuel, face, workflow, driving, consent, money, payDoc.
   - Statuses of flags: open, prompted, confirmed, dismissed, waived.
   - Links: go = [pageId, params].

   VIEW SHAPES (query ids)  -- B4.3 fixed ones repeated, the rest as built
   home        {mode:'setup'|'day', today:{state,place,verdict,lateMin,lastSyncMin,neutral},
                needs:{urgent,daily,record,top:{kind,text:t,id,tier,go}|null},
                emergency:{kind:'accident'|'breakdown'|'other',time,place,phone}|null,
                driver:{name,joined,whatsapp,phone}, money:{waiting,worst:'none'|'within'|'past'|'notReceived',
                payday:{step,steps:[t]}|null}, setup:<setup> (extra, always present), offline:bool (extra)}
                today.state: 'off'|'rest'|'moving'|'stopped'|'waiting'|'notStarted'|'openPastCap'|'unknown'
                today.verdict: 'present'|'late'|'pending'|null  (null/neutral when unknown)
   setup       {steps:[{id,title:t,sub:t,state:'done'|'available'|'waiting'|'blocked',page,params,notNeeded?}],done,total}
                ids in chain order: signup, invite, profile, contract, places, shifts, vehicle, pay, face
   inbox       {urgent:[item],daily:[item],record:[item]}  item={id,kind,group?,title:t,time,status,tier,go}
                counts per tier of open items are in home.needs; closed flags stay in "record".
   flag        {id,kind,group,title:t,grade:'hard'|'soft',level,eligible,amount,rule:t,status,tier,time}
   evidence    {flagId,records:[{time,label:t,value}],proofs:{integrity,witnessed,chainOk},
                photos:[{label:t,src?,hash}],readings:[{label:t,typed,read}],explanation:t,fuel?:{...}}
   decision    {id,type,title:t,who,time,evidence:[{label:t,value,photo?}],level?,version?,acts:[{outcome,label:t,kind}],
                resolved?:bool (extra; true once decided)}
   find        {mode:'live'|'close'|'lowAccuracy'|'noFix'|'ended',bearingDeg,distanceMin,distanceMax,
                ownAccM,driverAccM,parked?:{photo?,level},secondsLeft,whatsapp,phone(extra)}
   errand      {id|null,places:[{id,name}],at,state:null|'requested'|'accepted'|'en_route'|'at_place'|'waiting'|'done'|'abandoned'|'cancelled',
                steps:[{at,state}],place:{id,name}|null (extra),canCancel:bool (extra),list:[{id,placeName,at,state}] (extra)}
   setup-signup {role:null|'owner'|'driver',passkey:bool,done:bool}
   setup-invite {code,secondsLeft,state:'live'|'expired'|'used',driverJoined:bool}   (secondsLeft counts down in real time)
   setup-face   {state:'notNeeded'|'codeLive'|'enrolled'|'failed',code,secondsLeft,mode,steps:[t]}
   setup-all    same as setup
   day         {date,today,events:[{time,kind,title:t,sub,mark:'ok'|'warn'|'urgent'|'info'|'neutral',go?}],evidenceCount}
   month       {month,days:[{date,cls,lateData}],counts:{cls:n},archived:bool,fetched:bool(extra),lateDataCount(extra)}
                cls: present|late|noShow|rest|holiday|leave|absent|half|presentLate|orderViolation|null(future)
                archived months (older than 90 days) have days:[] until handle('fetch_archive',{month}).
   trip        {id,start,end,stops:[{time,place,waitingMin}],km,partial,method:{matched,interpolated,unmatched},purpose,passengers}
   live        {onDuty,point:{lat,lng}|null,accM,ageSec,place(extra)}
   driving     {week,score,prevScores:[4],metrics:[{key,label:t,value,avg4w,unit}] (9),biggest:key}
   face-checks {today:{state},list:[{date,time,state}],gaps14}
   checklist-run {id,title:t,pausePoint,state:'done'|'done_with_gaps'|'missed'|'in_progress',date(extra),
                steps:[{label:t,type:'yesno'|'number'|'photo'|'text',answer,photo?,required,missing}]}
   money       {period:{from,to,paySoFar},payday:{step,steps:[t]}|null,waiting:[<payment>],
                balances:{advances,loans,float},statement:'notSent'|'confirmed'|'notConfirmed'}
   payrun      {period,step:0-4,hours:{total,flags:[{kind,n}] (8 kinds),openDuty},lines:[{label:t,amount,source}],
                net(extra),revision,stale,outcome:'pending'|'paid'|'partlyPaid'|'voided'|'held',steps:[t](extra),holdReason?}
   payments    {waiting:[<payment>],done:[<payment>]}
   payment     {id,kind,method,amount,date,ref,steps:[{at,label:t,state:'done'|'current'|'todo'}],
                answer:'pending'|'past'|'notReceived'|'received'|'handedOver'|'postedNoAck'|'voided',
                receipt:{hash,photo}|null,acts:[{id,label:t}] (evidence|void|post)}
   record-payment {kinds:[9 ids],kindLabels:{id:t},methods:['bank','raast','wallet','cash'],
                payTo:{iban,raast,ref,masked,mismatch},proposal:{amount,date,ref,crops?:[{field,label:t}]}|null}
                masked = payee's masked account; mismatch=true shows the PAY-043 warning (true in urgentFlag).
   balances    {advances:[{id,amount,state:'pending'|'disbursed'|'failed'|'rejected'}],
                loans:[{id,amount,outstanding}],float:{balance,oldestUnexplainedDays}}
   loan        {id,amount,plan:{version,instalment,count},instalments:[{period,amount,paid}],history:[{version,reason:t}](extra)}
   rewards     {budget,cap,locked,rules:[t],goals:[{id,title:t,target,progress,state}],pending:[{id,title:t,amount}]}
   ledger      {rows:[{id,date,label:t,amount,note,voided,reason?,kind}]}
   household   {driver:{name,licence},places,shifts,vehicles}  (+ setupDone(extra))
   hh-driver   {name,photo?,licence:{number,expiry,state:'valid'|'expiring'|'expired',daysLeft},
                phones:[{id,name(extra),approved,lastSyncMin}],consent:[{purpose:t,given}],
                face:{mode:'off'|'selfie'|'match',perShift,randomRechecks,keepPhotos},whatsapp,phone,contract(extra):'waiting'|'accepted'|'none'}
   hh-places   {places:[{id,name,kind,radiusM,fuelStation}],
                shift:{days:[7 x 'work'|'rest' Mon..Sun],start,end,graceMin,capH,overnight,split,validFrom,history:[{validFrom,summary:t}]},
                checklists:[{id,title:t,pausePoint,steps:n}]}
   hh-car      {vehicles:[{id,name,plate,fuelType,tankL,kmPerL,driver,fence}],
                fuelPrices:[{type,rs,from}],driving:{toleranceKmh,maxKmh,marginKmh}}
   hh-rules    {pay:{period,cut,floor,ackHours,advances,validFrom,history:[{validFrom,summary:t}]},
                tiers:{urgent:[kind],daily:[kind],record:[kind]},delegates:n,mapStorageMb,mapPack(extra):{state:'notDownloaded'|'downloading'|'ready',mb}}
   edit-place  {id|null,name,kind,radiusM,fuelStation,lat,lng,kinds:[5]}
   edit-shift  {id,shift(<hh-places.shift>),validFrom,history:[{validFrom,summary:t}]}
   edit-checklist {id|null,title:t,pausePoint,pausePoints:[5],schedule:{days:[7],time}|null,
                steps:[{label:t,type,required}],templates:[{id,title:t,steps}] (starter templates incl. vehicle-condition photo)}
   edit-vehicle {id|null,name,plate,fuelType,tankL,kmPerL,driver,fence:{lat,lng,radiusM}|null,drivers:[{id,name}]}
   edit-rule   {group:'pay'|'face'|'driving'|'fuel'|'alerts',title:t,values:{..},fields:[{key,label:t,type:'number'|'choice'|'switch'|'time',value,options?,unit?}],
                validFrom,history:[{validFrom,summary:t}]}   (save with save_rule{group,values,validFrom})
   delegates   {people:[{id,name,types:[record types]}],recordTypes:[{id,label:t}],decisions:[{time,who,what:t}],invited:[{code}](extra)}
   export      {what:[t],vehicles:[{id,name}],drivers:[{id,name}],filters:{vehicle,driver},rows:n}
   recovery    {paths:[{id:'passkey'|'device'|'code',title:t,sub:t,available:bool}]}
   end-employment {driver,lines:[{label:t,amount,source}],net,loanRemainder:{amount,choice:'whole'|'instalments',instalment},ended:bool}
   spot-check  {vehicle:{id,name},lastKm,lastAt,reading:null|{km,at}}
   vehicle     {id,name,plate,baselineKmPerL,baseline:'provisional'|'established',
                fills:[{date,litres,rs,odoKm,full,flag?}],odometer:[{date,km,kind:'shiftStart'|'shiftEnd'|'fuel'|'spotCheck'}],
                service:[{date,label:t,km}],fuelType(extra),tankL(extra)}

   COMMANDS handle({cmd,...}) : see ffi-stub.js (every B4.3 command plus extras marked there).
   ===================================================================== */
(function () {
  'use strict';

  function T(en, ur) { return { en: en, ur: ur || en }; }
  function clone(o) { return JSON.parse(JSON.stringify(o)); }
  function pad(n) { return (n < 10 ? '0' : '') + n; }
  function addDays(d, n) {
    var x = new Date(d + 'T00:00:00Z'); x.setUTCDate(x.getUTCDate() + n);
    return x.getUTCFullYear() + '-' + pad(x.getUTCMonth() + 1) + '-' + pad(x.getUTCDate());
  }
  function diffDays(a, b) { return Math.round((new Date(a + 'T00:00:00Z') - new Date(b + 'T00:00:00Z')) / 86400000); }
  function weekday(d) { return new Date(d + 'T00:00:00Z').getUTCDay(); } // 0 = Sunday
  function at(date, hm) { return date + 'T' + hm + ':00+05:00'; }
  function monthDays(month) {
    var y = +month.slice(0, 4), m = +month.slice(5, 7), n = new Date(Date.UTC(y, m, 0)).getUTCDate(), out = [], i;
    for (i = 1; i <= n; i++) out.push(month + '-' + pad(i));
    return out;
  }
  function find(arr, id) { for (var i = 0; i < arr.length; i++) if (arr[i].id === id) return arr[i]; return null; }

  var STEP_TITLES = {
    signup: T('Create your account', 'اکاؤنٹ بنائیں'),
    invite: T('Invite your driver', 'ڈرائیور کو مدعو کریں'),
    profile: T("Check the driver's profile", 'ڈرائیور کی پروفائل دیکھیں'),
    contract: T('Driver accepts the contract', 'ڈرائیور معاہدہ قبول کرے'),
    places: T('Add your places', 'جگہیں شامل کریں'),
    shifts: T('Set the working week', 'کام کا ہفتہ طے کریں'),
    vehicle: T('Add the car', 'گاڑی شامل کریں'),
    pay: T('Set up pay', 'تنخواہ کی ترتیب'),
    face: T('Face check enrolment', 'چہرے کی تصدیق کا اندراج')
  };
  var STEP_ORDER = ['signup', 'invite', 'profile', 'contract', 'places', 'shifts', 'vehicle', 'pay', 'face'];
  var KINDS9 = ['payRunPayout', 'partialPayout', 'advance', 'loan', 'reward', 'expenseReimbursement', 'floatFunding', 'driverRepayment', 'floatReturned'];
  var KIND_LABELS = {
    payRunPayout: T('Pay-run payout', 'تنخواہ کی ادائیگی'), partialPayout: T('Partial payout', 'جزوی ادائیگی'),
    advance: T('Advance', 'پیشگی'), loan: T('Loan', 'قرض'), reward: T('Reward', 'انعام'),
    expenseReimbursement: T('Expense reimbursement', 'اخراجات کی واپسی'), floatFunding: T('Float funding', 'فلوٹ کی رقم'),
    driverRepayment: T("Driver's repayment", 'ڈرائیور کی واپسی'), floatReturned: T('Float returned', 'فلوٹ واپس')
  };
  var HOUR_KINDS = ['over_daily', 'over_weekly', 'over_cap', 'short_rest', 'no_rest_day', 'late', 'absent', 'open_duty'];

  /* ---------------- master lists (each item says in which snapshots it exists) ---------------- */
  var OUD = ['ordinaryDay', 'urgentFlag', 'payday'];

  function F(id, group, kind, title, tier, grade, level, eligible, amount, status, time, rule, snaps) {
    return { id: id, group: group, kind: kind, title: title, tier: tier, grade: grade, level: level, eligible: eligible,
      amount: amount, status: status, time: time, rule: rule, snaps: snaps };
  }
  var FLAGS = [
    F('f-mock-1', 'integrity', 'mock_location', T('Mock location detected', 'جعلی لوکیشن ملی'), 'urgent', 'hard', 'L-hardware', true, 1500, 'open', '2026-12-08T10:02:00+05:00',
      T('A hard flag on a phone that can prove it: a deduction can be proposed.', 'مضبوط ثبوت: کٹوتی تجویز ہو سکتی ہے۔'), ['urgentFlag']),
    F('f-loc-1', 'location', 'coverage_gap', T('No location for 18 minutes', '18 منٹ لوکیشن نہیں ملی'), 'daily', 'soft', 'L-software', false, null, 'open', '2026-12-08T09:12:00+05:00',
      T('Evidence only. No deduction applies to a coverage gap.', 'صرف ثبوت۔ اس پر کٹوتی نہیں۔'), OUD),
    F('f-loc-2', 'location', 'passed_shift_cap', T('Duty passed the 10-hour cap', 'ڈیوٹی 10 گھنٹے سے بڑھ گئی'), 'daily', 'soft', 'L-software', false, null, 'open', '2026-12-30T20:05:00+05:00',
      T('The shift cap is a limit you set; this is for your information.', 'شفٹ کی حد آپ نے رکھی ہے؛ یہ اطلاع ہے۔'), ['payday']),
    F('f-int-1', 'integrity', 'clock_drift', T('Phone clock was 140 s off', 'فون کی گھڑی 140 سیکنڈ آگے تھی'), 'record', 'soft', 'L-software', false, null, 'open', '2026-12-07T08:40:00+05:00',
      T('Clock drift of 120 s or more is recorded for the record.', '120 سیکنڈ سے زیادہ فرق ریکارڈ ہوتا ہے۔'), OUD),
    F('f-int-2', 'integrity', 'root_signal', T('Phone shows a root signal', 'فون میں روٹ کا اشارہ'), 'record', 'soft', 'L-none', false, null, 'open', '2026-12-05T07:20:00+05:00',
      T('A soft signal only; the phone cannot prove either way.', 'نرم اشارہ؛ فون ثابت نہیں کر سکتا۔'), OUD),
    F('f-fuel-1', 'fuel', 'price_above_notified', T('Fuel bought above the notified price', 'نوٹیفائیڈ قیمت سے مہنگا ایندھن'), 'daily', 'soft', 'L-software', false, null, 'open', '2026-12-08T09:42:00+05:00',
      T('Rs 3 per litre above the list. Information only while the baseline is provisional.', 'فہرست سے 3 روپے فی لیٹر زیادہ۔ بنیاد عارضی ہے، صرف اطلاع۔'), OUD),
    F('f-fuel-2', 'fuel', 'typed_vs_photo', T('Typed odometer differs from the photo', 'لکھا ہوا میٹر فوٹو سے مختلف'), 'daily', 'soft', 'L-software', false, null, 'open', '2026-12-29T09:50:00+05:00',
      T('The typed figure and the photo reading differ by 40 km.', 'لکھی ہوئی ریڈنگ اور فوٹو میں 40 کلومیٹر فرق۔'), ['payday']),
    F('f-fuel-3', 'fuel', 'off_shift_fill', T('Fuel filled outside the shift', 'شفٹ کے باہر ایندھن بھروایا'), 'record', 'hard', 'L-unlocked', true, 2400, 'prompted', '2026-12-06T21:10:00+05:00',
      T('A fill off shift can be deducted once you confirm.', 'شفٹ کے باہر بھروانے پر آپ تصدیق کریں تو کٹوتی ہو سکتی ہے۔'), OUD),
    F('f-face-1', 'face', 'face_no_verify', T('Face check could not verify (3 tries)', 'چہرے کی تصدیق نہ ہو سکی (3 کوششیں)'), 'daily', 'soft', 'L-software', false, null, 'open', '2026-12-08T07:36:00+05:00',
      T('Attempt log is attached. You can confirm presence yourself.', 'کوششوں کا لاگ ساتھ ہے۔ آپ خود حاضری کی تصدیق کر سکتے ہیں۔'), OUD),
    F('f-face-2', 'face', 'no_selfie', T('No selfie at duty start', 'ڈیوٹی کے آغاز پر سیلفی نہیں'), 'record', 'soft', 'L-software', false, null, 'open', '2026-12-28T07:31:00+05:00',
      T('Recorded; no deduction rule applies.', 'ریکارڈ ہوا؛ کٹوتی کا اصول لاگو نہیں۔'), ['payday']),
    F('f-wf-1', 'workflow', 'late', T('Arrived 12 minutes late', '12 منٹ دیر سے پہنچا'), 'record', 'soft', 'L-software', true, 300, 'confirmed', '2026-12-03T07:42:00+05:00',
      T('You confirmed Rs 300 for lateness; it is on the ledger.', 'آپ نے 300 روپے دیر کی کٹوتی کی تصدیق کی؛ لیجر میں ہے۔'), OUD),
    F('f-wf-2', 'workflow', 'done_with_gaps', T('Start-of-day checklist done with gaps', 'صبح کی چیک لسٹ ادھوری رہی'), 'daily', 'soft', 'L-software', false, null, 'open', '2026-12-08T07:50:00+05:00',
      T('Two required steps were missing.', 'دو ضروری مراحل رہ گئے۔'), OUD),
    F('f-wf-3', 'workflow', 'short_rest', T('Rest between shifts was 9 hours', 'شفٹوں کے درمیان آرام 9 گھنٹے'), 'record', 'soft', 'L-software', false, null, 'dismissed', '2026-11-30T06:55:00+05:00',
      T('You dismissed this flag.', 'آپ نے یہ فلیگ خارج کیا۔'), OUD),
    F('f-wf-4', 'workflow', 'missed', T('Checklist missed on 2 Dec', '2 دسمبر کی چیک لسٹ رہ گئی'), 'record', 'soft', 'L-software', false, null, 'waived', '2026-12-02T08:00:00+05:00',
      T('You waived this instance with a reason.', 'آپ نے وجہ لکھ کر معاف کیا۔'), OUD),
    F('f-wf-5', 'workflow', 'open_duty', T('Duty still open at 23:00', 'رات 11 بجے بھی ڈیوٹی کھلی'), 'daily', 'soft', 'L-software', false, null, 'open', '2026-12-30T23:00:00+05:00',
      T('The driver did not end duty. Correct the hours before approving.', 'ڈرائیور نے ڈیوٹی ختم نہیں کی۔ منظوری سے پہلے گھنٹے درست کریں۔'), ['payday']),
    F('f-drv-1', 'driving', 'speeding_episode', T('Speeding episode: 96 in a 60 zone', 'تیز رفتاری: 60 کی حد میں 96'), 'record', 'soft', 'L-software', false, null, 'open', '2026-12-06T16:20:00+05:00',
      T('Over the flag margin for 40 seconds.', 'حد سے 40 سیکنڈ زیادہ۔'), OUD),
    F('f-con-1', 'consent', 'consent_withdrawn', T('Driver withdrew face-photo consent', 'ڈرائیور نے چہرے کی تصویر کی رضامندی واپس لی'), 'daily', 'soft', 'L-none', false, null, 'open', '2026-12-07T19:00:00+05:00',
      T('Face checks fall back to the mode you choose in settings.', 'چہرے کی تصدیق آپ کی ترتیب پر لوٹ آئے گی۔'), OUD),
    F('f-money-1', 'money', 'hold_past_max_age', T('Pay held past its maximum age', 'تنخواہ طے شدہ مدت سے زیادہ رکی'), 'daily', 'soft', 'L-none', false, null, 'open', '2026-12-30T09:00:00+05:00',
      T('A held payment must be released, part-paid or voided.', 'روکی ہوئی رقم جاری، جزوی یا منسوخ کریں۔'), ['payday']),
    F('f-money-2', 'money', 'recompute_mismatch', T('Pay recomputation does not match', 'تنخواہ کا دوبارہ حساب مختلف'), 'daily', 'soft', 'L-none', false, null, 'open', '2026-12-30T09:05:00+05:00',
      T('Late data changed the run; revision is stale.', 'دیر سے آئے ڈیٹا نے رن بدل دیا؛ ریویژن پرانا ہے۔'), ['payday']),
    F('f-money-3', 'money', 'late_payment', T('Payment recorded 4 days late', 'ادائیگی 4 دن دیر سے درج ہوئی'), 'record', 'soft', 'L-none', false, null, 'open', '2026-12-29T12:00:00+05:00',
      T('For information.', 'اطلاع کے لیے۔'), ['payday']),
    F('f-doc-1', 'payDoc', 'outside_fence', T('Duty started outside the home fence', 'ڈیوٹی گھر کی حد سے باہر شروع'), 'record', 'soft', 'L-software', false, null, 'open', '2026-12-29T07:33:00+05:00',
      T('Pay-document evidence flag, for the record.', 'تنخواہ کے ثبوت کا فلیگ، ریکارڈ کے لیے۔'), ['payday']),
    F('f-doc-2', 'payDoc', 'order_violation', T('Steps done out of order', 'مراحل ترتیب سے نہیں ہوئے'), 'record', 'soft', 'L-software', false, null, 'open', '2026-12-27T08:10:00+05:00',
      T('Pay-document evidence flag, for the record.', 'تنخواہ کے ثبوت کا فلیگ، ریکارڈ کے لیے۔'), ['payday'])
  ];

  function D(id, type, title, who, time, evidence, acts, extra, snaps) {
    var d = { id: id, type: type, title: title, who: who, time: time, evidence: evidence, acts: acts, snaps: snaps };
    for (var k in (extra || {})) d[k] = extra[k];
    return d;
  }
  var A = {
    approve: { outcome: 'approve', label: T('Approve', 'منظور'), kind: 'primary' },
    decline: { outcome: 'decline', label: T('Decline', 'مسترد'), kind: 'secondary' },
    accept: { outcome: 'accept', label: T('Accept', 'قبول'), kind: 'primary' },
    confirm: { outcome: 'confirm', label: T('Confirm presence', 'حاضری کی تصدیق'), kind: 'primary' },
    leave: { outcome: 'leaveFlag', label: T('Leave as a flag', 'فلیگ رہنے دیں'), kind: 'secondary' },
    waive: { outcome: 'waive', label: T('Waive', 'معاف کریں'), kind: 'primary' },
    keep: { outcome: 'keep', label: T('Keep it required', 'ضروری رکھیں'), kind: 'secondary' }
  };
  var DECISIONS = [
    D('dec-profile-1', 'profile', T("Accept Imran Hussain's profile?", 'عمران حسین کی پروفائل قبول کریں؟'), 'Imran Hussain', '2026-12-08T09:50:00+05:00',
      [{ label: T('Name', 'نام'), value: 'Imran Hussain' }, { label: T('CNIC, front', 'شناختی کارڈ، سامنے'), value: 'photo', photo: true },
        { label: T('CNIC, back', 'شناختی کارڈ، پیچھے'), value: 'photo', photo: true }, { label: T('Driving licence', 'ڈرائیونگ لائسنس'), value: 'photo', photo: true },
        { label: T('Selfie', 'سیلفی'), value: 'photo', photo: true }, { label: T('Police verification', 'پولیس تصدیق'), value: 'photo', photo: true }],
      [A.accept, A.decline], { level: 'L-unlocked', version: 'new' }, ['midSetup']),
    D('dec-profile-2', 'profile', T('Imran changed his licence photo. Accept the new version?', 'عمران نے لائسنس کی فوٹو بدلی۔ نیا ورژن قبول کریں؟'), 'Imran Hussain', '2026-12-07T18:30:00+05:00',
      [{ label: T('Driving licence (new)', 'لائسنس (نیا)'), value: 'photo', photo: true }, { label: T('Expiry', 'میعاد'), value: '2027-01-20' }],
      [A.accept, A.decline], { level: 'L-software', version: 'changed' }, OUD),
    D('dec-phone-1', 'phone', T('Approve a new phone for Imran?', 'عمران کے نئے فون کی منظوری؟'), 'Imran Hussain', '2026-12-08T08:05:00+05:00',
      [{ label: T('Device', 'ڈیوائس'), value: 'Samsung Galaxy A14' }, { label: T('Asked at', 'وقت'), value: '08:05' },
        { label: T('Chain mark', 'چین کا نشان'), value: 'new-device chain' }, { label: T('Records until approved', 'منظوری تک ریکارڈ'), value: 'refused' }],
      [A.approve, A.decline], { level: 'L-unlocked' }, OUD),
    D('dec-leave-1', 'leave', T('Leave request: Friday 11 Dec', 'چھٹی کی درخواست: جمعہ 11 دسمبر'), 'Imran Hussain', '2026-12-07T20:15:00+05:00',
      [{ label: T('Reason', 'وجہ'), value: 'Cousin’s wedding in Sheikhupura' }, { label: T('Days', 'دن'), value: '1' }],
      [A.approve, A.decline], {}, ['ordinaryDay', 'urgentFlag']),
    D('dec-presence-1', 'presence', T('Face check failed this morning. Confirm he was present?', 'صبح چہرے کی تصدیق ناکام رہی۔ حاضری کی تصدیق کریں؟'), 'Imran Hussain', '2026-12-08T07:36:00+05:00',
      [{ label: T('Attempts', 'کوششیں'), value: '3 (low light)' }, { label: T('Location at the time', 'اس وقت جگہ'), value: 'DHA house fence' }],
      [A.confirm, A.leave], {}, OUD),
    D('dec-waiver-1', 'waiver', T('Skip "Check tyre pressure" today?', 'آج "ٹائر پریشر" کا مرحلہ چھوڑیں؟'), 'Imran Hussain', '2026-12-08T07:48:00+05:00',
      [{ label: T('Step', 'مرحلہ'), value: 'Check tyre pressure' }, { label: T('Reason given', 'دی گئی وجہ'), value: 'Pump closed, will do on the way back' }],
      [A.waive, A.keep], {}, OUD),
    D('dec-item-1', 'driverItem', T('Driver added a parking spot: Emporium Mall, level 2', 'ڈرائیور نے پارکنگ شامل کی: ایمپوریم مال، لیول 2'), 'Imran Hussain', '2026-12-07T15:00:00+05:00',
      [{ label: T('Place', 'جگہ'), value: 'Emporium Mall parking' }, { label: T('Status', 'حالت'), value: 'pending review' }],
      [A.approve, A.decline], {}, OUD),
    D('dec-errand-1', 'errand', T('Errand added by the driver: pharmacy stop', 'ڈرائیور کا اضافہ: میڈیکل اسٹور پر رکنا'), 'Imran Hussain', '2026-12-08T09:55:00+05:00',
      [{ label: T('Place', 'جگہ'), value: 'Fazal Din Pharmacy, Gulberg' }, { label: T('Detour', 'اضافی فاصلہ'), value: '1.4 km' }],
      [A.approve, A.decline], {}, ['ordinaryDay', 'urgentFlag']),
    D('dec-adv-1', 'advance', T('Advance request: Rs 5,000', 'پیشگی کی درخواست: 5,000 روپے'), 'Imran Hussain', '2026-12-29T17:00:00+05:00',
      [{ label: T('Available', 'دستیاب'), value: 'Rs 28,000' }, { label: T('Open requests', 'کھلی درخواستیں'), value: '1' }],
      [A.approve, { outcome: 'reject', label: T('Reject', 'مسترد'), kind: 'secondary' }], {}, ['payday']),
    D('dec-exp-1', 'expense', T('Expense: Rs 1,850 parking and toll', 'اخراجات: 1,850 روپے پارکنگ اور ٹول'), 'Imran Hussain', '2026-12-30T12:30:00+05:00',
      [{ label: T('Receipt', 'رسید'), value: 'photo', photo: true }, { label: T('From float', 'فلوٹ سے'), value: 'yes' }],
      [A.approve, A.decline], {}, ['payday']),
    D('dec-rw-1', 'reward', T('Reward: no harsh events for 4 weeks (Rs 2,000)', 'انعام: 4 ہفتے بغیر سخت ڈرائیونگ (2,000 روپے)'), 'Imran Hussain', '2026-12-30T08:00:00+05:00',
      [{ label: T('Goal', 'ہدف'), value: 'No harsh events, 4 weeks' }, { label: T('Progress', 'پیش رفت'), value: '4 of 4' }, { label: T('Budget left', 'بجٹ باقی'), value: 'Rs 6,000' }],
      [{ outcome: 'approve', label: T('Pay in the run', 'رن میں ادا کریں'), kind: 'primary' }, { outcome: 'cancel', label: T('Cancel', 'منسوخ'), kind: 'secondary' }], {}, ['payday'])
  ];

  var NOTICES = [
    { id: 'n-traffic', kind: 'traffic', tier: 'daily', title: T('The 14:00 pickup may be late: Canal Road is closed', '2 بجے کی پک اپ دیر ہو سکتی ہے: کینال روڈ بند'), time: '2026-12-08T10:10:00+05:00', status: 'open', snaps: ['ordinaryDay', 'urgentFlag'], go: ['day', {}] },
    { id: 'n-dist', kind: 'distance', tier: 'daily', title: T('23 km driven outside planned trips yesterday', 'کل منصوبے سے 23 کلومیٹر زیادہ چلا'), time: '2026-12-08T06:00:00+05:00', status: 'open', snaps: OUD, go: ['day', { date: '2026-12-07' }] },
    { id: 'n-gap', kind: 'evidenceGap', tier: 'daily', title: T('2 evidence items waiting more than 3 days', '2 ثبوت 3 دن سے زیادہ سے منتظر'), time: '2026-12-08T06:00:00+05:00', status: 'open', snaps: OUD, go: ['inbox', {}] },
    { id: 'n-outside', kind: 'dutyOutsideWindow', tier: 'daily', title: T('Duty started 40 minutes before the shift window', 'ڈیوٹی شفٹ سے 40 منٹ پہلے شروع'), time: '2026-12-07T06:50:00+05:00', status: 'open', snaps: ['ordinaryDay', 'urgentFlag'], go: ['day', { date: '2026-12-07' }] },
    { id: 'n-lic', kind: 'licence', tier: 'daily', title: T('Driver’s licence expires in 20 days', 'ڈرائیور کا لائسنس 20 دن میں ختم'), time: '2026-12-31T06:00:00+05:00', status: 'open', snaps: ['payday'], go: ['hh-driver', {}] },
    { id: 'n-sync', kind: 'lastSync', tier: 'daily', title: T('Driver’s phone was silent for 5 hours on a duty day', 'ڈیوٹی کے دن فون 5 گھنٹے خاموش رہا'), time: '2026-12-30T22:00:00+05:00', status: 'open', snaps: ['payday'], go: ['hh-driver', {}] },
    { id: 'n-m1', kind: 'moneyPastDue', tier: 'daily', title: T('Expected payment has no record (4 days)', 'متوقع ادائیگی کا ریکارڈ نہیں (4 دن)'), time: '2026-12-31T06:00:00+05:00', status: 'open', snaps: ['payday'], go: ['payments', {}] },
    { id: 'n-m2', kind: 'moneyPendingWindow', tier: 'daily', title: T('Payment waiting for an answer past 72 hours', '72 گھنٹے سے جواب کا انتظار'), time: '2026-12-31T06:00:00+05:00', status: 'open', snaps: ['payday'], go: ['payment', { id: 'pm-2' }] },
    { id: 'n-m3', kind: 'moneyPostedNoAck', tier: 'daily', title: T('Posted without acknowledgement (7 days)', 'بغیر تصدیق درج (7 دن)'), time: '2026-12-31T06:00:00+05:00', status: 'open', snaps: ['payday'], go: ['payment', { id: 'pm-7' }] },
    { id: 'n-m4', kind: 'moneyUnallocated', tier: 'daily', title: T('Rs 1,200 credit not allocated', '1,200 روپے کی رقم مختص نہیں'), time: '2026-12-31T06:00:00+05:00', status: 'open', snaps: ['payday'], go: ['balances', {}] },
    { id: 'n-stmt', kind: 'statement', tier: 'daily', title: T('November statement: not confirmed by the driver', 'نومبر کا گوشوارہ ڈرائیور نے تصدیق نہیں کیا'), time: '2026-12-31T06:00:00+05:00', status: 'open', snaps: ['payday'], go: ['money', {}] }
  ];

  /* ---------------- payments ---------------- */
  function P(id, kind, method, amount, date, ref, answer, snaps, extra) {
    var p = { id: id, kind: kind, method: method, amount: amount, date: date, ref: ref, answer: answer, snaps: snaps,
      receipt: method === 'cash' ? null : { hash: 'sha256:' + id + 'c9a1', photo: true } };
    for (var k in (extra || {})) p[k] = extra[k];
    return p;
  }
  var PAYMENTS = [
    P('pm-1', 'advance', 'raast', 10000, '2026-12-07', 'MD-A1F4', 'pending', OUD, { hoursAgo: 20 }),
    P('pm-2', 'reward', 'wallet', 2000, '2026-12-26', 'MD-B7C2', 'past', ['payday'], { hoursAgo: 120 }),
    P('pm-3', 'expenseReimbursement', 'cash', 1850, '2026-12-27', 'MD-C9D5', 'notReceived', ['payday'], { hoursAgo: 96 }),
    P('pm-5', 'payRunPayout', 'bank', 74200, '2026-12-01', 'MD-D2E8', 'received', OUD, {}),
    P('pm-6', 'floatFunding', 'cash', 15000, '2026-11-28', 'MD-E3F1', 'handedOver', OUD, {}),
    P('pm-7', 'driverRepayment', 'cash', 2000, '2026-12-24', 'MD-F6A0', 'postedNoAck', OUD, {}),
    P('pm-8', 'advance', 'bank', 10000, '2026-12-02', 'MD-G1B3', 'voided', OUD, { voidReason: 'Recorded twice' })
  ];
  function payAnswerLabel(a) {
    return { pending: T('Waiting for the driver', 'ڈرائیور کے جواب کا انتظار'), past: T('No answer past the window', 'مدت گزر گئی، جواب نہیں'),
      notReceived: T('Driver says: not received', 'ڈرائیور: نہیں ملی'), received: T('Driver says: received', 'ڈرائیور: مل گئی'),
      handedOver: T('Handed over in person', 'ہاتھ میں دی گئی'), postedNoAck: T('Posted without acknowledgement', 'بغیر تصدیق درج'),
      voided: T('Voided', 'منسوخ') }[a];
  }
  function paymentView(p) {
    var a = p.answer, steps = [{ at: p.date, label: T('Recorded by you', 'آپ نے درج کیا'), state: 'done' }], answered = ['received', 'handedOver', 'notReceived'].indexOf(a) >= 0;
    if (a === 'voided') {
      steps.push({ at: p.date, label: T('Voided: ' + (p.voidReason || 'by you'), 'منسوخ'), state: 'done' });
    } else if (a === 'pending' || a === 'past') {
      steps.push({ at: null, label: a === 'past' ? T('No answer after 72 hours', '72 گھنٹے بعد بھی جواب نہیں') : T('Waiting for the driver (72 h window)', 'ڈرائیور کے جواب کا انتظار (72 گھنٹے)'), state: 'current' });
      steps.push({ at: null, label: T('Posted', 'درج'), state: 'todo' });
    } else if (a === 'postedNoAck') {
      steps.push({ at: null, label: T('No answer', 'جواب نہیں'), state: 'done' });
      steps.push({ at: p.date, label: T('Posted without acknowledgement', 'بغیر تصدیق درج'), state: 'done' });
    } else if (a === 'notReceived') {
      steps.push({ at: p.date, label: T('Driver answered: not received', 'ڈرائیور: نہیں ملی'), state: 'current' });
      steps.push({ at: null, label: T('Your follow-up: evidence, void or post', 'آپ کا اقدام: ثبوت، منسوخ یا درج'), state: 'todo' });
    } else {
      steps.push({ at: p.date, label: a === 'handedOver' ? T('Driver answered: handed over', 'ڈرائیور: ہاتھ میں ملی') : T('Driver answered: received', 'ڈرائیور: مل گئی'), state: 'done' });
      steps.push({ at: p.date, label: T('Posted', 'درج'), state: 'done' });
    }
    var acts = [];
    if (a === 'past' || a === 'notReceived') acts = [{ id: 'evidence', label: T('Add evidence', 'ثبوت شامل کریں') }, { id: 'void', label: T('Void and re-record', 'منسوخ کر کے دوبارہ درج کریں') }, { id: 'postWithoutAck', label: T('Post without acknowledgement', 'بغیر تصدیق درج کریں') }];
    return { id: p.id, kind: p.kind, kindLabel: KIND_LABELS[p.kind], method: p.method, amount: p.amount, date: p.date, ref: p.ref,
      steps: steps, answer: a, answerLabel: payAnswerLabel(a), receipt: p.receipt, acts: acts, answered: answered, voidReason: p.voidReason || null };
  }

  /* ---------------- world builder ---------------- */
  function build(name) {
    var live = name === 'ordinaryDay' || name === 'urgentFlag' || name === 'payday';
    var date = name === 'payday' ? '2026-12-31' : '2026-12-08';
    var nowT = name === 'payday' ? '18:40' : name === 'urgentFlag' ? '10:25' : '10:20';
    var W = {
      name: name, stage: name === 'fresh' ? 'fresh' : name === 'midSetup' ? 'setup' : 'live',
      date: date, now: at(date, nowT),
      owner: { name: 'Ayesha Malik' }, household: { name: T('Malik household, DHA Phase 5', 'ملک گھرانہ، ڈی ایچ اے فیز 5') },
      signup: { role: name === 'fresh' ? null : 'owner', passkey: name !== 'fresh' },
      invite: { state: live ? 'used' : name === 'midSetup' ? 'used' : 'none', code: '482 917', expiresMs: 0 },
      setup: {
        signup: name === 'fresh' ? 'available' : 'done',
        invite: name === 'fresh' ? 'blocked' : 'done',
        profile: name === 'fresh' ? 'blocked' : name === 'midSetup' ? 'available' : 'done',
        contract: name === 'fresh' ? 'blocked' : name === 'midSetup' ? 'blocked' : 'done',
        places: name === 'fresh' ? 'blocked' : 'done',
        shifts: name === 'fresh' ? 'blocked' : name === 'midSetup' ? 'available' : 'done',
        vehicle: name === 'fresh' ? 'blocked' : name === 'midSetup' ? 'available' : 'done',
        pay: name === 'fresh' ? 'blocked' : name === 'midSetup' ? 'available' : 'done',
        face: live ? 'done' : 'blocked'
      },
      faceNeeded: live,
      faceEnrol: { state: live ? 'enrolled' : 'notNeeded', code: '7316', expiresMs: 0 },
      driver: name === 'fresh' ? null : {
        name: 'Imran Hussain', joined: true, whatsapp: true, phone: '+92 300 1234567',
        licence: { number: 'LHR-19-483920', expiry: '2027-01-20' }, contract: live ? 'accepted' : 'waiting'
      },
      phones: name === 'fresh' ? [] : [{ id: 'ph-1', name: 'Redmi 12', approved: true, lastSyncMin: live ? 2 : null }],
      consent: [{ purpose: T('Location during duty', 'ڈیوٹی کے دوران لوکیشن'), given: true }, { purpose: T('Face photos', 'چہرے کی تصاویر'), given: name !== 'ordinaryDay' && name !== 'urgentFlag' && name !== 'payday' }, { purpose: T('Payment details', 'ادائیگی کی تفصیل'), given: true }],
      face: { mode: live ? 'match' : 'selfie', perShift: true, randomRechecks: 1, keepPhotos: true },
      today: { state: 'unknown', place: null, verdict: null, lateMin: null, lastSyncMin: null, neutral: true },
      emergency: null, offline: false,
      find: { mode: 'noFix', bearingDeg: null, distanceMin: null, distanceMax: null, ownAccM: 15, driverAccM: null, secondsLeft: 0, startedMs: 0 },
      ledger: [], errands: [], checklistRuns: [], trips: [], archiveFetched: {}, statement: 'notSent', payrunState: null,
      places: [], shift: null, checklists: [], vehicles: [], fuelPrices: [], driving: null, rules: null, delegates: [], delegateDecisions: [],
      balances: null, loans: [], rewards: null, payments: [], flags: [], decisions: [], notices: [], spotReading: null, ended: false,
      endChoice: 'whole', hoursApproved: false, autoJoinTimer: null
    };
    var shiftBase = { days: ['work', 'work', 'work', 'work', 'work', 'work', 'rest'], start: '07:30', end: '17:30', graceMin: 10, capH: 10, overnight: false, split: false };
    var placesAll = [
      { id: 'p-home', name: 'Home, DHA Phase 5', kind: 'home', radiusM: 80, fuelStation: false, lat: 31.4697, lng: 74.4078 },
      { id: 'p-school', name: 'Lahore Grammar School, Gulberg', kind: 'school', radiusM: 120, fuelStation: false, lat: 31.5173, lng: 74.3490 },
      { id: 'p-office', name: 'Office, Gulberg Main Market', kind: 'office', radiusM: 100, fuelStation: false, lat: 31.5204, lng: 74.3587 },
      { id: 'p-mall', name: 'Emporium Mall parking', kind: 'parking', radiusM: 150, fuelStation: false, lat: 31.4654, lng: 74.2663 },
      { id: 'p-fuel', name: 'Shell, Main Boulevard DHA', kind: 'frequent', radiusM: 60, fuelStation: true, lat: 31.4783, lng: 74.3994 },
      { id: 'p-lib', name: 'Liberty Market', kind: 'frequent', radiusM: 120, fuelStation: false, lat: 31.5100, lng: 74.3440 }
    ];
    var vehicle = { id: 'v-1', name: 'Honda City 2019', plate: 'LEC-1827', fuelType: 'petrol', tankL: 40, kmPerL: 11.5, driver: 'Imran Hussain', fence: { lat: 31.4697, lng: 74.4078, radiusM: 150 } };
    var checklistsAll = [
      { id: 'cl-1', title: T('Start-of-day car check', 'دن کے آغاز پر گاڑی کی جانچ'), pausePoint: 'dutyStart', schedule: { days: [1, 1, 1, 1, 1, 1, 0], time: '07:30' },
        steps: [{ label: T('Tyres and lights look fine', 'ٹائر اور لائٹیں ٹھیک'), type: 'yesno', required: true },
          { label: T('Car condition photo (front)', 'گاڑی کی حالت کی فوٹو (سامنے)'), type: 'photo', required: true },
          { label: T('Fuel gauge reading (%)', 'فیول گیج (%)'), type: 'number', required: true },
          { label: T('Check tyre pressure', 'ٹائر پریشر دیکھیں'), type: 'yesno', required: false }] },
      { id: 'cl-2', title: T('School drop checklist', 'اسکول چھوڑنے کی چیک لسٹ'), pausePoint: 'atStop', schedule: null,
        steps: [{ label: T('Child seat belts on', 'بچوں کی سیٹ بیلٹ لگی'), type: 'yesno', required: true }, { label: T('Bags taken out', 'بستے نکالے'), type: 'yesno', required: false }] },
      { id: 'cl-3', title: T('End-of-day car photo', 'دن کے اختتام کی گاڑی کی فوٹو'), pausePoint: 'dutyEnd', schedule: null,
        steps: [{ label: T('Car condition photo (all sides)', 'گاڑی کی حالت کی فوٹو (ہر طرف)'), type: 'photo', required: true }, { label: T('Odometer reading', 'میٹر ریڈنگ'), type: 'number', required: true }] }
    ];

    if (name !== 'fresh') {
      W.places = placesAll.slice(0, name === 'midSetup' ? 3 : 6);
      W.checklists = name === 'midSetup' ? [] : clone(checklistsAll);
    }
    if (live) {
      W.shift = Object.assign({ id: 'sh-1', validFrom: '2026-07-01', history: [{ validFrom: '2026-01-01', summary: T('Mon to Sat, 08:00 to 17:00', 'پیر تا ہفتہ، 8 تا 5') }] }, shiftBase);
      W.vehicles = [vehicle];
      W.fuelPrices = [{ type: 'petrol', rs: 268, from: '2026-12-01' }, { type: 'diesel', rs: 278, from: '2026-12-01' }];
      W.driving = { toleranceKmh: 5, maxKmh: 120, marginKmh: 20 };
      W.rules = {
        pay: { period: 'monthly', cut: '18:00', floor: 20000, ackHours: 72, advances: true, rate: 90000, validFrom: '2026-07-01',
          history: [{ validFrom: '2026-01-01', summary: T('Rs 80,000 a month', 'ماہانہ 80,000 روپے') }] },
        tiers: { urgent: ['mock_location', 'emergency', 'not_received'], daily: ['coverage_gap', 'face_no_verify', 'price_above_notified', 'done_with_gaps', 'consent_withdrawn', 'traffic'], record: ['clock_drift', 'root_signal', 'speeding_episode', 'late', 'short_rest'] },
        mapPack: { state: 'ready', mb: 86 }
      };
      W.delegates = [{ id: 'dl-1', name: 'Farooq Malik (husband)', types: ['location', 'flags', 'pay'] }, { id: 'dl-2', name: 'Dr Saira Malik (mother-in-law)', types: ['location'] }];
      W.delegateDecisions = [
        { time: '2026-12-07T21:10:00+05:00', who: 'Farooq Malik', what: T('Approved leave: 1 day', 'چھٹی منظور: 1 دن') },
        { time: '2026-12-05T08:40:00+05:00', who: 'Farooq Malik', what: T('Dismissed flag: short rest', 'فلیگ خارج: کم آرام') },
        { time: '2026-12-02T19:05:00+05:00', who: 'Dr Saira Malik', what: T('Viewed live position', 'لائیو لوکیشن دیکھی') }
      ];
      W.today = name === 'payday' ?
        { state: 'off', place: 'Home, DHA Phase 5', verdict: 'present', lateMin: 0, lastSyncMin: 9, neutral: false } :
        name === 'urgentFlag' ?
          { state: 'moving', place: 'Canal Road', verdict: 'late', lateMin: 12, lastSyncMin: 1, neutral: false } :
          { state: 'stopped', place: 'Lahore Grammar School, Gulberg', verdict: 'present', lateMin: 0, lastSyncMin: 2, neutral: false };
      W.find = { mode: 'noFix', bearingDeg: null, distanceMin: null, distanceMax: null, ownAccM: 15, driverAccM: null, secondsLeft: 0, startedMs: 0 };
      W.errands = [
        { id: 'er-1', placeId: 'p-lib', at: at(date, '11:30'), state: name === 'payday' ? 'done' : 'en_route', steps: [{ at: at(date, '09:10'), state: 'requested' }, { at: at(date, '09:12'), state: 'accepted' }, { at: at(date, '10:05'), state: 'en_route' }] },
        { id: 'er-2', placeId: 'p-mall', at: '2026-12-05T16:00', state: 'done', steps: [{ at: '2026-12-05T09:00:00+05:00', state: 'requested' }, { at: '2026-12-05T09:03:00+05:00', state: 'accepted' }, { at: '2026-12-05T15:50:00+05:00', state: 'en_route' }, { at: '2026-12-05T16:05:00+05:00', state: 'at_place' }, { at: '2026-12-05T16:40:00+05:00', state: 'waiting' }, { at: '2026-12-05T17:05:00+05:00', state: 'done' }] },
        { id: 'er-3', placeId: 'p-office', at: '2026-12-03T12:00', state: 'cancelled', steps: [{ at: '2026-12-03T10:00:00+05:00', state: 'requested' }, { at: '2026-12-03T10:30:00+05:00', state: 'cancelled' }] },
        { id: 'er-4', placeId: 'p-lib', at: '2026-12-01T14:00', state: 'abandoned', steps: [{ at: '2026-12-01T10:00:00+05:00', state: 'requested' }, { at: '2026-12-01T10:02:00+05:00', state: 'accepted' }, { at: '2026-12-01T13:30:00+05:00', state: 'abandoned' }] }
      ];
      W.checklistRuns = [
        { id: 'cr-1', checklist: 'cl-1', date: date, state: name === 'payday' ? 'done' : 'done_with_gaps', pausePoint: 'dutyStart',
          steps: [{ label: checklistsAll[0].steps[0].label, type: 'yesno', answer: 'yes', required: true, missing: false },
            { label: checklistsAll[0].steps[1].label, type: 'photo', answer: 'photo', photo: true, required: true, missing: false },
            { label: checklistsAll[0].steps[2].label, type: 'number', answer: name === 'payday' ? '62' : null, required: true, missing: name !== 'payday' },
            { label: checklistsAll[0].steps[3].label, type: 'yesno', answer: null, required: false, missing: true }] },
        { id: 'cr-2', checklist: 'cl-3', date: addDays(date, -1), state: 'done', pausePoint: 'dutyEnd',
          steps: [{ label: checklistsAll[2].steps[0].label, type: 'photo', answer: 'photo', photo: true, required: true, missing: false }, { label: checklistsAll[2].steps[1].label, type: 'number', answer: '48230', required: true, missing: false }] },
        { id: 'cr-3', checklist: 'cl-1', date: addDays(date, -6), state: 'missed', pausePoint: 'dutyStart', steps: [] },
        { id: 'cr-4', checklist: 'cl-2', date: date, state: name === 'payday' ? 'done' : 'in_progress', pausePoint: 'atStop',
          steps: [{ label: checklistsAll[1].steps[0].label, type: 'yesno', answer: 'yes', required: true, missing: false }, { label: checklistsAll[1].steps[1].label, type: 'yesno', answer: null, required: false, missing: name !== 'payday' }] }
      ];
      W.trips = [
        { id: 'tr-1', date: date, start: at(date, '07:45'), end: at(date, '08:20'), stops: [{ time: at(date, '07:45'), place: 'Home, DHA Phase 5', waitingMin: 0 }, { time: at(date, '08:20'), place: 'Lahore Grammar School, Gulberg', waitingMin: 12 }], km: 16.4, partial: false, method: { matched: 14, interpolated: 2, unmatched: 1 }, purpose: 'School drop', passengers: 'Hamza, Anaya' },
        { id: 'tr-2', date: date, start: at(date, '08:45'), end: at(date, '09:35'), stops: [{ time: at(date, '08:45'), place: 'Lahore Grammar School, Gulberg', waitingMin: 0 }, { time: at(date, '09:05'), place: 'Liberty Market', waitingMin: 18 }, { time: at(date, '09:35'), place: 'Office, Gulberg Main Market', waitingMin: 5 }], km: 9.8, partial: true, method: { matched: 6, interpolated: 4, unmatched: 5 }, purpose: 'Owner to office', passengers: 'Ayesha Malik' }
      ];
      W.vehicleDetail = {
        baselineKmPerL: 11.2, baseline: name === 'payday' ? 'established' : 'provisional',
        fills: [
          { date: addDays(date, -2), litres: 31, rs: 8308, odoKm: 48120, full: true, flag: null },
          { date: addDays(date, -9), litres: 29.5, rs: 7906, odoKm: 47790, full: true, flag: null },
          { date: addDays(date, -16), litres: 18, rs: 4824, odoKm: 47480, full: false, flag: 'info-only (baseline provisional)' },
          { date: addDays(date, -23), litres: 32, rs: 8512, odoKm: 47270, full: true, flag: 'off-shift' },
          { date: date, litres: 24, rs: 6432, odoKm: 48230, full: true, flag: name === 'payday' ? null : 'price above notified' }
        ],
        odometer: [
          { date: date, km: 48230, kind: 'fuel' }, { date: date, km: 48195, kind: 'shiftStart' }, { date: addDays(date, -1), km: 48140, kind: 'shiftEnd' },
          { date: addDays(date, -1), km: 48100, kind: 'shiftStart' }, { date: addDays(date, -7), km: 47850, kind: 'spotCheck' }
        ],
        service: [{ date: '2026-10-14', label: T('Oil and filter change', 'تیل اور فلٹر کی تبدیلی'), km: 46000 }, { date: '2026-06-02', label: T('Tyre rotation and alignment', 'ٹائر روٹیشن اور الائنمنٹ'), km: 41500 }, { date: '2026-02-20', label: T('Brake pads, front', 'بریک پیڈ، سامنے'), km: 35200 }]
      };
      W.balances = { advances: [{ id: 'adv-1', amount: 10000, state: 'disbursed' }, { id: 'adv-2', amount: 5000, state: 'pending' }, { id: 'adv-3', amount: 3000, state: 'failed' }, { id: 'adv-4', amount: 8000, state: 'rejected' }], float: { balance: 4200, oldestUnexplainedDays: 9 } };
      W.loans = [{ id: 'loan-1', amount: 60000, outstanding: 35000, plan: { version: 2, instalment: 5000, count: 12 }, paidCount: 5, history: [{ version: 1, reason: T('Granted: 10 instalments of Rs 6,000', 'منظور: 10 قسطیں، 6,000 روپے') }, { version: 2, reason: T('Changed to Rs 5,000 after Eid expenses', 'عید کے اخراجات کے بعد 5,000 روپے') }] }];
      W.rewards = {
        budget: 8000, cap: 3000, locked: true, rules: [T('Paid in the pay run, only after you approve', 'آپ کی منظوری کے بعد ہی تنخواہ کے رن میں'), T('One reward per goal per month', 'ہر ہدف پر ماہانہ ایک انعام')],
        goals: [{ id: 'g-1', title: T('No harsh events for 4 weeks', '4 ہفتے بغیر سخت ڈرائیونگ'), target: 4, progress: name === 'payday' ? 4 : 2, state: 'accepted' }, { id: 'g-2', title: T('No late arrival in a month', 'مہینے میں کوئی دیر نہیں'), target: 1, progress: 0, state: 'proposed' }],
        pending: name === 'payday' ? [{ id: 'rw-1', title: T('4 weeks without harsh events', '4 ہفتے بغیر سخت ڈرائیونگ'), amount: 2000 }] : []
      };
      W.ledger = [
        { id: 'l-1', date: '2026-12-03', label: T('Deduction: late arrival', 'کٹوتی: دیر سے آمد'), amount: -300, note: 'Flag f-wf-1', voided: false, kind: 'deduction' },
        { id: 'l-2', date: '2026-11-21', label: T('Deduction: speeding', 'کٹوتی: تیز رفتاری'), amount: -500, note: 'Flag from 20 Nov', voided: true, reason: 'Confirmed by mistake: wrong date', kind: 'deduction' },
        { id: 'l-3', date: '2026-12-02', label: T('Advance recovery', 'پیشگی کی وصولی'), amount: -10000, note: 'adv-1', voided: false, kind: 'other' },
        { id: 'l-4', date: '2026-12-01', label: T('Loan instalment 5 of 12', 'قرض کی قسط 5 از 12'), amount: -5000, note: 'loan-1', voided: false, kind: 'other' },
        { id: 'l-5', date: '2026-12-01', label: T('November pay', 'نومبر کی تنخواہ'), amount: 74200, note: 'pm-5', voided: false, kind: 'other' }
      ];
      W.statement = name === 'payday' ? 'notConfirmed' : 'confirmed';
      W.payrunState = {
        step: 0, revision: 1, stale: name === 'payday', outcome: 'pending', holdReason: null,
        lines: [
          { label: T('Base pay, December', 'بنیادی تنخواہ، دسمبر'), amount: 90000, source: 'contract rate Rs 90,000 a month, valid from 1 Jul 2026' },
          { label: T('Confirmed deduction: late arrival', 'منظور شدہ کٹوتی: دیر سے آمد'), amount: -300, source: 'flag f-wf-1, ledger l-1' },
          { label: T('Advance recovery', 'پیشگی کی وصولی'), amount: -10000, source: 'advance adv-1' },
          { label: T('Loan instalment', 'قرض کی قسط'), amount: -5000, source: 'loan-1 plan v2' },
          { label: T('Reward: 4 weeks without harsh events', 'انعام: 4 ہفتے بغیر سخت ڈرائیونگ'), amount: 2000, source: 'reward rw-1' }
        ]
      };
      W.payments = clone(PAYMENTS).filter(function (p) { return p.snaps.indexOf(name) >= 0; });
      W.flags = clone(FLAGS).filter(function (f) { return f.snaps.indexOf(name) >= 0; });
      W.notices = clone(NOTICES).filter(function (n) { return n.snaps.indexOf(name) >= 0; });
    }
    if (name === 'midSetup') {
      W.vehicles = [];
      W.rules = { pay: { period: 'monthly', cut: '18:00', floor: null, ackHours: 72, advances: false, rate: null, validFrom: null, history: [] }, tiers: { urgent: [], daily: [], record: [] }, mapPack: { state: 'downloading', mb: 31 } };
      W.fuelPrices = [{ type: 'petrol', rs: 268, from: '2026-12-01' }, { type: 'diesel', rs: 278, from: '2026-12-01' }];
      W.driving = { toleranceKmh: 5, maxKmh: 120, marginKmh: 20 };
      W.shift = null;
    }
    if (name === 'fresh') {
      W.rules = { pay: { period: 'monthly', cut: '18:00', floor: null, ackHours: 72, advances: false, rate: null, validFrom: null, history: [] }, tiers: { urgent: [], daily: [], record: [] }, mapPack: { state: 'notDownloaded', mb: 0 } };
      W.fuelPrices = []; W.driving = { toleranceKmh: 5, maxKmh: 120, marginKmh: 20 };
    }
    if (name === 'midSetup') W.balances = { advances: [], float: { balance: null, oldestUnexplainedDays: null } };
    if (name === 'fresh') W.balances = { advances: [], float: { balance: null, oldestUnexplainedDays: null } };

    W.decisions = clone(DECISIONS).filter(function (d) { return d.snaps.indexOf(name) >= 0; });
    if (name === 'payday') { W.payrunState.step = 0; W.hoursApproved = false; }
    if (name === 'urgentFlag') { W.payTomismatch = true; }
    W.mismatch = name === 'urgentFlag';
    if (name === 'payday') W.statement = 'notConfirmed';
    return W;
  }

  /* ---------------- derived helpers over a world ---------------- */
  function isOpen(s) { return s === 'open' || s === 'prompted' || s === 'pending'; }
  function setupSteps(W) {
    var paramsMap = {
      signup: ['setup-signup', {}], invite: ['setup-invite', {}], profile: ['decision', { id: 'dec-profile-1' }], contract: ['hh-driver', {}],
      places: ['edit-place', { id: null, setup: true }], shifts: ['edit-shift', { id: 'sh-1', setup: true }], vehicle: ['edit-vehicle', { id: null, setup: true }],
      pay: ['edit-rule', { group: 'pay', setup: true }], face: ['setup-face', {}]
    };
    var subs = {
      signup: T('Role and passkey', 'کردار اور پاس کی'), invite: T('Show the code to your driver. It works for 10 minutes.', 'کوڈ ڈرائیور کو دکھائیں۔ 10 منٹ چلتا ہے۔'),
      profile: T('Five documents to look at', 'پانچ دستاویزات دیکھنی ہیں'), contract: T('Duty cannot start until he accepts', 'جب تک وہ قبول نہ کرے ڈیوٹی شروع نہیں'),
      places: T('Home, school, office, fuel station', 'گھر، اسکول، دفتر، پمپ'), shifts: T('Which days and hours he works', 'کون سے دن اور اوقات'),
      vehicle: T('Fuel type and the car’s parking fence', 'ایندھن کی قسم اور پارکنگ کی حد'), pay: T('Period, floor and when he can answer', 'مدت، کم از کم رقم، جواب کی مدت'),
      face: T('A short code, only if face checks need it', 'مختصر کوڈ، صرف ضرورت ہو تو')
    };
    var steps = STEP_ORDER.map(function (id) {
      var st = W.setup[id];
      var o = { id: id, title: STEP_TITLES[id], sub: subs[id], state: st, page: paramsMap[id][0], params: paramsMap[id][1] };
      if (id === 'face' && !W.faceNeeded) o.notNeeded = true;
      if (id === 'profile' && st === 'available' && W.driver) o.params = { id: 'dec-profile-1' };
      if (id === 'profile' && st === 'blocked') { o.sub = T('Waiting for the driver to join', 'ڈرائیور کے شامل ہونے کا انتظار'); }
      if (id === 'invite' && W.invite.state === 'live') { o.state = 'waiting'; o.sub = T('Code live. Waiting for the driver to join.', 'کوڈ چل رہا ہے۔ ڈرائیور کا انتظار۔'); }
      if (id === 'places' && st === 'available' && W.places.length) o.sub = T(W.places.length + ' saved. Add the rest.', W.places.length + ' محفوظ۔');
      return o;
    });
    var counted = steps.filter(function (s) { return !s.notNeeded; });
    var done = counted.filter(function (s) { return s.state === 'done'; }).length;
    return { steps: steps, done: done, total: counted.length };
  }
  function inviteSecondsLeft(W) {
    if (W.invite.state !== 'live') return 0;
    var s = Math.round((W.invite.expiresMs - Date.now()) / 1000);
    return s > 0 ? s : 0;
  }
  function inboxItems(W) {
    var urgent = [], daily = [], record = [];
    W.flags.forEach(function (f) {
      var it = { id: f.id, kind: f.kind, group: f.group, title: f.title, time: f.time, status: f.status, tier: f.tier, go: ['flag', { id: f.id }] };
      (f.tier === 'urgent' ? urgent : f.tier === 'daily' ? daily : record).push(it);
    });
    W.decisions.forEach(function (d) {
      daily.push({ id: d.id, kind: d.type, title: d.title, time: d.time, status: 'pending', tier: 'daily', go: ['decision', { id: d.id }] });
    });
    W.notices.forEach(function (n) {
      (n.tier === 'urgent' ? urgent : daily).push({ id: n.id, kind: n.kind, title: n.title, time: n.time, status: n.status, tier: n.tier, go: n.go });
    });
    // payments needing the owner: "not received" is urgent (WATCH-002)
    W.payments.forEach(function (p) {
      if (p.answer === 'notReceived') urgent.push({ id: p.id, kind: 'paymentNotReceived', title: T('Driver says Rs ' + p.amount.toLocaleString('en-US') + ' was not received', 'ڈرائیور: ' + p.amount + ' روپے نہیں ملے'), time: at(W.date, '08:00'), status: 'open', tier: 'urgent', go: ['payment', { id: p.id }] });
    });
    function byTime(a, b) { return a.time < b.time ? 1 : -1; }
    // closed flags are "record" only; open sort by time, newest first
    urgent.sort(byTime); daily.sort(byTime); record.sort(byTime);
    return { urgent: urgent, daily: daily, record: record };
  }
  function needs(W) {
    var ib = inboxItems(W), c = function (a) { return a.filter(function (i) { return isOpen(i.status); }).length; };
    var top = null, first = null;
    ['urgent', 'daily'].forEach(function (t) { ib[t].forEach(function (i) { if (!first && isOpen(i.status)) { first = i; } }); });
    if (first) top = { kind: first.kind, text: first.title, id: first.id, tier: first.tier, go: first.go };
    return { urgent: c(ib.urgent), daily: c(ib.daily), record: c(ib.record), top: top };
  }
  function moneyWaiting(W) {
    var waiting = W.payments.filter(function (p) { return ['pending', 'past', 'notReceived'].indexOf(p.answer) >= 0; });
    var worst = 'none';
    waiting.forEach(function (p) {
      var r = { pending: 1, past: 2, notReceived: 3 }[p.answer], cur = { none: 0, within: 1, past: 2, notReceived: 3 }[worst];
      if (r > cur) worst = { 1: 'within', 2: 'past', 3: 'notReceived' }[r];
    });
    return { list: waiting, worst: worst };
  }
  var PAY_STEPS = [T('Approve hours', 'گھنٹے منظور'), T('Run pay', 'تنخواہ کا رن'), T('Release', 'جاری'), T('Record payment', 'ادائیگی درج'), T('Driver answers', 'ڈرائیور کا جواب')];
  function paydayInfo(W) {
    if (W.name !== 'payday' || !W.payrunState) return null;
    return { step: W.payrunState.step, steps: PAY_STEPS };
  }
  function licenceState(W) {
    if (!W.driver) return { state: null, daysLeft: null };
    var d = diffDays(W.driver.licence.expiry, W.date);
    return { state: d < 0 ? 'expired' : d <= 30 ? 'expiring' : 'valid', daysLeft: d };
  }
  function ymd(iso) { return iso.slice(0, 10); }
  function hmOf(iso) { return iso.slice(11, 16); }

  /* ---------------- day events ---------------- */
  function dayEvents(W, d) {
    var isToday = d === W.date, ev = [], F_ = W.flags;
    if (!W.driver || W.stage !== 'live') return [];
    var tripId1 = d === W.date ? 'tr-1' : 'tr-' + d + '-1', tripId2 = d === W.date ? 'tr-2' : 'tr-' + d + '-2';
    var run1 = d === W.date ? 'cr-1' : 'cr-' + d + '-1';
    var base = [
      { t: '07:28', kind: 'duty', title: T('Duty started', 'ڈیوٹی شروع'), sub: 'Home, DHA Phase 5', mark: 'ok' },
      { t: '07:30', kind: 'checklist', title: T('Start-of-day car check', 'دن کے آغاز پر گاڑی کی جانچ'), sub: d === W.date && W.name !== 'payday' ? '2 steps missing' : 'done', mark: d === W.date && W.name !== 'payday' ? 'warn' : 'ok', go: ['checklist-run', { id: run1 }] },
      { t: '07:36', kind: 'face', title: T('Face check', 'چہرے کی تصدیق'), sub: d === W.date && W.name !== 'payday' ? 'could not verify' : 'verified', mark: d === W.date && W.name !== 'payday' ? 'warn' : 'ok', go: ['face-checks', {}] },
      { t: '07:45', kind: 'trip', title: T('Trip: home to school', 'سفر: گھر سے اسکول'), sub: '16.4 km', mark: 'ok', go: ['trip', { id: tripId1 }] },
      { t: '08:20', kind: 'stop', title: T('Stop: school gate', 'ٹھہراؤ: اسکول گیٹ'), sub: 'waiting 12 min', mark: 'neutral' },
      { t: '08:45', kind: 'trip', title: T('Trip: school to office', 'سفر: اسکول سے دفتر'), sub: '9.8 km, partial', mark: 'info', go: ['trip', { id: tripId2 }] },
      { t: '09:10', kind: 'errand', title: T('Errand: parcel to Liberty Market', 'کام: لبرٹی مارکیٹ پارسل'), sub: 'requested by you', mark: 'info', go: ['errand', { id: 'er-1' }] },
      { t: '09:42', kind: 'fuel', title: T('Fuel fill: 24 L, Shell DHA', 'ایندھن: 24 لیٹر، شیل ڈی ایچ اے'), sub: 'Rs 6,432', mark: 'info', go: ['vehicle', { id: 'v-1' }] },
      { t: '13:30', kind: 'trip', title: T('Trip: office to school', 'سفر: دفتر سے اسکول'), sub: '9.1 km', mark: 'ok', go: ['trip', { id: tripId1 }] },
      { t: '15:10', kind: 'trip', title: T('Trip: school to home', 'سفر: اسکول سے گھر'), sub: '16.0 km', mark: 'ok', go: ['trip', { id: tripId2 }] },
      { t: '16:05', kind: 'duty', title: T('Duty ended', 'ڈیوٹی ختم'), sub: 'Home, DHA Phase 5', mark: 'ok' }
    ];
    if (d === addDays(W.date, -1)) base.splice(6, 0, { t: '12:00', kind: 'correction', title: T('Hours corrected: +20 min', 'گھنٹے درست: +20 منٹ'), sub: 'Reason: school pickup delay', mark: 'info' });
    base.forEach(function (b) { if (!isToday || b.t <= hmOf(W.now)) ev.push({ time: at(d, b.t), kind: b.kind, title: b.title, sub: b.sub, mark: b.mark, go: b.go }); });
    F_.forEach(function (f) {
      if (ymd(f.time) === d && (!isToday || hmOf(f.time) <= hmOf(W.now))) ev.push({ time: f.time, kind: 'flag', title: f.title, sub: f.group + ', ' + f.status, mark: f.tier === 'urgent' ? 'urgent' : 'warn', go: ['flag', { id: f.id }] });
    });
    if (isToday && W.name !== 'payday') ev.push({ time: at(d, '09:30'), kind: 'checklist', title: T('School drop checklist', 'اسکول چھوڑنے کی چیک لسٹ'), sub: 'in progress', mark: 'neutral', go: ['checklist-run', { id: 'cr-4' }] });
    ev.sort(function (a, b) { return a.time < b.time ? -1 : 1; });
    return ev;
  }
  function dayClass(W, d) {
    if (d > W.date) return null;
    var dom = +d.slice(8, 10), wd = weekday(d);
    if (d === '2026-12-25' || d === '2026-11-09') return 'holiday';
    if (wd === 0) return 'rest';
    if (d === W.date && W.stage === 'live') return W.today.verdict === 'late' ? 'late' : 'present';
    var m = { 3: 'late', 5: 'presentLate', 11: 'half', 12: 'leave', 15: 'late', 17: 'noShow', 19: 'orderViolation', 22: 'absent' };
    return m[dom] || 'present';
  }

  /* ---------------- evidence builder ---------------- */
  function evidenceFor(W, f) {
    var d = ymd(f.time), tm = hmOf(f.time);
    var ev = {
      flagId: f.id,
      records: [
        { time: f.time, label: T('Flag raised: ' + f.kind.replace(/_/g, ' '), 'فلیگ: ' + f.kind), value: f.title.en },
        { time: at(d, '07:28'), label: T('Duty started', 'ڈیوٹی شروع'), value: 'Home, DHA Phase 5' },
        { time: at(d, tm), label: T('Position at that time', 'اس وقت جگہ'), value: f.group === 'location' ? 'no fix' : '31.5173, 74.3490 (accuracy 14 m)' }
      ],
      proofs: { integrity: f.level, witnessed: f.level === 'L-hardware' || f.level === 'L-unlocked', chainOk: true },
      photos: f.group === 'fuel' || f.group === 'face' || f.group === 'workflow' ? [{ label: T('Photo from the driver', 'ڈرائیور کی فوٹو'), hash: 'sha256:' + f.id + 'ab42' }] : [],
      readings: f.kind === 'typed_vs_photo' ? [{ label: T('Odometer', 'میٹر'), typed: 48270, read: 48230 }] : [],
      explanation: T('The app only shows what happened and does not decide. ' + f.rule.en, 'ایپ صرف دکھاتی ہے، فیصلہ نہیں کرتی۔ ' + f.rule.ur)
    };
    if (f.group === 'fuel') {
      ev.fuel = { gapLitres: f.kind === 'off_shift_fill' ? 24 : 3.2, gapRs: f.kind === 'off_shift_fill' ? 6432 : 860, baseline: W.vehicleDetail && W.vehicleDetail.baseline || 'provisional', intervals: 4, rereadDifference: f.kind === 'typed_vs_photo' ? 40 : 0 };
    }
    return ev;
  }

  /* ---------------- the view builders ---------------- */
  var VIEWS = {};
  function homeToday(W) { return clone(W.today); }

  VIEWS.setup = function (W) { return setupSteps(W); };
  VIEWS['setup-all'] = VIEWS.setup;
  VIEWS.home = function (W) {
    var st = setupSteps(W), mw = moneyWaiting(W), setupMode = W.stage !== 'live';
    return {
      mode: setupMode ? 'setup' : 'day', today: homeToday(W), needs: needs(W), emergency: W.emergency ? clone(W.emergency) : null,
      driver: W.driver ? { name: W.driver.name, joined: W.driver.joined, whatsapp: W.driver.whatsapp, phone: W.driver.phone } : { name: null, joined: false, whatsapp: false, phone: null },
      money: { waiting: mw.list.length, worst: mw.worst, payday: paydayInfo(W) }, setup: st, offline: W.offline, stage: W.stage
    };
  };
  VIEWS.inbox = function (W) { return inboxItems(W); };
  VIEWS.flag = function (W, p) {
    var f = find(W.flags, p && (p.id || p.flagId)) || W.flags.filter(function (x) { return isOpen(x.status); })[0] || W.flags[0];
    if (!f) return null;
    return { id: f.id, kind: f.kind, group: f.group, title: f.title, grade: f.grade, level: f.level, eligible: f.eligible, amount: f.amount, rule: f.rule, status: f.status, tier: f.tier, time: f.time };
  };
  VIEWS.evidence = function (W, p) {
    var f = find(W.flags, p && (p.flagId || p.id)) || W.flags[0];
    return f ? evidenceFor(W, f) : null;
  };
  VIEWS.decision = function (W, p) {
    var d = find(W.decisions, p && p.id);
    if (!d) return { id: p && p.id || null, type: null, title: T('Nothing waiting here', 'یہاں کچھ منتظر نہیں'), who: null, time: null, evidence: [], acts: [], resolved: true };
    var o = clone(d); delete o.snaps; o.resolved = false; return o;
  };
  VIEWS.find = function (W) {
    var f = clone(W.find), left = f.secondsLeft;
    if (f.startedMs) { left = Math.max(0, 900 - Math.round((Date.now() - f.startedMs) / 1000)); if (left === 0 && f.mode !== 'ended') f.mode = 'ended'; }
    f.secondsLeft = left; f.whatsapp = !!(W.driver && W.driver.whatsapp); f.phone = W.driver ? W.driver.phone : null;
    f.parked = W.today.state === 'off' ? { photo: true, level: 'L-unlocked' } : null;
    delete f.startedMs;
    return f;
  };
  VIEWS.errand = function (W, p) {
    var e = p && p.id ? find(W.errands, p.id) : null, places = W.places.map(function (x) { return { id: x.id, name: x.name }; });
    var list = W.errands.map(function (x) { var pl = find(W.places, x.placeId); return { id: x.id, placeName: pl ? pl.name : null, at: x.at, state: x.state }; });
    if (!e) return { id: null, places: places, at: null, state: null, steps: [], place: null, canCancel: false, list: list };
    var pl = find(W.places, e.placeId);
    return { id: e.id, places: places, at: e.at, state: e.state, steps: clone(e.steps), place: pl ? { id: pl.id, name: pl.name } : null,
      canCancel: ['requested', 'accepted', 'en_route'].indexOf(e.state) >= 0, list: list };
  };
  VIEWS['setup-signup'] = function (W) { return { role: W.signup.role, passkey: W.signup.passkey, done: W.setup.signup === 'done' }; };
  VIEWS['setup-invite'] = function (W) {
    var left = inviteSecondsLeft(W), s = W.invite.state;
    if (s === 'live' && left === 0) s = 'expired';
    return { code: s === 'none' ? null : W.invite.code, secondsLeft: left, state: s === 'none' ? 'expired' : s, driverJoined: !!(W.driver && W.driver.joined), hasCode: W.invite.state !== 'none' };
  };
  VIEWS['setup-face'] = function (W) {
    var left = W.faceEnrol.state === 'codeLive' ? Math.max(0, Math.round((W.faceEnrol.expiresMs - Date.now()) / 1000)) : 0;
    var s = W.faceEnrol.state; if (s === 'codeLive' && left === 0) s = 'failed';
    return { state: W.faceNeeded ? s : 'notNeeded', code: s === 'codeLive' ? W.faceEnrol.code : null, secondsLeft: left, mode: W.face.mode,
      steps: [T('Driver opens Face check', 'ڈرائیور چہرے کی تصدیق کھولے'), T('Types this code', 'یہ کوڈ لکھے'), T('Takes 3 selfies', '3 سیلفیاں لے')] };
  };
  VIEWS.day = function (W, p) {
    var d = (p && p.date) || W.date, ev = dayEvents(W, d);
    return { date: d, today: d === W.date ? homeToday(W) : { state: null, place: null, verdict: null, lateMin: null, lastSyncMin: null, neutral: true }, events: ev, evidenceCount: ev.length ? ev.length + 3 : 0 };
  };
  VIEWS.month = function (W, p) {
    var month = (p && p.month) || W.date.slice(0, 7), last = monthDays(month).pop(), archived = diffDays(W.date, last) > 90, fetched = !!W.archiveFetched[month];
    var days = [], counts = {}, late = 0;
    if (W.stage === 'live' && (!archived || fetched)) {
      monthDays(month).forEach(function (d) {
        var cls = dayClass(W, d), ld = cls !== null && [5, 17, 24].indexOf(+d.slice(8, 10)) >= 0;
        days.push({ date: d, cls: cls, lateData: ld });
        if (cls) counts[cls] = (counts[cls] || 0) + 1;
        if (ld) late++;
      });
    }
    return { month: month, days: days, counts: counts, archived: archived && !fetched, fetched: fetched, lateDataCount: late, onPhone: !archived || fetched };
  };
  VIEWS.trip = function (W, p) {
    var t = find(W.trips, p && p.id);
    if (!t) {
      var d = p && p.id && /\d{4}-\d{2}-\d{2}/.test(p.id) ? p.id.match(/\d{4}-\d{2}-\d{2}/)[0] : W.date;
      var src = W.trips[0];
      if (!src) return { id: p && p.id || null, start: null, end: null, stops: [], km: null, partial: null, method: null, purpose: null, passengers: null };
      t = clone(src); t.id = p.id; t.start = at(d, '07:45'); t.end = at(d, '08:20');
      t.stops = t.stops.map(function (s) { return { time: at(d, hmOf(s.time)), place: s.place, waitingMin: s.waitingMin }; });
    }
    return { id: t.id, start: t.start, end: t.end, stops: clone(t.stops), km: t.km, partial: t.partial, method: clone(t.method), purpose: t.purpose, passengers: t.passengers };
  };
  VIEWS.live = function (W) {
    var on = W.today.state === 'moving' || W.today.state === 'stopped' || W.today.state === 'waiting';
    return { onDuty: on, point: on ? { lat: 31.5173, lng: 74.3490 } : null, accM: on ? 12 : null, ageSec: on ? (W.today.state === 'moving' ? 8 : 25) : null, place: W.today.place };
  };
  VIEWS.driving = function (W) {
    if (W.stage !== 'live') return { week: null, score: null, prevScores: [], metrics: [], biggest: null };
    var m = function (key, en, ur, value, avg, unit) { return { key: key, label: T(en, ur), value: value, avg4w: avg, unit: unit }; };
    return { week: '1 to 7 Dec', score: 82, prevScores: [78, 85, 80, 76], biggest: 'speedingEpisodes', metrics: [
      m('harshBraking', 'Harsh braking', 'اچانک بریک', 3, 4, 'per week'), m('harshAcceleration', 'Harsh acceleration', 'اچانک رفتار', 2, 2, 'per week'),
      m('harshCornering', 'Harsh cornering', 'تیز موڑ', 1, 2, 'per week'), m('speedingEpisodes', 'Speeding episodes', 'تیز رفتاری', 4, 1, 'per week'),
      m('topSpeed', 'Top speed', 'زیادہ سے زیادہ رفتار', 96, 88, 'km/h'), m('overMargin', 'Time over the margin', 'حد سے اوپر وقت', 3, 1, 'min'),
      m('nightDriving', 'Night driving', 'رات کی ڈرائیونگ', 20, 35, 'min'), m('idling', 'Idling', 'انجن چلتا چھوڑنا', 140, 150, 'min'), m('avgSpeed', 'Average speed', 'اوسط رفتار', 29, 28, 'km/h')] };
  };
  VIEWS['face-checks'] = function (W) {
    if (W.stage !== 'live') return { today: { state: null }, list: [], gaps14: null };
    var today = W.name === 'payday' ? 'verified' : 'flag';
    return { today: { state: today }, gaps14: 2, list: [
      { date: W.date, time: '07:36', state: today }, { date: addDays(W.date, -1), time: '07:31', state: 'verified' }, { date: addDays(W.date, -2), time: '07:33', state: 'verifiedByEmployer' },
      { date: addDays(W.date, -3), time: '07:29', state: 'verified' }, { date: addDays(W.date, -4), time: '07:40', state: 'flag' }, { date: addDays(W.date, -5), time: '07:34', state: 'verified' }] };
  };
  VIEWS['checklist-run'] = function (W, p) {
    var r = find(W.checklistRuns, p && p.id);
    if (!r) {
      var cl = W.checklists[0], dt = p && p.id && p.id.match(/\d{4}-\d{2}-\d{2}/) ? p.id.match(/\d{4}-\d{2}-\d{2}/)[0] : W.date;
      if (!cl) return { id: p && p.id || null, title: T('No checklist', 'کوئی چیک لسٹ نہیں'), pausePoint: null, state: null, steps: [], date: dt };
      return { id: p.id, title: cl.title, pausePoint: cl.pausePoint, state: 'done', date: dt, steps: cl.steps.map(function (s) { return { label: s.label, type: s.type, answer: s.type === 'yesno' ? 'yes' : s.type === 'photo' ? 'photo' : '58', photo: s.type === 'photo', required: s.required, missing: false }; }) };
    }
    var c = find(W.checklists, r.checklist);
    return { id: r.id, title: c ? c.title : T('Checklist', 'چیک لسٹ'), pausePoint: r.pausePoint, state: r.state, date: r.date, steps: clone(r.steps) };
  };
  VIEWS.money = function (W) {
    var mw = moneyWaiting(W), pr = W.payrunState;
    return {
      period: { from: W.date.slice(0, 7) + '-01', to: monthDays(W.date.slice(0, 7)).pop(), paySoFar: W.stage === 'live' ? (W.name === 'payday' ? 76700 : 20800) : null },
      payday: paydayInfo(W), waiting: mw.list.map(paymentView),
      balances: { advances: W.balances.advances.filter(function (a) { return a.state === 'pending' || a.state === 'disbursed'; }).length, loans: W.loans.length, float: W.balances.float.balance },
      statement: W.statement
    };
  };
  VIEWS.payrun = function (W) {
    var pr = W.payrunState;
    if (!pr) return { period: null, step: 0, hours: null, lines: [], net: null, revision: null, stale: false, outcome: 'pending', steps: PAY_STEPS };
    var net = pr.lines.reduce(function (s, l) { return s + l.amount; }, 0);
    return {
      period: W.date.slice(0, 7), step: pr.step, steps: PAY_STEPS, revision: pr.revision, stale: pr.stale, outcome: pr.outcome, holdReason: pr.holdReason,
      hours: { total: W.name === 'payday' ? 208 : 52, openDuty: W.name === 'payday' ? 1 : 0, approved: W.hoursApproved,
        flags: HOUR_KINDS.map(function (k) { return { kind: k, n: W.name === 'payday' ? { over_daily: 2, over_weekly: 0, over_cap: 1, short_rest: 1, no_rest_day: 0, late: 3, absent: 1, open_duty: 1 }[k] : 0 }; }) },
      lines: clone(pr.lines), net: net
    };
  };
  VIEWS.payments = function (W) {
    var w = [], d = [];
    W.payments.forEach(function (p) { (['pending', 'past', 'notReceived'].indexOf(p.answer) >= 0 ? w : d).push(paymentView(p)); });
    d.sort(function (a, b) { return a.date < b.date ? 1 : -1; });
    return { waiting: w, done: d };
  };
  VIEWS.payment = function (W, p) {
    var x = find(W.payments, p && p.id) || W.payments[0];
    return x ? paymentView(x) : null;
  };
  VIEWS['record-payment'] = function (W, p) {
    var proposal = null;
    if (W.stage === 'live' && W.payrunState && (W.payrunState.step === 3 || (p && p.proposal))) {
      var net = W.payrunState.lines.reduce(function (s, l) { return s + l.amount; }, 0);
      proposal = { amount: net, date: W.date, ref: 'MD-PAY-' + W.date.slice(5, 7) + '26', crops: [{ field: 'amount', label: T('Amount on the receipt', 'رسید پر رقم') }, { field: 'date', label: T('Date on the receipt', 'رسید پر تاریخ') }, { field: 'ref', label: T('Reference', 'حوالہ') }] };
    }
    return { kinds: KINDS9.slice(), kindLabels: KIND_LABELS, methods: ['bank', 'raast', 'wallet', 'cash'],
      payTo: { iban: 'PK36SCBL0000001123456702', raast: '0300 1234567', ref: 'MD-' + (W.driver ? 'IH26' : '----'), masked: W.driver ? 'PK36 SCBL •••• •••• 6702' : null, mismatch: W.stage === 'live' && !!W.mismatch },
      proposal: proposal, defaults: { kind: (p && p.kind) || (W.payrunState && W.payrunState.step === 3 ? 'payRunPayout' : null), method: 'bank' } };
  };
  VIEWS.balances = function (W) { return { advances: clone(W.balances.advances), loans: W.loans.map(function (l) { return { id: l.id, amount: l.amount, outstanding: l.outstanding }; }), float: clone(W.balances.float) }; };
  VIEWS.loan = function (W, p) {
    var l = find(W.loans, p && p.id) || W.loans[0];
    if (!l) return null;
    var out = [], i, base = '2026-07';
    for (i = 0; i < l.plan.count; i++) { var m = new Date(Date.UTC(2026, 6 + i, 1)); out.push({ period: m.getUTCFullYear() + '-' + pad(m.getUTCMonth() + 1), amount: l.plan.instalment, paid: i < l.paidCount }); }
    return { id: l.id, amount: l.amount, plan: clone(l.plan), instalments: out, history: clone(l.history) };
  };
  VIEWS.rewards = function (W) { return W.rewards ? clone(W.rewards) : { budget: null, cap: null, locked: false, rules: [], goals: [], pending: [] }; };
  VIEWS.ledger = function (W, p) {
    var rows = W.ledger.slice().sort(function (a, b) { return a.date < b.date ? 1 : -1; });
    if (p && p.period) rows = rows.filter(function (r) { return r.date.slice(0, 7) === p.period; });
    return { rows: clone(rows) };
  };
  VIEWS.household = function (W) {
    var l = licenceState(W);
    return { driver: W.driver ? { name: W.driver.name, licence: l.state } : { name: null, licence: null }, places: W.places.length, shifts: W.shift ? 1 : 0, vehicles: W.vehicles.length, setupDone: setupSteps(W).done, setupTotal: setupSteps(W).total };
  };
  VIEWS['hh-driver'] = function (W) {
    var l = licenceState(W);
    if (!W.driver) return { name: null, photo: null, licence: null, phones: [], consent: [], face: clone(W.face), whatsapp: false, phone: null, contract: 'none' };
    return { name: W.driver.name, photo: null, licence: { number: W.driver.licence.number, expiry: W.driver.licence.expiry, state: l.state, daysLeft: l.daysLeft },
      phones: clone(W.phones), consent: clone(W.consent), face: clone(W.face), whatsapp: W.driver.whatsapp, phone: W.driver.phone, contract: W.driver.contract };
  };
  VIEWS['hh-places'] = function (W) {
    return { places: W.places.map(function (x) { return { id: x.id, name: x.name, kind: x.kind, radiusM: x.radiusM, fuelStation: x.fuelStation }; }), shift: W.shift ? clone(W.shift) : null,
      checklists: W.checklists.map(function (c) { return { id: c.id, title: c.title, pausePoint: c.pausePoint, steps: c.steps.length }; }) };
  };
  VIEWS['hh-car'] = function (W) { return { vehicles: clone(W.vehicles), fuelPrices: clone(W.fuelPrices), driving: clone(W.driving) }; };
  VIEWS['hh-rules'] = function (W) { var r = W.rules; return { pay: clone(r.pay), tiers: clone(r.tiers), delegates: W.delegates.length, mapStorageMb: r.mapPack.mb, mapPack: clone(r.mapPack) }; };
  VIEWS['edit-place'] = function (W, p) {
    var x = p && p.id ? find(W.places, p.id) : null, kinds = ['home', 'parking', 'office', 'school', 'frequent'];
    return x ? { id: x.id, name: x.name, kind: x.kind, radiusM: x.radiusM, fuelStation: x.fuelStation, lat: x.lat, lng: x.lng, kinds: kinds }
      : { id: null, name: '', kind: W.places.length ? 'frequent' : 'home', radiusM: 100, fuelStation: false, lat: 31.4697, lng: 74.4078, kinds: kinds };
  };
  VIEWS['edit-shift'] = function (W) {
    var s = W.shift || { days: ['work', 'work', 'work', 'work', 'work', 'work', 'rest'], start: '07:30', end: '17:30', graceMin: 10, capH: 10, overnight: false, split: false, validFrom: null, history: [] };
    return { id: 'sh-1', shift: clone(s), validFrom: s.validFrom, history: clone(s.history || []), presets: [{ id: 'sixDay', label: T('Mon to Sat', 'پیر تا ہفتہ') }, { id: 'fiveDay', label: T('Mon to Fri', 'پیر تا جمعہ') }] };
  };
  var PAUSE_POINTS = ['dutyStart', 'beforeTrip', 'atStop', 'afterFuel', 'dutyEnd'];
  VIEWS['edit-checklist'] = function (W, p) {
    var c = p && p.id ? find(W.checklists, p.id) : null;
    var templates = [
      { id: 'tpl-start', title: T('Start-of-day car check', 'دن کے آغاز کی جانچ'), steps: 4, hasConditionPhoto: true },
      { id: 'tpl-end', title: T('End-of-day car photo', 'دن کے اختتام کی فوٹو'), steps: 2, hasConditionPhoto: true },
      { id: 'tpl-school', title: T('School drop checklist', 'اسکول چھوڑنے کی چیک لسٹ'), steps: 2, hasConditionPhoto: false }];
    var out = { id: c ? c.id : null, title: c ? c.title : T('', ''), pausePoint: c ? c.pausePoint : 'dutyStart', pausePoints: PAUSE_POINTS.slice(), schedule: c ? clone(c.schedule) : null,
      steps: c ? clone(c.steps) : [{ label: T('Car condition photo (all sides)', 'گاڑی کی حالت کی فوٹو'), type: 'photo', required: true }], templates: templates };
    return out;
  };
  VIEWS['edit-vehicle'] = function (W, p) {
    var v = p && p.id ? find(W.vehicles, p.id) : null;
    var drivers = W.driver ? [{ id: 'dr-1', name: W.driver.name }] : [];
    return v ? { id: v.id, name: v.name, plate: v.plate, fuelType: v.fuelType, tankL: v.tankL, kmPerL: v.kmPerL, driver: v.driver, fence: clone(v.fence), drivers: drivers }
      : { id: null, name: '', plate: '', fuelType: 'petrol', tankL: null, kmPerL: null, driver: W.driver ? W.driver.name : null, fence: null, drivers: drivers };
  };
  VIEWS['edit-rule'] = function (W, p) {
    var g = (p && p.group) || 'pay', r = W.rules, f = [], values, title, validFrom = null, history = [];
    if (g === 'pay') {
      values = { period: r.pay.period, cut: r.pay.cut, floor: r.pay.floor, ackHours: r.pay.ackHours, advances: r.pay.advances, rate: r.pay.rate }; validFrom = r.pay.validFrom; history = r.pay.history;
      title = T('Pay settings', 'تنخواہ کی ترتیب');
      f = [{ key: 'rate', label: T('Pay per month (Rs)', 'ماہانہ تنخواہ'), type: 'number', value: values.rate, unit: 'Rs' },
        { key: 'period', label: T('Pay period', 'مدت'), type: 'choice', value: values.period, options: ['weekly', 'monthly'] },
        { key: 'cut', label: T('Cut-off time', 'کٹ آف وقت'), type: 'time', value: values.cut },
        { key: 'floor', label: T('Floor: lowest pay after deductions (Rs)', 'کم از کم رقم'), type: 'number', value: values.floor, unit: 'Rs' },
        { key: 'ackHours', label: T('Hours the driver has to answer', 'جواب کی مدت (گھنٹے)'), type: 'number', value: values.ackHours, unit: 'h' },
        { key: 'advances', label: T('Allow advances', 'پیشگی کی اجازت'), type: 'switch', value: values.advances }];
    } else if (g === 'face') {
      values = clone(W.face); title = T('Face checks', 'چہرے کی تصدیق');
      f = [{ key: 'mode', label: T('Mode', 'طریقہ'), type: 'choice', value: values.mode, options: ['off', 'selfie', 'match'] }, { key: 'perShift', label: T('Check at every shift start', 'ہر شفٹ پر'), type: 'switch', value: values.perShift },
        { key: 'randomRechecks', label: T('Random re-checks a day', 'روزانہ اتفاقی جانچ'), type: 'number', value: values.randomRechecks }, { key: 'keepPhotos', label: T('Keep the photos', 'تصاویر رکھیں'), type: 'switch', value: values.keepPhotos }];
    } else if (g === 'driving') {
      values = clone(W.driving); title = T('Driving settings', 'ڈرائیونگ کی ترتیب');
      f = [{ key: 'toleranceKmh', label: T('Tolerance over the limit (km/h)', 'حد سے رعایت'), type: 'number', value: values.toleranceKmh, unit: 'km/h' }, { key: 'maxKmh', label: T('Highest allowed speed (km/h)', 'زیادہ سے زیادہ رفتار'), type: 'number', value: values.maxKmh, unit: 'km/h' },
        { key: 'marginKmh', label: T('Flag margin (km/h)', 'فلیگ کی حد'), type: 'number', value: values.marginKmh, unit: 'km/h' }];
    } else if (g === 'fuel') {
      values = {}; W.fuelPrices.forEach(function (x) { values[x.type] = x.rs; }); title = T('Fuel prices', 'ایندھن کی قیمتیں');
      f = W.fuelPrices.map(function (x) { return { key: x.type, label: T(x.type === 'petrol' ? 'Petrol, per litre (Rs)' : 'Diesel, per litre (Rs)', x.type === 'petrol' ? 'پیٹرول فی لیٹر' : 'ڈیزل فی لیٹر'), type: 'number', value: x.rs, unit: 'Rs' }; });
      validFrom = W.fuelPrices[0] ? W.fuelPrices[0].from : null; history = [{ validFrom: '2026-11-16', summary: T('Petrol Rs 265, diesel Rs 275', 'پیٹرول 265، ڈیزل 275') }];
    } else {
      values = clone(r.tiers); title = T('Alert tiers', 'الرٹ کی درجہ بندی');
      f = ['urgent', 'daily', 'record'].map(function (k) { return { key: k, label: T(k[0].toUpperCase() + k.slice(1), k), type: 'choice', value: r.tiers[k], options: [] }; });
    }
    return { group: g, title: title, values: values, fields: f, validFrom: validFrom, history: clone(history), allKinds: ['mock_location', 'emergency', 'not_received', 'coverage_gap', 'face_no_verify', 'price_above_notified', 'done_with_gaps', 'consent_withdrawn', 'traffic', 'clock_drift', 'root_signal', 'speeding_episode', 'late', 'short_rest'] };
  };
  VIEWS.delegates = function (W) {
    return { people: clone(W.delegates), recordTypes: [{ id: 'location', label: T('Live position', 'لائیو لوکیشن') }, { id: 'flags', label: T('Flags', 'فلیگ') }, { id: 'pay', label: T('Pay and money', 'تنخواہ اور رقم') }, { id: 'records', label: T('Day records', 'روزانہ ریکارڈ') }, { id: 'face', label: T('Face checks', 'چہرے کی تصدیق') }],
      decisions: clone(W.delegateDecisions), invited: W.delegateInvites || [] };
  };
  VIEWS.export = function (W, p) {
    return { what: [T('Day records and trips', 'روزانہ ریکارڈ اور سفر'), T('Flags and evidence', 'فلیگ اور ثبوت'), T('Pay runs, payments and ledger', 'تنخواہ، ادائیگیاں اور لیجر')],
      vehicles: W.vehicles.map(function (v) { return { id: v.id, name: v.name }; }), drivers: W.driver ? [{ id: 'dr-1', name: W.driver.name }] : [],
      filters: { vehicle: (p && p.vehicle) || null, driver: (p && p.driver) || null }, rows: W.stage === 'live' ? 1840 : 0 };
  };
  VIEWS.recovery = function (W) {
    return { paths: [{ id: 'passkey', title: T('Synced passkey', 'سنک شدہ پاس کی'), sub: T('Sign in on a new phone with your Google or Apple account', 'نئے فون پر اپنے اکاؤنٹ سے'), available: true },
      { id: 'device', title: T('Second device', 'دوسرا ڈیوائس'), sub: T('Approve from another phone already signed in', 'دوسرے سائن اِن فون سے منظوری'), available: W.stage === 'live' },
      { id: 'code', title: T('Recovery code', 'ریکوری کوڈ'), sub: T('Type the code you saved when you signed up', 'سائن اپ پر محفوظ کیا ہوا کوڈ'), available: true }] };
  };
  VIEWS['end-employment'] = function (W) {
    var v = W.payrunState ? W.payrunState.lines.reduce(function (s, l) { return s + l.amount; }, 0) : null, l = W.loans[0], rem = l ? l.outstanding : 0;
    var lines = W.driver ? [{ label: T('Pay to date', 'اب تک کی تنخواہ'), amount: W.name === 'payday' ? 76700 : 20800, source: 'pay run preview' }, { label: T('Unused leave', 'غیر استعمال شدہ چھٹیاں'), amount: 6000, source: 'leave balance 2 days' }, { label: T('Loan remainder', 'قرض کی باقی رقم'), amount: -rem, source: 'loan-1' }] : [];
    var net = lines.reduce(function (s, x) { return s + x.amount; }, 0);
    return { driver: W.driver ? W.driver.name : null, lines: lines, net: net, loanRemainder: { amount: rem, choice: W.endChoice, instalment: l ? l.plan.instalment : 0 }, ended: W.ended, debtShown: net < 0 };
  };
  VIEWS['spot-check'] = function (W) {
    var v = W.vehicles[0];
    var od = W.vehicleDetail && W.vehicleDetail.odometer[0];
    return { vehicle: v ? { id: v.id, name: v.name } : null, lastKm: od ? od.km : null, lastAt: od ? at(od.date, '09:42') : null, reading: W.spotReading };
  };
  VIEWS.vehicle = function (W, p) {
    var v = find(W.vehicles, p && p.id) || W.vehicles[0];
    if (!v || !W.vehicleDetail) return { id: p && p.id || null, name: null, plate: null, baselineKmPerL: null, baseline: null, fills: [], odometer: [], service: [], fuelType: null, tankL: null };
    var d = W.vehicleDetail;
    return { id: v.id, name: v.name, plate: v.plate, baselineKmPerL: d.baselineKmPerL, baseline: d.baseline, fills: clone(d.fills), odometer: clone(d.odometer), service: clone(d.service), fuelType: v.fuelType, tankL: v.tankL };
  };

  window.MD_STANDIN = {
    snapshotNames: ['fresh', 'midSetup', 'ordinaryDay', 'urgentFlag', 'payday'],
    make: build,
    views: VIEWS,
    helpers: { T: T, clone: clone, at: at, addDays: addDays, find: find, paymentView: paymentView, setupSteps: setupSteps, inviteSecondsLeft: inviteSecondsLeft, isOpen: isOpen, monthDays: monthDays, diffDays: diffDays, evidenceFor: evidenceFor, KIND_LABELS: KIND_LABELS, KINDS9: KINDS9, PAY_STEPS: PAY_STEPS, STEP_ORDER: STEP_ORDER }
  };
})();
