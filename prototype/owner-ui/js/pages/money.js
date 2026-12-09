/* Money tab pages: money, payrun, payments, payment, record-payment, balances, loan, rewards, ledger.
   Piece P45-money. Classic script, no modules. Strings are {en, ur} pairs (Urdu is a draft).
   Builds against the contracts in docs/design/UI-PLAN.md B4.3 and B5.1 only. */
(function () {
  'use strict';

  /* ---------- strings ---------- */
  var S = {
    thisPeriod: { en: 'This period', ur: 'اس مدت' },
    paySoFar: { en: 'Pay so far', ur: 'اب تک کی تنخواہ' },
    payday: { en: 'Payday', ur: 'تنخواہ کا دن' },
    nextStep: { en: 'Next step', ur: 'اگلا قدم' },
    waitingPay: { en: 'Waiting payments', ur: 'منتظر ادائیگیاں' },
    nothingWaiting: { en: 'Nothing is waiting. You are all caught up.', ur: 'کچھ منتظر نہیں۔ سب کچھ مکمل ہے۔' },
    seeAll: { en: 'See all payments', ur: 'تمام ادائیگیاں دیکھیں' },
    recordPay: { en: 'Record a payment', ur: 'ادائیگی درج کریں' },
    balances: { en: 'Balances', ur: 'بیلنس' },
    balancesSub: { en: 'Advances, loans and float', ur: 'پیشگی، قرض اور فلوٹ' },
    rewards: { en: 'Rewards', ur: 'انعامات' },
    rewardsSub: { en: 'Budget, rules and goals', ur: 'بجٹ، اصول اور اہداف' },
    ledger: { en: 'Ledger', ur: 'کھاتہ' },
    ledgerSub: { en: 'Every entry, newest first', ur: 'ہر اندراج، تازہ ترین پہلے' },
    statement: { en: 'Period statement', ur: 'مدت کا گوشوارہ' },
    stNotSent: { en: 'Not sent yet', ur: 'ابھی بھیجا نہیں گیا' },
    stConfirmed: { en: 'Driver confirmed', ur: 'ڈرائیور نے تصدیق کی' },
    stSent: { en: 'Sent, waiting for the driver', ur: 'بھیج دیا، ڈرائیور کا انتظار' },
    sendStatement: { en: 'Send the statement', ur: 'گوشوارہ بھیجیں' },
    sendStatementBody: { en: 'The driver gets every line and answers Confirmed or Not confirmed.', ur: 'ڈرائیور کو ہر سطر ملے گی اور وہ تصدیق یا عدم تصدیق کرے گا۔' },
    proposeGoal: { en: 'Propose a goal', ur: 'ہدف تجویز کریں' },
    goalTarget: { en: 'Target', ur: 'ہدف کی تعداد' },
    weeklyScore: { en: 'Weekly score', ur: 'ہفتہ وار سکور' },
    cleanDays: { en: 'Clean on-time days', ur: 'صاف بروقت دن' },
    goalBody: { en: 'The goal exists only when the driver accepts it.', ur: 'ہدف تب بنتا ہے جب ڈرائیور قبول کرے۔' },
    thanksT: { en: 'Send a thank-you', ur: 'شکریہ بھیجیں' },
    thanksBody: { en: 'Paid from your reward budget.', ur: 'آپ کے انعامی بجٹ سے ادا ہو گا۔' },
    thanksSend: { en: 'Send', ur: 'بھیجیں' },
    reasons: [{ en: 'Careful in the rain', ur: 'بارش میں احتیاط' }, { en: 'On time all week', ur: 'پورا ہفتہ وقت پر' }, { en: 'Went the extra mile', ur: 'اضافی محنت' }],
    stNotConfirmed: { en: 'Driver has not confirmed', ur: 'ڈرائیور نے تصدیق نہیں کی' },
    unknown: { en: 'Not known yet', ur: 'ابھی معلوم نہیں' },
    // payrun
    payRun: { en: 'Pay run', ur: 'تنخواہ کی ادائیگی' },
    s0: { en: 'Approve hours', ur: 'اوقات منظور کریں' },
    s1: { en: 'Run pay', ur: 'تنخواہ تیار کریں' },
    s2: { en: 'Release', ur: 'جاری کریں' },
    s3: { en: 'Pay', ur: 'ادا کریں' },
    s4: { en: 'Driver answers', ur: 'ڈرائیور کا جواب' },
    hoursTotal: { en: 'Hours this period', ur: 'اس مدت کے اوقات' },
    openDuty: { en: 'Open duty (no end time)', ur: 'کھلی ڈیوٹی (اختتام نہیں)' },
    openDutyHelp: { en: 'Fix open duty on the day page before approving.', ur: 'منظوری سے پہلے ڈے صفحے پر کھلی ڈیوٹی درست کریں۔' },
    flagsTitle: { en: 'Hour flags', ur: 'اوقات کے نشان' },
    noFlags: { en: 'No hour flags. Clean period.', ur: 'اوقات پر کوئی نشان نہیں۔ صاف مدت۔' },
    approveHours: { en: 'Approve hours', ur: 'اوقات منظور کریں' },
    approveBody: { en: 'You approve the hours of this period. You can still correct a day before the run.', ur: 'آپ اس مدت کے اوقات منظور کرتے ہیں۔ تنخواہ تیار کرنے سے پہلے دن درست ہو سکتا ہے۔' },
    runPay: { en: 'Run pay', ur: 'تنخواہ تیار کریں' },
    runBody: { en: 'This works out the pay from the approved hours. Nothing is paid yet.', ur: 'منظور شدہ اوقات سے تنخواہ بنتی ہے۔ ابھی کچھ ادا نہیں ہوتا۔' },
    runAgain: { en: 'Run pay again', ur: 'تنخواہ دوبارہ تیار کریں' },
    stale: { en: 'The hours changed after this run. Run pay again so the numbers match.', ur: 'اس کے بعد اوقات بدل گئے۔ اعداد درست کرنے کے لیے دوبارہ تیار کریں۔' },
    revision: { en: 'Revision', ur: 'نظرثانی' },
    releaseTitle: { en: 'What do you want to do with this pay?', ur: 'اس تنخواہ کا کیا کرنا ہے؟' },
    oPaid: { en: 'Paid in full', ur: 'پوری ادا ہوئی' },
    oPartly: { en: 'Partly paid', ur: 'جزوی ادا ہوئی' },
    oHeld: { en: 'Hold', ur: 'روک لیں' },
    oVoided: { en: 'Void this run', ur: 'یہ تیاری منسوخ کریں' },
    oPending: { en: 'Waiting for release', ur: 'اجرا کا انتظار' },
    oPaidHelp: { en: 'You paid the whole amount.', ur: 'آپ نے پوری رقم ادا کر دی۔' },
    oPartlyHelp: { en: 'You paid some now and will pay the rest later.', ur: 'کچھ ابھی ادا کی، باقی بعد میں۔' },
    oHeldHelp: { en: 'Keep it for now. The driver sees it is on hold.', ur: 'فی الحال روکیں۔ ڈرائیور کو نظر آئے گا کہ رکی ہوئی ہے۔' },
    oVoidedHelp: { en: 'Cancel this run. You can run pay again.', ur: 'یہ تیاری ختم کریں۔ دوبارہ تیار ہو سکتی ہے۔' },
    releaseConfirm: { en: 'Confirm', ur: 'تصدیق' },
    releaseBody: { en: 'You are about to mark this pay run as:', ur: 'آپ اس تنخواہ کو یوں درج کرنے لگے ہیں:' },
    payNow: { en: 'Record the payment', ur: 'ادائیگی درج کریں' },
    payNowHelp: { en: 'After you pay by bank, Raast, wallet or cash, record it here.', ur: 'بینک، راست، والٹ یا نقد ادائیگی کے بعد یہاں درج کریں۔' },
    waitAnswer: { en: 'Waiting for the driver to answer received or not received.', ur: 'ڈرائیور کے "ملا" یا "نہیں ملا" کے جواب کا انتظار۔' },
    payslip: { en: 'Payslip lines', ur: 'پرچی کی سطریں' },
    noLines: { en: 'No lines yet. Run pay to see them.', ur: 'ابھی کوئی سطر نہیں۔ دیکھنے کے لیے تنخواہ تیار کریں۔' },
    total: { en: 'Total', ur: 'کل' },
    done: { en: 'Done', ur: 'مکمل' },
    // payments
    paymentsT: { en: 'Payments', ur: 'ادائیگیاں' },
    waitingG: { en: 'Waiting', ur: 'منتظر' },
    doneG: { en: 'Done', ur: 'مکمل' },
    noPayments: { en: 'No payments yet. Record one when you pay your driver.', ur: 'ابھی کوئی ادائیگی نہیں۔ ڈرائیور کو ادا کرتے ہی درج کریں۔' },
    // payment
    paymentT: { en: 'Payment', ur: 'ادائیگی' },
    timeline: { en: 'What happened', ur: 'کیا ہوا' },
    receipt: { en: 'Receipt', ur: 'رسید' },
    receiptNone: { en: 'No receipt photo attached.', ur: 'رسید کی تصویر نہیں لگی۔' },
    acts: { en: 'What you can do', ur: 'آپ کیا کر سکتے ہیں' },
    aPending: { en: 'Waiting for the driver. They get reminders.', ur: 'ڈرائیور کا انتظار۔ انہیں یاد دہانی ملتی ہے۔' },
    aPast: { en: 'No answer yet, past the window', ur: 'ابھی جواب نہیں، مدت گزر گئی' },
    aNotRec: { en: 'Driver says: not received', ur: 'ڈرائیور کہتا ہے: نہیں ملا' },
    aRec: { en: 'Driver says: received. Posted.', ur: 'ڈرائیور: مل گیا۔ درج ہو گیا۔' },
    aHanded: { en: 'Driver says: handed over. Posted.', ur: 'ڈرائیور: ہاتھ میں دیا گیا۔ درج ہو گیا۔' },
    aPostedNoAck: { en: 'Posted without the driver\'s answer', ur: 'ڈرائیور کے جواب کے بغیر درج' },
    aVoided: { en: 'Voided', ur: 'منسوخ' },
    pastHelp: { en: 'The driver has not answered. Check the evidence, then void it or post it without their answer.', ur: 'ڈرائیور نے جواب نہیں دیا۔ ثبوت دیکھیں، پھر منسوخ کریں یا ان کے جواب کے بغیر درج کریں۔' },
    notRecHelp: { en: 'The driver says the money did not arrive. Check your receipt before you decide.', ur: 'ڈرائیور کہتا ہے رقم نہیں پہنچی۔ فیصلے سے پہلے اپنی رسید دیکھیں۔' },
    seeEvidence: { en: 'Show the evidence', ur: 'ثبوت دکھائیں' },
    voidIt: { en: 'Void this payment', ur: 'یہ ادائیگی منسوخ کریں' },
    postNoAck: { en: 'Post without their answer', ur: 'ان کے جواب کے بغیر درج کریں' },
    voidBody: { en: 'This payment will be marked void. The driver sees it too.', ur: 'یہ ادائیگی منسوخ ہو جائے گی۔ ڈرائیور کو بھی نظر آئے گی۔' },
    postBody: { en: 'You post this payment without the driver\'s answer. The missing answer stays on record on both phones.', ur: 'آپ ڈرائیور کے جواب کے بغیر درج کرتے ہیں۔ جواب کی کمی دونوں فونوں پر درج رہے گی۔' },
    nothingToDo: { en: 'Nothing to do. This one is settled.', ur: 'کچھ کرنا نہیں۔ یہ طے ہو چکی۔' },
    // record
    recordT: { en: 'Record payment', ur: 'ادائیگی درج کریں' },
    kindQ: { en: 'What is this payment for?', ur: 'یہ ادائیگی کس لیے ہے؟' },
    methodQ: { en: 'How did you pay?', ur: 'آپ نے کیسے ادا کیا؟' },
    amountQ: { en: 'Amount (Rs)', ur: 'رقم (روپے)' },
    dateQ: { en: 'Date', ur: 'تاریخ' },
    refQ: { en: 'Reference or account on your receipt', ur: 'آپ کی رسید پر حوالہ یا اکاؤنٹ' },
    proposed: { en: 'We filled this in from your receipt. Check it.', ur: 'ہم نے رسید سے بھرا ہے۔ جانچ لیں۔' },
    receiptPhoto: { en: 'Receipt photo', ur: 'رسید کی تصویر' },
    receiptAttach: { en: 'Attach receipt (stand-in)', ur: 'رسید لگائیں (نمونہ)' },
    receiptAttached: { en: 'Receipt attached', ur: 'رسید لگ گئی' },
    receiptNeeded: { en: 'A receipt is needed for this method.', ur: 'اس طریقے کے لیے رسید ضروری ہے۔' },
    receiptOptional: { en: 'Cash needs no receipt photo.', ur: 'نقد کے لیے رسید کی تصویر ضروری نہیں۔' },
    payee: { en: 'Pay to', ur: 'وصول کنندہ' },
    payeeNone: { en: 'No account saved for the driver.', ur: 'ڈرائیور کا اکاؤنٹ محفوظ نہیں۔' },
    mismatch: { en: 'The account on your receipt does not match the driver\'s saved account. Check before you confirm.', ur: 'رسید کا اکاؤنٹ ڈرائیور کے محفوظ اکاؤنٹ سے مختلف ہے۔ تصدیق سے پہلے جانچ لیں۔' },
    confirmPay: { en: 'Record payment', ur: 'ادائیگی درج کریں' },
    confirmPayBody: { en: 'You record this payment. The driver is asked to answer received or not received.', ur: 'آپ یہ ادائیگی درج کرتے ہیں۔ ڈرائیور سے "ملا / نہیں ملا" پوچھا جائے گا۔' },
    needAmount: { en: 'Enter an amount first.', ur: 'پہلے رقم لکھیں۔' },
    needReceipt: { en: 'Attach the receipt first.', ur: 'پہلے رسید لگائیں۔' },
    recorded: { en: 'Payment recorded', ur: 'ادائیگی درج ہو گئی' },
    // balances
    advances: { en: 'Advances', ur: 'پیشگی' },
    loans: { en: 'Loans', ur: 'قرض' },
    float: { en: 'Float', ur: 'فلوٹ' },
    noAdvances: { en: 'No advances.', ur: 'کوئی پیشگی نہیں۔' },
    noLoans: { en: 'No loans.', ur: 'کوئی قرض نہیں۔' },
    outstanding: { en: 'left to repay', ur: 'واپسی باقی' },
    floatBal: { en: 'Float balance', ur: 'فلوٹ بیلنس' },
    floatAge: { en: 'Oldest unexplained spend', ur: 'سب سے پرانا بلا وضاحت خرچ' },
    days: { en: 'days', ur: 'دن' },
    adPending: { en: 'Pending', ur: 'منتظر' },
    adDisbursed: { en: 'Paid out', ur: 'ادا ہوئی' },
    adFailed: { en: 'Failed', ur: 'ناکام' },
    adRejected: { en: 'Rejected', ur: 'مسترد' },
    // loan
    loanT: { en: 'Loan', ur: 'قرض' },
    plan: { en: 'Plan', ur: 'منصوبہ' },
    planLine: { en: 'instalments of', ur: 'اقساط، ہر ایک' },
    version: { en: 'Plan version', ur: 'منصوبے کا ورژن' },
    instalments: { en: 'Instalments', ur: 'اقساط' },
    paid: { en: 'Paid', ur: 'ادا' },
    upcoming: { en: 'Upcoming', ur: 'آئندہ' },
    changePlan: { en: 'Change the plan', ur: 'منصوبہ بدلیں' },
    changeBody: { en: 'You start a new plan version. Paid instalments stay as they are.', ur: 'نیا منصوبہ شروع ہو گا۔ ادا شدہ اقساط جوں کی توں رہیں گی۔' },
    planChanged: { en: 'New plan version started', ur: 'نیا منصوبہ شروع ہو گیا' },
    fewer: { en: 'Fewer, larger instalments', ur: 'کم اقساط، بڑی رقم' },
    more: { en: 'More, smaller instalments', ur: 'زیادہ اقساط، چھوٹی رقم' },
    // rewards
    rewardsT: { en: 'Rewards', ur: 'انعامات' },
    budget: { en: 'Budget', ur: 'بجٹ' },
    cap: { en: 'Cap per driver', ur: 'فی ڈرائیور حد' },
    locked: { en: 'Locked: the period has started', ur: 'مقفل: مدت شروع ہو چکی' },
    open: { en: 'Open: set before the period starts', ur: 'کھلا: مدت شروع ہونے سے پہلے طے کریں' },
    rules: { en: 'Rules', ur: 'اصول' },
    goals: { en: 'Goals', ur: 'اہداف' },
    progress: { en: 'Progress', ur: 'پیش رفت' },
    proposed: { en: 'Proposed', ur: 'تجویز شدہ' },
    accepted: { en: 'Accepted', ur: 'قبول' },
    noGoals: { en: 'No goals yet.', ur: 'ابھی کوئی ہدف نہیں۔' },
    noRules: { en: 'No rules set.', ur: 'کوئی اصول طے نہیں۔' },
    pendingRewards: { en: 'Waiting for your approval', ur: 'آپ کی منظوری کا انتظار' },
    lockedHelp: { en: 'You cannot change the budget after the period starts.', ur: 'مدت شروع ہونے کے بعد بجٹ نہیں بدل سکتے۔' },
    // ledger
    ledgerT: { en: 'Ledger', ur: 'کھاتہ' },
    allTime: { en: 'All', ur: 'سب' },
    thisMonth: { en: 'This month', ur: 'اس ماہ' },
    voidedMark: { en: 'Voided', ur: 'منسوخ' },
    deductionMark: { en: 'Deduction', ur: 'کٹوتی' },
    withdraw: { en: 'Withdraw this deduction', ur: 'یہ کٹوتی واپس لیں' },
    withdrawBody: { en: 'The deduction is reversed and the entry shows as voided. The driver sees it.', ur: 'کٹوتی واپس ہو گی اور اندراج منسوخ دکھے گا۔ ڈرائیور کو نظر آئے گا۔' },
    withdrawn: { en: 'Deduction withdrawn', ur: 'کٹوتی واپس ہو گئی' },
    noRows: { en: 'No entries yet.', ur: 'ابھی کوئی اندراج نہیں۔' },
    reason: { en: 'Reason', ur: 'وجہ' },
    note: { en: 'Note', ur: 'نوٹ' },
    // common
    cancel: { en: 'Cancel', ur: 'منسوخ' },
    failed: { en: 'That did not work. Nothing was changed.', ur: 'یہ نہیں ہو سکا۔ کچھ نہیں بدلا۔' },
    okDone: { en: 'Done', ur: 'ہو گیا' },
    proceed: { en: 'Confirm', ur: 'تصدیق' },
    show: { en: 'Show', ur: 'دکھائیں' },
    hide: { en: 'Hide', ur: 'چھپائیں' },
    day: { en: 'Open the day', ur: 'دن کھولیں' }
  };

  var KIND = {
    salary: { en: 'Salary', ur: 'تنخواہ' }, pay: { en: 'Salary', ur: 'تنخواہ' }, wage: { en: 'Salary', ur: 'تنخواہ' },
    advance: { en: 'Advance', ur: 'پیشگی' }, loan: { en: 'Loan', ur: 'قرض' },
    loanInstalment: { en: 'Loan instalment', ur: 'قرض کی قسط' }, loan_instalment: { en: 'Loan instalment', ur: 'قرض کی قسط' },
    reward: { en: 'Reward', ur: 'انعام' }, bonus: { en: 'Bonus', ur: 'بونس' },
    expense: { en: 'Expense refund', ur: 'خرچ کی واپسی' }, reimbursement: { en: 'Expense refund', ur: 'خرچ کی واپسی' },
    float: { en: 'Float top-up', ur: 'فلوٹ' }, floatTopUp: { en: 'Float top-up', ur: 'فلوٹ' }, float_topup: { en: 'Float top-up', ur: 'فلوٹ' },
    settlement: { en: 'Final settlement', ur: 'حتمی حساب' }, finalSettlement: { en: 'Final settlement', ur: 'حتمی حساب' },
    final_settlement: { en: 'Final settlement', ur: 'حتمی حساب' },
    allowance: { en: 'Allowance', ur: 'الاؤنس' }, other: { en: 'Other', ur: 'دیگر' }
  };
  var METHOD = {
    bank: { en: 'Bank', ur: 'بینک' }, raast: { en: 'Raast', ur: 'راست' },
    wallet: { en: 'Wallet', ur: 'والٹ' }, cash: { en: 'Cash', ur: 'نقد' }
  };

  /* ---------- helpers ---------- */
  function T(d) { return (window.MD && MD.t) ? MD.t(d) : (d && (d.en || '')); }
  function tx(v) { // string or {en, ur}
    if (v == null) return '';
    if (typeof v === 'object') return T(v);
    return String(v);
  }
  function h(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    return e;
  }
  function kids(parent, list) {
    (list || []).forEach(function (c) { if (c) parent.appendChild(c); });
    return parent;
  }
  function humanize(k) {
    var s = String(k).replace(/[_-]+/g, ' ').replace(/([a-z])([A-Z])/g, '$1 $2').toLowerCase();
    return s.charAt(0).toUpperCase() + s.slice(1);
  }
  function kindLabel(k) {
    if (k == null) return T(S.unknown);
    if (typeof k === 'object') return T(k);
    return KIND[k] ? T(KIND[k]) : humanize(k);
  }
  function methodLabel(m) {
    if (m == null) return '';
    if (typeof m === 'object') return T(m);
    return METHOD[m] ? T(METHOD[m]) : humanize(m);
  }
  function rs(n) {
    if (n == null || isNaN(n)) return '—';
    var neg = n < 0, s = String(Math.abs(Math.round(n))).replace(/\B(?=(\d{3})+(?!\d))/g, ',');
    return (neg ? '-' : '') + 'Rs ' + s;
  }
  function dateShort(iso) {
    if (!iso) return '—';
    var d = new Date(iso);
    if (isNaN(d.getTime())) return String(iso).slice(0, 10);
    var m = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
    return d.getDate() + ' ' + m[d.getMonth()];
  }
  function ui() { return (window.MD && MD.ui) || {}; }
  function q(ctx, id, params) {
    try {
      var r = ctx.data.query(id, params);
      return r || {};
    } catch (e) { return {}; }
  }
  function wrap(children) {
    var d = h('div', 'money-page');
    kids(d, children);
    return d;
  }
  function group(title, children, extra) {
    var s = h('section', 'money-group' + (extra ? ' ' + extra : ''));
    if (title) s.appendChild(h('h2', 'money-group-title', tx(title)));
    kids(s, children);
    return s;
  }
  function btn(label, kind, onTap) {
    var b = ui().button ? ui().button({ label: tx(label), kind: kind || 'primary', onTap: onTap }) : null;
    if (!b) {
      b = h('button', 'money-btn money-btn-' + (kind || 'primary'), tx(label));
      b.type = 'button';
      b.addEventListener('click', onTap);
    }
    b.classList.add('money-block-btn');
    return b;
  }
  function mark(tone, label) {
    if (ui().statusMark) return ui().statusMark(tone, label);
    return h('span', 'money-mark money-mark-' + tone, label);
  }
  function row(o) {
    if (ui().listRow) return ui().listRow(o);
    var r = h('button', 'money-row');
    r.type = 'button';
    r.appendChild(h('span', 'money-row-t', o.title));
    if (o.sub) r.appendChild(h('span', 'money-row-s', o.sub));
    if (o.onTap) r.addEventListener('click', o.onTap);
    return r;
  }
  function empty(body) {
    if (ui().emptyState) return ui().emptyState({ title: '', body: tx(body) });
    return h('p', 'money-empty', tx(body));
  }
  function kv(label, value, strong) {
    var r = h('div', 'money-kv');
    r.appendChild(h('span', 'money-kv-k', tx(label)));
    r.appendChild(h('span', 'money-kv-v' + (strong ? ' money-strong' : ''), value));
    return r;
  }
  function note(text, tone) {
    return h('p', 'money-note' + (tone ? ' money-note-' + tone : ''), tx(text));
  }
  function bar(done, total) {
    var w = h('div', 'money-bar');
    var f = h('div', 'money-bar-fill');
    var pct = (total > 0 && done != null) ? Math.max(0, Math.min(100, Math.round(done / total * 100))) : 0;
    f.style.width = pct + '%';
    w.appendChild(f);
    w.setAttribute('role', 'progressbar');
    w.setAttribute('aria-valuenow', String(pct));
    return w;
  }

  // Run a command, show a toast, re-render.
  function act(ctx, cmd, okText, after) {
    var r;
    try { r = ctx.data.handle(cmd); } catch (e) { r = { ok: false }; }
    return Promise.resolve(r).then(function (res) {
      if (res && res.ok === false) { MD.toast(T(S.failed)); return false; }
      MD.toast(tx(okText || S.okDone));
      if (after) after(); else MD.rerender();
      return true;
    });
  }
  function moneyConfirm(title, body, label) {
    return MD.confirm({ title: tx(title), body: tx(body), confirmLabel: tx(label || S.proceed), money: true });
  }

  /* payment handshake: 7 values */
  function answerInfo(a) {
    switch (a) {
      case 'pending': return { tone: 'neutral', label: S.aPending, short: { en: 'Waiting for driver', ur: 'ڈرائیور کا انتظار' } };
      case 'past': return { tone: 'daily', label: S.aPast, short: { en: 'No answer, past window', ur: 'جواب نہیں، مدت گزری' } };
      case 'notReceived': return { tone: 'urgent', label: S.aNotRec, short: { en: 'Not received', ur: 'نہیں ملا' } };
      case 'received': return { tone: 'ok', label: S.aRec, short: { en: 'Received', ur: 'مل گیا' } };
      case 'handedOver': return { tone: 'ok', label: S.aHanded, short: { en: 'Handed over', ur: 'ہاتھ میں دیا' } };
      case 'postedNoAck': return { tone: 'record', label: S.aPostedNoAck, short: { en: 'Posted, no answer', ur: 'درج، جواب نہیں' } };
      case 'voided': return { tone: 'neutral', label: S.aVoided, short: { en: 'Voided', ur: 'منسوخ' } };
      default: return { tone: 'neutral', label: S.unknown, short: S.unknown };
    }
  }
  function paymentRow(p) {
    var info = answerInfo(p.answer);
    return row({
      title: kindLabel(p.kind) + ' · ' + rs(p.amount),
      sub: methodLabel(p.method) + (p.date ? ' · ' + dateShort(p.date) : ''),
      mark: mark(info.tone, T(info.short)),
      onTap: function () { MD.go('payment', { id: p.id }); }
    });
  }

  /* ---------- CSS ---------- */
  var css = [
    '.money-page{display:flex;flex-direction:column;gap:var(--sp-4);padding:var(--sp-4);color:var(--c-text);font-family:var(--font-ui);font-size:var(--fs-m);line-height:var(--lh-body)}',
    '[dir=rtl] .money-page{font-family:var(--font-urdu),var(--font-ui)}',
    '.money-group{display:flex;flex-direction:column;gap:var(--sp-2);background:var(--c-surface);border:1px solid var(--c-border);border-radius:var(--radius-m);padding:var(--sp-3);box-shadow:var(--shadow-1)}',
    '.money-group-title{margin:0;font-size:var(--fs-m);font-weight:var(--fw-strong);color:var(--c-text)}',
    '.money-hero{border-color:var(--c-primary)}',
    '.money-hero-num{font-size:var(--fs-num);font-weight:var(--fw-strong);line-height:var(--lh-tight)}',
    '.money-muted{color:var(--c-text-muted);font-size:var(--fs-s)}',
    '.money-strong{font-weight:var(--fw-strong)}',
    '.money-kv{display:flex;justify-content:space-between;gap:var(--sp-3);padding:var(--sp-1) 0;font-size:var(--fs-s)}',
    '.money-kv-k{color:var(--c-text-muted)}',
    '.money-note{margin:0;padding:var(--sp-2) var(--sp-3);border-radius:var(--radius-s);background:var(--c-surface-2);font-size:var(--fs-s);color:var(--c-text)}',
    '.money-note-warn{border-inline-start:4px solid var(--c-warn)}',
    '.money-note-urgent{border-inline-start:4px solid var(--c-urgent)}',
    '.money-note-ok{border-inline-start:4px solid var(--c-ok)}',
    '.money-block-btn{width:100%;min-height:var(--tap-min)}',
    '.money-btn{border:0;border-radius:var(--radius-m);padding:var(--sp-2) var(--sp-4);font-size:var(--fs-m);font-weight:var(--fw-strong);cursor:pointer}',
    '.money-btn-primary{background:var(--c-primary);color:var(--c-on-primary)}',
    '.money-btn-secondary{background:var(--c-surface-2);color:var(--c-text);border:1px solid var(--c-border)}',
    '.money-row{display:flex;flex-direction:column;align-items:flex-start;width:100%;min-height:var(--tap-min);padding:var(--sp-2) var(--sp-3);background:var(--c-surface-2);border:1px solid var(--c-border);border-radius:var(--radius-s);text-align:start;color:var(--c-text);font-family:inherit;cursor:pointer}',
    '.money-row-s{color:var(--c-text-muted);font-size:var(--fs-s)}',
    '.money-mark{display:inline-block;padding:0 var(--sp-2);border-radius:var(--radius-s);background:var(--c-surface-2);font-size:var(--fs-xs)}',
    '.money-steps{display:flex;flex-direction:column;gap:var(--sp-1)}',
    '.money-step{display:flex;align-items:center;gap:var(--sp-2);padding:var(--sp-2);border-radius:var(--radius-s);font-size:var(--fs-s);color:var(--c-text-muted)}',
    '.money-step-n{flex:none;display:inline-flex;align-items:center;justify-content:center;width:28px;height:28px;border-radius:50%;border:2px solid var(--c-border);font-weight:var(--fw-strong);font-size:var(--fs-s)}',
    '.money-step-done{color:var(--c-text)}',
    '.money-step-done .money-step-n{background:var(--c-ok);border-color:var(--c-ok);color:var(--c-on-primary)}',
    '.money-step-now{color:var(--c-text);font-weight:var(--fw-strong);background:var(--c-surface-2)}',
    '.money-step-now .money-step-n{border-color:var(--c-primary);color:var(--c-primary)}',
    '.money-strip{display:flex;gap:var(--sp-1)}',
    '.money-strip>span{flex:1;height:6px;border-radius:3px;background:var(--c-border)}',
    '.money-strip>span.on{background:var(--c-ok)}',
    '.money-strip>span.now{background:var(--c-primary)}',
    '.money-chips{display:flex;flex-wrap:wrap;gap:var(--sp-2)}',
    '.money-chip{min-height:var(--tap-min);padding:0 var(--sp-3);border-radius:var(--radius-l);border:1px solid var(--c-border);background:var(--c-surface);color:var(--c-text);font-family:inherit;font-size:var(--fs-s);cursor:pointer}',
    '.money-chip[aria-pressed=true]{background:var(--c-primary);color:var(--c-on-primary);border-color:var(--c-primary);font-weight:var(--fw-strong)}',
    '.money-label{display:flex;flex-direction:column;gap:var(--sp-1);font-size:var(--fs-s);color:var(--c-text-muted)}',
    '.money-input{min-height:var(--tap-min);padding:0 var(--sp-3);border:1px solid var(--c-border);border-radius:var(--radius-s);background:var(--c-bg);color:var(--c-text);font-family:inherit;font-size:var(--fs-m);width:100%;box-sizing:border-box}',
    '.money-input:focus-visible,.money-chip:focus-visible,.money-row:focus-visible{outline:3px solid var(--c-focus);outline-offset:2px}',
    '.money-receipt{display:flex;align-items:center;justify-content:center;min-height:96px;border:2px dashed var(--c-border);border-radius:var(--radius-m);background:var(--c-surface-2);color:var(--c-text-muted);font-size:var(--fs-s);text-align:center;padding:var(--sp-3)}',
    '.money-receipt-on{border-style:solid;border-color:var(--c-ok);color:var(--c-text)}',
    '.money-prop{display:grid;grid-template-columns:1fr 1fr;gap:var(--sp-2)}',
    '.money-tl{display:flex;flex-direction:column;gap:0;padding:0;margin:0;list-style:none}',
    '.money-tl li{position:relative;padding:var(--sp-2) var(--sp-3);padding-inline-start:var(--sp-5);font-size:var(--fs-s);border-inline-start:2px solid var(--c-border);margin-inline-start:var(--sp-2)}',
    '.money-tl li::before{content:"";position:absolute;inset-inline-start:-7px;top:12px;width:12px;height:12px;border-radius:50%;background:var(--c-border)}',
    '.money-tl li.done::before{background:var(--c-ok)}',
    '.money-tl li.now::before{background:var(--c-primary)}',
    '.money-tl li.bad::before{background:var(--c-urgent)}',
    '.money-tl-at{display:block;color:var(--c-text-muted);font-size:var(--fs-xs)}',
    '.money-bar{height:8px;border-radius:4px;background:var(--c-border);overflow:hidden}',
    '.money-bar-fill{height:100%;background:var(--c-primary);transition:width var(--dur-slow) var(--ease-out)}',
    '.money-line{display:flex;justify-content:space-between;gap:var(--sp-3);padding:var(--sp-2) 0;border-bottom:1px solid var(--c-border);font-size:var(--fs-s)}',
    '.money-line:last-child{border-bottom:0}',
    '.money-void{text-decoration:line-through;color:var(--c-text-muted)}',
    '.money-big-opt{display:flex;flex-direction:column;align-items:flex-start;gap:2px;width:100%;min-height:var(--tap-min);padding:var(--sp-3);border:1px solid var(--c-border);border-radius:var(--radius-m);background:var(--c-surface);color:var(--c-text);text-align:start;font-family:inherit;cursor:pointer}',
    '.money-big-opt:focus-visible{outline:3px solid var(--c-focus);outline-offset:2px}',
    '.money-big-opt small{color:var(--c-text-muted);font-size:var(--fs-xs)}',
    '.money-link{display:flex;justify-content:space-between;align-items:center;gap:var(--sp-2)}',
    '.money-empty{margin:0;color:var(--c-text-muted);font-size:var(--fs-s);text-align:center;padding:var(--sp-3)}',
    '@media (prefers-reduced-motion:reduce){.money-bar-fill{transition:none}}'
  ].join('\n');

  function injectCss() {
    if (document.querySelector('style[data-piece="money"]')) return;
    var s = document.createElement('style');
    s.setAttribute('data-piece', 'money');
    s.textContent = css;
    document.head.appendChild(s);
  }

  /* simple steps strip for the 5-step payrun */
  var STEP_KEYS = ['s0', 's1', 's2', 's3', 's4'];
  function stepList(cur) {
    var wrapEl = h('div', 'money-steps');
    var strip = h('div', 'money-strip');
    STEP_KEYS.forEach(function (k, i) {
      var sp = h('span', i < cur ? 'on' : (i === cur ? 'now' : ''));
      strip.appendChild(sp);
    });
    wrapEl.appendChild(strip);
    STEP_KEYS.forEach(function (k, i) {
      var r = h('div', 'money-step ' + (i < cur ? 'money-step-done' : (i === cur ? 'money-step-now' : '')));
      r.appendChild(h('span', 'money-step-n', i < cur ? '✓' : String(i + 1)));
      r.appendChild(h('span', '', T(S[k])));
      if (i === cur) r.setAttribute('aria-current', 'step');
      wrapEl.appendChild(r);
    });
    return wrapEl;
  }

  /* ---------- pages ---------- */

  // MONEY (tab home): period · waiting · balances links · statement
  function renderMoney(params, ctx) {
    injectCss();
    var d = q(ctx, 'money');
    var period = d.period || {};
    var pd = d.payday;
    var waiting = d.waiting || [];

    var hero;
    if (pd && pd.step != null) {
      var cur = Math.max(0, Math.min(4, pd.step));
      var steps = (pd.steps && pd.steps.length === 5) ? pd.steps.map(tx) : STEP_KEYS.map(function (k) { return T(S[k]); });
      hero = group(S.payday, [
        h('div', 'money-hero-num', rs(period.paySoFar)),
        h('div', 'money-muted', T(S.paySoFar) + ' · ' + dateShort(period.from) + ' – ' + dateShort(period.to)),
        stepList(cur),
        btn(steps[cur] || T(S.nextStep), 'primary', function () { MD.go('payrun', { period: period.from || period.to || null }); })
      ], 'money-hero');
    } else {
      hero = group(S.thisPeriod, [
        h('div', 'money-hero-num', rs(period.paySoFar)),
        h('div', 'money-muted', T(S.paySoFar) + (period.from ? ' · ' + dateShort(period.from) + ' – ' + dateShort(period.to) : ''))
      ], 'money-hero');
    }

    var wBody = [];
    if (waiting.length) {
      waiting.slice(0, 3).forEach(function (p) { wBody.push(paymentRow(p)); });
      wBody.push(btn(S.seeAll, 'secondary', function () { MD.go('payments'); }));
    } else {
      wBody.push(empty(S.nothingWaiting));
    }
    wBody.push(btn(S.recordPay, waiting.length ? 'secondary' : 'primary', function () { MD.go('record-payment'); }));
    var wTitle = T(S.waitingPay) + (waiting.length ? ' (' + waiting.length + ')' : '');
    var waitG = group(wTitle, wBody);

    var b = d.balances || {};
    var balG = group(S.balances, [
      row({
        title: T(S.balances),
        sub: T(S.balancesSub) + (b.float != null && typeof b.float !== 'object' ? ' · ' + rs(b.float) : ''),
        onTap: function () { MD.go('balances'); }
      }),
      row({ title: T(S.rewards), sub: T(S.rewardsSub), onTap: function () { MD.go('rewards'); } }),
      row({ title: T(S.ledger), sub: T(S.ledgerSub), onTap: function () { MD.go('ledger'); } })
    ]);

    var st = d.statement;
    var stInfo = st === 'confirmed' ? { t: 'ok', l: S.stConfirmed }
      : st === 'notConfirmed' ? { t: 'daily', l: S.stNotConfirmed }
      : st === 'notSent' ? { t: 'neutral', l: S.stNotSent }
      : st === 'sent' ? { t: 'daily', l: S.stSent }
      : { t: 'neutral', l: S.unknown };
    var stBody = [mark(stInfo.t, T(stInfo.l))];
    if (st === 'notSent') {
      stBody.push(btn(S.sendStatement, 'secondary', function () {
        MD.confirm({ title: tx(S.sendStatement), body: tx(S.sendStatementBody), confirmLabel: tx(S.sendStatement), money: false }).then(function (ok) {
          if (ok) act(ctx, { type: 'send_statement', command: 'send_statement', period: period.from || null }, S.okDone);
        });
      }));
    }
    var stG = group(S.statement, stBody);

    return wrap([hero, waitG, balG, stG]);
  }

  // PAYRUN
  function renderPayrun(params, ctx) {
    injectCss();
    var d = q(ctx, 'payrun', params);
    var step = Math.max(0, Math.min(4, d.step == null ? 0 : d.step));
    var period = d.period != null ? d.period : (params && params.period);
    var hours = d.hours || {};
    var body = [];

    if (d.stale && step >= 1) {
      body.push(note(S.stale, 'warn'));
    }

    var cmdBase = { period: period };
    var stepBody = [];

    if (step === 0) {
      stepBody.push(kv(S.hoursTotal, hours.total != null ? hours.total + ' h' : '—', true));
      if (hours.openDuty) {
        stepBody.push(note({ en: hours.openDuty + ' · ' + S.openDuty.en + '. ' + S.openDutyHelp.en, ur: hours.openDuty + ' · ' + S.openDuty.ur + '۔ ' + S.openDutyHelp.ur }, 'warn'));
      }
      var fl = hours.flags || [];
      if (fl.length) {
        stepBody.push(h('div', 'money-muted', T(S.flagsTitle)));
        fl.forEach(function (f) { stepBody.push(kv(kindLabel(f.kind), String(f.n))); });
      } else {
        stepBody.push(note(S.noFlags, 'ok'));
      }
      stepBody.push(btn(S.approveHours, 'primary', function () {
        MD.confirm({ title: tx(S.approveHours), body: tx(S.approveBody), confirmLabel: tx(S.approveHours), money: false }).then(function (ok) {
          if (ok) act(ctx, { type: 'approve_hours', period: period, command: 'approve_hours' }, S.okDone);
        });
      }));
    } else if (step === 1) {
      stepBody.push(note(S.runBody));
      stepBody.push(btn(d.stale ? S.runAgain : S.runPay, 'primary', function () {
        moneyConfirm(S.runPay, S.runBody, S.runPay).then(function (ok) {
          if (ok) act(ctx, { type: 'run_pay', command: 'run_pay', period: period }, S.okDone);
        });
      }));
    } else if (step === 2) {
      stepBody.push(h('div', 'money-muted', T(S.releaseTitle)));
      var opts = [
        ['paid', S.oPaid, S.oPaidHelp],
        ['partlyPaid', S.oPartly, S.oPartlyHelp],
        ['held', S.oHeld, S.oHeldHelp],
        ['voided', S.oVoided, S.oVoidedHelp]
      ];
      opts.forEach(function (o) {
        var b = h('button', 'money-big-opt');
        b.type = 'button';
        b.appendChild(h('span', 'money-strong', T(o[1])));
        b.appendChild(h('small', '', T(o[2])));
        b.addEventListener('click', function () {
          moneyConfirm(S.releaseConfirm, { en: S.releaseBody.en + ' ' + S.oPaid.en.replace(S.oPaid.en, o[1].en), ur: S.releaseBody.ur + ' ' + o[1].ur }, S.releaseConfirm).then(function (ok) {
            if (ok) act(ctx, { type: 'release_pay', command: 'release_pay', period: period, outcome: o[0] }, S.okDone);
          });
        });
        stepBody.push(b);
      });
    } else if (step === 3) {
      stepBody.push(note(S.payNowHelp));
      stepBody.push(btn(S.payNow, 'primary', function () { MD.go('record-payment', { period: period }); }));
    } else {
      stepBody.push(note(S.waitAnswer));
      stepBody.push(btn(S.seeAll, 'secondary', function () { MD.go('payments'); }));
    }

    var oc = d.outcome;
    var ocMap = {
      pending: ['neutral', S.oPending], paid: ['ok', S.oPaid], partlyPaid: ['daily', S.oPartly],
      voided: ['neutral', S.oVoided], held: ['daily', S.oHeld]
    };
    var ocInfo = ocMap[oc] || ['neutral', S.unknown];
    var head = group(S.payRun, [
      h('div', 'money-muted', (period != null && typeof period !== 'object' ? String(period) : (period && period.from ? dateShort(period.from) + ' – ' + dateShort(period.to) : '')) + (d.revision != null ? ' · ' + T(S.revision) + ' ' + d.revision : '')),
      stepList(step),
      mark(ocInfo[0], T(ocInfo[1]))
    ]);

    var lines = d.lines || [];
    var lineEls = [];
    var total = 0;
    lines.forEach(function (l) {
      total += (l.amount || 0);
      var r = h('div', 'money-line');
      r.appendChild(h('span', '', tx(l.label) + (l.source ? ' · ' + tx(l.source) : '')));
      r.appendChild(h('span', 'money-strong', rs(l.amount)));
      lineEls.push(r);
    });
    var slip;
    if (lines.length) {
      var tot = h('div', 'money-line');
      tot.appendChild(h('span', 'money-strong', T(S.total)));
      tot.appendChild(h('span', 'money-strong', rs(total)));
      lineEls.push(tot);
      slip = group(S.payslip, lineEls);
    } else {
      slip = group(S.payslip, [empty(S.noLines)]);
    }

    return wrap([head, group({ en: S[STEP_KEYS[step]].en, ur: S[STEP_KEYS[step]].ur }, body.concat(stepBody)), slip]);
  }

  // PAYMENTS
  function renderPayments(params, ctx) {
    injectCss();
    var d = q(ctx, 'payments');
    var w = d.waiting || [], dn = d.done || [];
    if (!w.length && !dn.length) {
      return wrap([group(S.paymentsT, [empty(S.noPayments), btn(S.recordPay, 'primary', function () { MD.go('record-payment'); })])]);
    }
    var wG = group(T(S.waitingG) + (w.length ? ' (' + w.length + ')' : ''), w.length ? w.map(paymentRow) : [empty(S.nothingWaiting)]);
    var dG = group(S.doneG, dn.length ? dn.map(paymentRow) : [empty(S.noPayments)]);
    return wrap([wG, dG, btn(S.recordPay, 'secondary', function () { MD.go('record-payment'); })]);
  }

  // PAYMENT detail
  function renderPayment(params, ctx) {
    injectCss();
    var d = q(ctx, 'payment', params);
    var info = answerInfo(d.answer);
    var head = group(kindLabel(d.kind), [
      h('div', 'money-hero-num', rs(d.amount)),
      h('div', 'money-muted', methodLabel(d.method)),
      mark(info.tone, T(info.label))
    ], 'money-hero');

    var tl = h('ol', 'money-tl');
    (d.steps || []).forEach(function (s) {
      var cls = s.state === 'done' ? 'done' : s.state === 'now' || s.state === 'current' ? 'now' : s.state === 'bad' || s.state === 'failed' ? 'bad' : '';
      var li = h('li', cls);
      li.appendChild(document.createTextNode(tx(s.label)));
      if (s.at) { var at = h('span', 'money-tl-at', dateShort(s.at)); li.appendChild(at); }
      tl.appendChild(li);
    });
    var tlG = group(S.timeline, [(d.steps && d.steps.length) ? tl : empty(S.unknown)]);

    var rc = h('div', 'money-receipt' + (d.receipt ? ' money-receipt-on' : ''), d.receipt ? T(S.receipt) + ' ✓' : T(S.receiptNone));
    var rcG = group(S.receipt, [rc]);

    var acts = [];
    var a = d.answer;
    if (a === 'past' || a === 'notReceived') {
      acts.push(note(a === 'past' ? S.pastHelp : S.notRecHelp, a === 'past' ? 'warn' : 'urgent'));
      acts.push(btn(S.seeEvidence, 'secondary', function () {
        var el = rc;
        el.classList.add('money-receipt-on');
        el.textContent = (d.receipt ? T(S.receipt) + ' ✓ · ' : '') + kindLabel(d.kind) + ' · ' + rs(d.amount) + ' · ' + methodLabel(d.method);
        el.scrollIntoView && el.scrollIntoView({ block: 'center' });
      }));
      acts.push(btn(S.postNoAck, 'primary', function () {
        moneyConfirm(S.postNoAck, S.postBody, S.postNoAck).then(function (ok) {
          if (ok) act(ctx, { type: 'post_without_ack', command: 'post_without_ack', paymentId: d.id || (params && params.id) }, S.okDone);
        });
      }));
      acts.push(btn(S.voidIt, 'secondary', function () {
        moneyConfirm(S.voidIt, S.voidBody, S.voidIt).then(function (ok) {
          if (ok) act(ctx, { type: 'void_payment', command: 'void_payment', paymentId: d.id || (params && params.id) }, S.okDone);
        });
      }));
    } else {
      acts.push(note(a === 'pending' ? S.aPending : S.nothingToDo, a === 'received' || a === 'handedOver' ? 'ok' : null));
    }
    return wrap([head, tlG, rcG, group(S.acts, acts)]);
  }

  // RECORD PAYMENT
  var DEFAULT_KINDS = ['salary', 'advance', 'loanInstalment', 'reward', 'bonus', 'expense', 'floatTopUp', 'settlement', 'other'];
  function renderRecord(params, ctx) {
    injectCss();
    var d = q(ctx, 'record-payment', params);
    var kinds = (d.kinds && d.kinds.length) ? d.kinds : DEFAULT_KINDS;
    var methods = (d.methods && d.methods.length) ? d.methods : ['bank', 'raast', 'wallet', 'cash'];
    var prop = d.proposal || null;
    var pay = d.payTo || {};
    var st = {
      kind: kinds[0],
      method: methods[0],
      amount: prop && prop.amount != null ? String(prop.amount) : '',
      date: prop && prop.date ? String(prop.date).slice(0, 10) : '',
      ref: prop && prop.ref ? String(prop.ref) : '',
      receipt: !!prop
    };
    var root = wrap([]);
    var warnBox = h('div', '');
    var recBox = h('div', '');
    var kindBtns = [], methBtns = [];

    function needsReceipt() { return st.method !== 'cash'; }
    function digitsTail(s) { var m = String(s || '').replace(/\D/g, ''); return m.length >= 4 ? m.slice(-4) : ''; }
    function isMismatch() {
      if (pay.mismatch) return true;
      var typed = digitsTail(st.ref);
      var saved = digitsTail(pay.masked) || digitsTail(pay.iban) || digitsTail(pay.raast);
      return !!(typed && saved && typed !== saved && !(prop && st.ref === String(prop.ref || '')));
    }
    function refresh() {
      kindBtns.forEach(function (b) { b.el.setAttribute('aria-pressed', String(b.v === st.kind)); });
      methBtns.forEach(function (b) { b.el.setAttribute('aria-pressed', String(b.v === st.method)); });
      warnBox.textContent = '';
      if (isMismatch()) warnBox.appendChild(note(S.mismatch, 'urgent'));
      recBox.textContent = '';
      var r = h('div', 'money-receipt' + (st.receipt ? ' money-receipt-on' : ''), st.receipt ? T(S.receiptAttached) + ' ✓' : (needsReceipt() ? T(S.receiptAttach) : T(S.receiptOptional)));
      r.setAttribute('role', 'button');
      r.tabIndex = 0;
      function tog() { st.receipt = !st.receipt; refresh(); }
      r.addEventListener('click', tog);
      r.addEventListener('keydown', function (e) { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); tog(); } });
      recBox.appendChild(r);
      if (needsReceipt() && !st.receipt) recBox.appendChild(h('p', 'money-muted', T(S.receiptNeeded)));
    }
    function chips(list, key, labeler, store) {
      var c = h('div', 'money-chips');
      list.forEach(function (v) {
        var b = h('button', 'money-chip', labeler(v));
        b.type = 'button';
        b.setAttribute('aria-pressed', 'false');
        b.addEventListener('click', function () { st[key] = v; refresh(); });
        store.push({ v: v, el: b });
        c.appendChild(b);
      });
      return c;
    }
    function input(label, key, type, mode) {
      var l = h('label', 'money-label');
      l.appendChild(document.createTextNode(tx(label)));
      var i = h('input', 'money-input');
      i.type = type || 'text';
      if (mode) i.inputMode = mode;
      i.value = st[key];
      i.addEventListener('input', function () { st[key] = i.value; if (key === 'ref') refresh(); });
      l.appendChild(i);
      return l;
    }

    var kindG = group(S.kindQ, [chips(kinds, 'kind', kindLabel, kindBtns)]);
    var methG = group(S.methodQ, [chips(methods, 'method', methodLabel, methBtns)]);

    var amtKids = [];
    if (prop) amtKids.push(note(S.proposed, 'ok'));
    amtKids.push(input(S.amountQ, 'amount', 'text', 'numeric'));
    amtKids.push(input(S.dateQ, 'date', 'date'));
    amtKids.push(input(S.refQ, 'ref', 'text'));
    amtKids.push(recBox);
    var amtG = group({ en: 'Amount and receipt', ur: 'رقم اور رسید' }, amtKids);

    var payBits = [];
    var maskedTxt = pay.masked || pay.iban || pay.raast || '';
    if (maskedTxt) {
      payBits.push(kv(S.payee, String(maskedTxt), true));
      if (pay.ref) payBits.push(kv({ en: 'Reference', ur: 'حوالہ' }, String(pay.ref)));
    } else {
      payBits.push(note(S.payeeNone, 'warn'));
    }
    payBits.push(warnBox);
    var payG = group(S.payee, payBits);

    var go = btn(S.confirmPay, 'primary', function () {
      var amount = parseInt(String(st.amount).replace(/[^\d]/g, ''), 10);
      if (!amount) { MD.toast(T(S.needAmount)); return; }
      if (needsReceipt() && !st.receipt) { MD.toast(T(S.needReceipt)); return; }
      var body = { en: S.confirmPayBody.en + ' ' + kindLabel(st.kind) + ' · ' + rs(amount) + ' · ' + methodLabel(st.method) + (isMismatch() ? '. ' + S.mismatch.en : ''), ur: S.confirmPayBody.ur + ' ' + kindLabel(st.kind) + ' · ' + rs(amount) + ' · ' + methodLabel(st.method) + (isMismatch() ? '۔ ' + S.mismatch.ur : '') };
      moneyConfirm(S.confirmPay, body, S.confirmPay).then(function (ok) {
        if (!ok) return;
        act(ctx, { type: 'record_payment', command: 'record_payment', kind: st.kind, method: st.method, amount: amount, date: st.date || null, ref: st.ref || null, receipt: st.receipt, mismatch: isMismatch(), period: params && params.period }, S.recorded, function () { MD.back(); });
      });
    });

    kids(root, [kindG, methG, amtG, payG, go]);
    refresh();
    return root;
  }

  // BALANCES
  var ADV = {
    pending: ['daily', S.adPending], disbursed: ['ok', S.adDisbursed],
    failed: ['urgent', S.adFailed], rejected: ['neutral', S.adRejected]
  };
  function renderBalances(params, ctx) {
    injectCss();
    var d = q(ctx, 'balances');
    var adv = d.advances || [], loans = d.loans || [], fl = d.float;
    var advG = group(S.advances, adv.length ? adv.map(function (a) {
      var m = ADV[a.state] || ['neutral', S.unknown];
      return row({ title: rs(a.amount), mark: mark(m[0], T(m[1])), sub: a.date ? dateShort(a.date) : undefined });
    }) : [empty(S.noAdvances)]);
    var loanG = group(S.loans, loans.length ? loans.map(function (l) {
      return row({
        title: rs(l.amount), sub: rs(l.outstanding) + ' ' + T(S.outstanding),
        onTap: function () { MD.go('loan', { id: l.id }); }
      });
    }) : [empty(S.noLoans)]);
    var fb = [];
    if (fl) {
      fb.push(kv(S.floatBal, rs(fl.balance), true));
      var age = fl.oldestUnexplainedDays;
      if (age != null) {
        fb.push(kv(S.floatAge, age + ' ' + T(S.days)));
        if (age > 7) fb.push(note({ en: 'Some float spending has gone unexplained for ' + age + ' days.', ur: 'فلوٹ کے کچھ خرچ ' + age + ' دن سے بلا وضاحت ہیں۔' }, 'warn'));
      }
    } else {
      fb.push(empty(S.unknown));
    }
    return wrap([advG, loanG, group(S.float, fb)]);
  }

  // LOAN
  function renderLoan(params, ctx) {
    injectCss();
    var d = q(ctx, 'loan', params);
    var plan = d.plan || {};
    var ins = d.instalments || [];
    var paidN = ins.filter(function (i) { return i.paid; }).length;
    var head = group(S.plan, [
      h('div', 'money-hero-num', rs(d.amount)),
      h('div', '', (plan.count != null ? plan.count : '—') + ' ' + T(S.planLine) + ' ' + rs(plan.instalment)),
      h('div', 'money-muted', T(S.version) + ' ' + (plan.version != null ? plan.version : '—')),
      ins.length ? bar(paidN, ins.length) : null,
      ins.length ? h('div', 'money-muted', paidN + ' / ' + ins.length + ' ' + T(S.paid).toLowerCase()) : null
    ], 'money-hero');
    var list = group(S.instalments, ins.length ? ins.map(function (i, n) {
      var r = h('div', 'money-line' + (i.paid ? '' : ''));
      r.appendChild(h('span', '', (n + 1) + '. ' + tx(i.period)));
      var right = h('span', '');
      right.appendChild(h('span', 'money-strong', rs(i.amount) + ' '));
      right.appendChild(mark(i.paid ? 'ok' : 'neutral', T(i.paid ? S.paid : S.upcoming)));
      r.appendChild(right);
      return r;
    }) : [empty(S.unknown)]);
    var change = group(S.changePlan, [
      btn(S.fewer, 'secondary', function () { changePlan(-1); }),
      btn(S.more, 'secondary', function () { changePlan(1); })
    ]);
    function changePlan(dir) {
      moneyConfirm(S.changePlan, S.changeBody, S.changePlan).then(function (ok) {
        if (ok) act(ctx, { type: 'change_loan_plan', command: 'change_loan_plan', loanId: d.id || (params && params.id), direction: dir }, S.planChanged);
      });
    }
    return wrap([head, list, change]);
  }

  // REWARDS
  function renderRewards(params, ctx) {
    injectCss();
    var d = q(ctx, 'rewards');
    var bud = group(S.budget, [
      kv(S.budget, rs(d.budget), true),
      kv(S.cap, rs(d.cap)),
      mark(d.locked ? 'neutral' : 'ok', T(d.locked ? S.locked : S.open)),
      d.locked ? h('p', 'money-muted', T(S.lockedHelp)) : null,
      (d.rules && d.rules.length) ? group(S.rules, d.rules.map(function (r) { return h('div', 'money-line', tx(r)); })) : note(S.noRules)
    ]);
    var goals = d.goals || [];
    var gG = group(S.goals, goals.length ? goals.map(function (g) {
      var box = h('div', 'money-group');
      var top = h('div', 'money-link');
      top.appendChild(h('span', 'money-strong', tx(g.title)));
      top.appendChild(mark(g.state === 'accepted' ? 'ok' : 'daily', T(g.state === 'accepted' ? S.accepted : S.proposed)));
      box.appendChild(top);
      if (g.target != null) {
        box.appendChild(bar(g.progress, g.target));
        box.appendChild(h('div', 'money-muted', T(S.progress) + ': ' + (g.progress != null ? g.progress : '—') + ' / ' + g.target));
      }
      return box;
    }) : [empty(S.noGoals)]);
    var pend = d.pending || [];
    var parts = [bud, gG];
    if (pend.length) {
      parts.push(group(S.pendingRewards, pend.map(function (p) {
        return row({ title: tx(p.title), sub: rs(p.amount), onTap: function () { MD.go('decision', { id: p.id }); } });
      })));
    }
    parts.push(goalForm(ctx), thanksForm(ctx));
    return wrap(parts);
  }

  // REWARDS: propose a goal (RWD-03) and send a thank-you (video 24-26)
  function chipRow(options, onPick) {
    var rowEl = h('div', 'money-chips');
    options.forEach(function (o, i) {
      var b = h('button', 'money-chip', T(o.label));
      b.type = 'button';
      b.addEventListener('click', function () {
        Array.prototype.forEach.call(rowEl.children, function (c) { c.setAttribute('aria-pressed', 'false'); });
        b.setAttribute('aria-pressed', 'true');
        onPick(o.value);
      });
      b.setAttribute('aria-pressed', String(i === 0));
      rowEl.appendChild(b);
    });
    if (options.length) onPick(options[0].value);
    return rowEl;
  }
  function goalForm(ctx) {
    var pick = { metric: 'cleanDays' };
    var target = h('input', 'money-input');
    target.type = 'number'; target.min = '1'; target.setAttribute('aria-label', tx(S.goalTarget));
    var metrics = chipRow([{ label: S.cleanDays, value: 'cleanDays' }, { label: S.weeklyScore, value: 'weeklyScore' }], function (v) { pick.metric = v; });
    return group(S.proposeGoal, [note(S.goalBody), metrics, target, btn(S.proposeGoal, 'primary', function () {
      var n = Number(target.value);
      if (!(n > 0)) { MD.toast(T(S.failed)); return; }
      act(ctx, { type: 'propose_goal', command: 'propose_goal', metric: pick.metric, target: n }, S.okDone);
    })]);
  }
  function thanksForm(ctx) {
    var pick = { amount: 1000, reason: S.reasons[0] };
    var amounts = chipRow([500, 1000, 2000].map(function (a) { return { label: { en: 'Rs ' + a, ur: 'Rs ' + a }, value: a }; }), function (v) { pick.amount = v; });
    var reasons = chipRow(S.reasons.map(function (r) { return { label: r, value: r }; }), function (v) { pick.reason = v; });
    return group(S.thanksT, [note(S.thanksBody), amounts, reasons, btn(S.thanksSend, 'primary', function () {
      moneyConfirm(S.thanksT, S.thanksBody, S.thanksSend).then(function (ok) {
        if (ok) act(ctx, { type: 'send_thanks', command: 'send_thanks', amount: pick.amount, reason: tx(pick.reason) }, S.okDone);
      });
    })]);
  }

  // LEDGER
  function renderLedger(params, ctx) {
    injectCss();
    var d = q(ctx, 'ledger');
    var rows = (d.rows || []).slice().sort(function (a, b) { return String(b.date).localeCompare(String(a.date)); });
    var st = { f: 'all' };
    var root = wrap([]);
    var list = h('div', 'money-group');
    var f = h('div', 'money-chips');
    var fb = [];
    [['all', S.allTime], ['month', S.thisMonth]].forEach(function (o) {
      var b = h('button', 'money-chip', T(o[1]));
      b.type = 'button';
      b.addEventListener('click', function () { st.f = o[0]; draw(); });
      fb.push([o[0], b]);
      f.appendChild(b);
    });
    function draw() {
      fb.forEach(function (x) { x[1].setAttribute('aria-pressed', String(x[0] === st.f)); });
      list.textContent = '';
      var now = new Date();
      var shown = rows.filter(function (r) {
        if (st.f === 'all') return true;
        var dt = new Date(r.date);
        return !isNaN(dt) && dt.getMonth() === now.getMonth() && dt.getFullYear() === now.getFullYear();
      });
      // stand-in data may sit in another month; fall back to all if nothing matches
      if (st.f === 'month' && !shown.length && rows.length) shown = rows.slice(0, 5);
      if (!shown.length) { list.appendChild(empty(S.noRows)); return; }
      shown.forEach(function (r) {
        var box = h('div', 'money-line');
        var left = h('div', '');
        var t = h('div', r.voided ? 'money-void' : 'money-strong', dateShort(r.date) + ' · ' + tx(r.label));
        left.appendChild(t);
        if (r.note) left.appendChild(h('div', 'money-muted', T(S.note) + ': ' + tx(r.note)));
        if (r.voided) left.appendChild(h('div', 'money-muted', T(S.voidedMark) + (r.reason ? ' · ' + T(S.reason) + ': ' + tx(r.reason) : '')));
        if (r.kind === 'deduction' && !r.voided) {
          var w = h('button', 'money-chip', T(S.withdraw));
          w.type = 'button';
          w.addEventListener('click', function () {
            moneyConfirm(S.withdraw, S.withdrawBody, S.withdraw).then(function (ok) {
              if (ok) act(ctx, { type: 'withdraw_deduction', command: 'withdraw_deduction', entryId: r.id }, S.withdrawn);
            });
          });
          left.appendChild(w);
        }
        var right = h('div', 'money-strong' + (r.voided ? ' money-void' : ''), rs(r.amount));
        box.appendChild(left);
        box.appendChild(right);
        list.appendChild(box);
      });
    }
    kids(root, [group(null, [f]), list]);
    draw();
    return root;
  }

  /* ---------- registration ---------- */
  function reg() {
    if (!window.MD || !MD.registerPage) return false;
    MD.registerPage('money', { tab: 'money', title: { en: 'Money', ur: 'رقم' }, render: renderMoney });
    MD.registerPage('payrun', { tab: 'money', title: S.payRun, render: renderPayrun });
    MD.registerPage('payments', { tab: 'money', title: S.paymentsT, render: renderPayments });
    MD.registerPage('payment', { tab: 'money', title: S.paymentT, render: renderPayment });
    MD.registerPage('record-payment', { tab: 'money', title: S.recordT, render: renderRecord });
    MD.registerPage('balances', { tab: 'money', title: S.balances, render: renderBalances });
    MD.registerPage('loan', { tab: 'money', title: S.loanT, render: renderLoan });
    MD.registerPage('rewards', { tab: 'money', title: S.rewardsT, render: renderRewards });
    MD.registerPage('ledger', { tab: 'money', title: S.ledgerT, render: renderLedger });
    return true;
  }
  reg();
})();
