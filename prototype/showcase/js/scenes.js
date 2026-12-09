/* THE SCENE LIST. This is the only file to edit to cut, reorder or retime the film.
   - A scene = { id, title, caption, dur (seconds), quiet:[from,to] (the stretch left for your voice), note, cues:[...] }.
   - `at` is seconds from the scene start. Every scene must start by drawing a screen on both phones (cues at 0),
     so that "jump to scene" works from anywhere.
   - To retime a scene change `dur` and the `at` of its cues. To drop a scene delete its block. To reorder, move the block
     (each scene starts by setting both phones, so the order does not matter to the player).
   - Optional `pace` (e.g. 0.8): the cue times were written for a longer scene and are squeezed by this factor, so a scene can be
     shortened by setting `dur` and `pace` (= new dur / old dur) without touching its cues. Used by scenes 1-8 and the first build's others.
   - The verbs a cue can use are listed at the top of js/player.js; the screens are in js/screens.js.
   d = the driver's phone (illustrative sketch), o = the owner's phone (the screens of docs\design\UI-PLAN.md).
   Names, amounts and places are stand-ins. */
(function () {
  'use strict';
  var SC = window.SC = window.SC || {};

  /* home states reused by several scenes */
  var DAY_NOT_STARTED = { mode: 'day', driverLine: 'Off duty', today: { tone: 'neutral', text: 'Not started', marks: [['neutral', 'Shift 08:00']] } };
  var DAY_ON = { mode: 'day', driverLine: 'On duty', today: { tone: 'ok', text: 'On duty · at Home', marks: [['ok', 'Present'], ['neutral', 'Synced just now']] } };
  var DAY_MOVING = { mode: 'day', driverLine: 'On duty', today: { tone: 'info', text: 'On duty · moving', marks: [['info', 'Driving'], ['ok', 'Live']] } };
  var DAY_CLOSED = { mode: 'day', driverLine: 'Off duty', today: { tone: 'neutral', text: 'Off duty · day closed', marks: [['ok', 'Present'], ['neutral', '7 h 40 · 62 km']] } };

  var EV_DUTY = { t: '08:00', title: 'Duty on', sub: 'At Home', tone: 'ok' };
  var EV_TRIP = { t: '08:41', title: 'Home → School', sub: '22 min · 6.4 km', tone: 'info' };
  var EV_ERRAND = { t: '11:31', title: 'Errand: Pharmacy', sub: 'Done', tone: 'ok' };
  var EV_FUEL = { t: '13:18', title: 'Fuel · 28.4 L', sub: 'Rs 8,236 · odometer 48,617', tone: 'info' };

  SC.scenes = [

    /* ---------------------------------------------------------------------------------------- */
    { id: 'signup', title: 'Sign up', caption: 'Both sign up', dur: 10, pace: 0.714, quiet: [9.5, 14],
      note: 'Two roles, one app. Each person creates a passkey on their own phone; nothing is shared yet.',
      cues: [
        { at: 0, clock: ['Day 1', '08:00'] },
        { at: 0, p: 'd', show: 'signup' }, { at: 0, p: 'o', show: 'signup' },
        { at: 1.6, p: 'o', tap: 'owner' }, { at: 1.9, p: 'o', add: { owner: 'on' } },
        { at: 3.2, p: 'd', tap: 'driver' }, { at: 3.5, p: 'd', add: { driver: 'on' } },
        { at: 5.0, p: 'o', tap: 'pk' }, { at: 5.3, p: 'o', add: { pk: 'ok' }, set: { pk: 'Passkey saved' } },
        { at: 6.6, p: 'd', tap: 'pk' }, { at: 6.9, p: 'd', add: { pk: 'ok' }, set: { pk: 'Passkey saved' } },
        { at: 8.6, p: 'o', show: 'o-home', props: { mode: 'setup', done: [] } },
        { at: 8.6, p: 'd', show: 'd-join', props: {} }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'invite', title: 'Invite code', caption: 'The owner invites the driver', dur: 12, pace: 0.75, quiet: [9, 16],
      note: 'The code is shown in person and lives ten minutes. The owner side keeps a chain: only the next steps are on the home page.',
      cues: [
        { at: 0, clock: ['Day 1', '08:05'] },
        { at: 0, p: 'o', show: 'o-home', props: { mode: 'setup', done: [] } },
        { at: 0, p: 'd', show: 'd-join', props: {} },
        { at: 1.6, p: 'o', tap: 'step-invite' },
        { at: 2.0, p: 'o', show: 'o-invite', props: { code: '4719', cd: '10:00' } },
        { at: 2.4, p: 'o', count: { key: 'cd', from: 600, to: 584, dur: 16, fmt: 'mmss' } },
        { at: 4.0, beam: 'o>d', kind: 'person', label: 'in person' },
        { at: 5.3, p: 'd', tap: 'b1' }, { at: 5.4, p: 'd', set: { b1: '4' } },
        { at: 5.8, p: 'd', set: { b2: '7' } }, { at: 6.2, p: 'd', set: { b3: '1' } }, { at: 6.6, p: 'd', set: { b4: '9' } },
        { at: 7.4, p: 'd', tap: 'join' },
        { at: 7.9, p: 'd', show: 'd-profile', props: {} },
        { at: 8.0, p: 'o', show: 'o-home', props: { mode: 'setup', done: ['invite'], waiting: ['profile'], joined: true }, fx: 'back' },
        { at: 8.2, p: 'o', push: { tone: 'info', title: 'Imran joined', text: 'Waiting for his profile' } }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'profile', title: 'Profile and approval', caption: 'The owner approves the profile', dur: 14, pace: 0.778, quiet: [14, 18],
      note: 'The driver photographs documents with the app camera; the owner sees the evidence and one decision. Duty cannot start before the owner accepts.',
      cues: [
        { at: 0, clock: ['Day 1', '08:15'] },
        { at: 0, p: 'o', show: 'o-home', props: { mode: 'setup', done: ['invite'], waiting: ['profile'], joined: true } },
        { at: 0, p: 'd', show: 'd-profile', props: {} },
        { at: 1.2, p: 'd', add: { nic: 'ok' } }, { at: 2.0, p: 'd', add: { nic2: 'ok' } }, { at: 2.8, p: 'd', add: { lic: 'ok' } },
        { at: 3.6, p: 'd', add: { selfie: 'ok' } }, { at: 4.4, p: 'd', add: { photo: 'ok' } },
        { at: 5.2, p: 'd', add: { fields: 'filled' } },
        { at: 6.8, p: 'd', tap: 'send' },
        { at: 7.1, beam: 'd>o' },
        { at: 7.5, p: 'd', show: 'd-status', props: { stage: 'waiting' } },
        { at: 8.0, p: 'o', push: { tone: 'info', title: 'Profile to decide', text: 'Imran sent his documents' } },
        { at: 8.0, p: 'o', show: 'o-home', props: { mode: 'setup', done: ['invite', 'profile'], joined: true } },
        { at: 9.8, p: 'o', tap: 'step-accept' },
        { at: 10.2, p: 'o', show: 'o-decision', props: {} },
        { at: 12.6, p: 'o', tap: 'accept' },
        { at: 13.0, p: 'o', show: 'o-home', props: { mode: 'setup', done: ['invite', 'profile', 'accept'], waiting: ['contract'], joined: true }, fx: 'back' },
        { at: 13.2, beam: 'o>d' },
        { at: 13.7, p: 'd', show: 'd-status', props: { stage: 'accepted' } }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'setup', title: 'Setup finishes', caption: 'Setup, on both phones', dur: 12, pace: 0.75, quiet: [12, 16],
      note: 'The owner works down the chain (places, shifts, vehicle, pay). The driver reads a notice before each permission, then gives consent.',
      cues: [
        { at: 0, clock: ['Day 1', '08:30'] },
        { at: 0, p: 'o', show: 'o-home', props: { mode: 'setup', done: ['invite', 'profile', 'accept'], waiting: ['contract'], joined: true } },
        { at: 0, p: 'd', show: 'd-perm', props: { which: 'notif' } },
        { at: 1.6, p: 'd', tap: 'allow' }, { at: 2.0, p: 'd', show: 'd-perm', props: { which: 'loc' } },
        { at: 1.8, p: 'o', show: 'o-home', props: { mode: 'setup', done: ['invite', 'profile', 'accept', 'places'], waiting: ['contract'], joined: true } },
        { at: 3.6, p: 'd', tap: 'allow' }, { at: 4.0, p: 'd', show: 'd-perm', props: { which: 'batt' } },
        { at: 3.8, p: 'o', show: 'o-home', props: { mode: 'setup', done: ['invite', 'profile', 'accept', 'places', 'shifts'], waiting: ['contract'], joined: true } },
        { at: 5.8, p: 'd', tap: 'allow' }, { at: 6.2, p: 'd', show: 'd-consent', props: {} },
        { at: 5.8, p: 'o', show: 'o-home', props: { mode: 'setup', done: ['invite', 'profile', 'accept', 'places', 'shifts', 'vehicle'], waiting: ['contract'], joined: true } },
        { at: 7.8, p: 'o', show: 'o-home', props: { mode: 'setup', done: ['invite', 'profile', 'accept', 'places', 'shifts', 'vehicle', 'pay', 'face'], waiting: ['contract'], joined: true } },
        { at: 7.4, p: 'd', add: { c1: 'on' } }, { at: 7.9, p: 'd', add: { c2: 'on' } }, { at: 8.4, p: 'd', add: { c3: 'on' } },
        { at: 9.6, p: 'd', tap: 'accept' },
        { at: 10.0, beam: 'd>o' },
        { at: 10.6, p: 'o', show: 'o-home', props: { mode: 'setup', done: ['invite', 'profile', 'accept', 'places', 'shifts', 'vehicle', 'pay', 'face', 'contract'], joined: true } },
        { at: 10.6, p: 'd', show: 'd-duty', props: { on: false } }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'duty', title: 'Duty on', caption: 'The driver starts duty', dur: 10, pace: 0.714, quiet: [7, 14],
      note: 'Duty starts only by the driver’s tap. The owner’s Today line is one fused status: duty, place, verdict, freshness.',
      cues: [
        { at: 0, clock: ['Day 2 · Mon', '08:00'] },
        { at: 0, p: 'o', show: 'o-home', props: DAY_NOT_STARTED },
        { at: 0, p: 'd', show: 'd-duty', props: { on: false } },
        { at: 1.8, p: 'd', tap: 'duty' },
        { at: 2.2, p: 'd', show: 'd-duty', props: { on: true, line: 'Monday' } },
        { at: 2.6, beam: 'd>o' },
        { at: 3.2, p: 'o', show: 'o-home', props: Object.assign({ hlToday: true }, DAY_ON) },
        { at: 5.6, p: 'o', tap: 'today' },
        { at: 6.0, p: 'o', show: 'o-day', props: { status: 'On duty', events: [Object.assign({ isNew: true }, EV_DUTY)] } }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'trip', title: 'On the road', caption: 'A trip, seen live', dur: 16, pace: 0.8, quiet: [13.5, 20],
      note: 'A prompt on leaving a place starts the trip. The owner sees the same dot move; afterwards the day shows the trip in order.',
      cues: [
        { at: 0, clock: ['Day 2 · Mon', '08:35'] },
        { at: 0, p: 'o', show: 'o-home', props: DAY_ON },
        { at: 0, p: 'd', show: 'd-duty', props: { on: true, line: 'Monday' } },
        { at: 1.2, p: 'd', push: { tone: 'info', title: 'Leaving Home', text: 'Start a trip?' } },
        { at: 2.6, p: 'd', tap: 'push' },
        { at: 3.0, p: 'd', show: 'd-trip', props: { line: 'Home → School', sub: 'Trip running' } },
        { at: 3.2, p: 'd', path: { from: 3.2, dur: 9 } },
        { at: 3.4, beam: 'd>o' },
        { at: 3.8, p: 'o', show: 'o-home', props: DAY_MOVING },
        { at: 5.2, p: 'o', tap: 'today' },
        { at: 5.6, p: 'o', show: 'o-live', props: { line: 'Imran · on duty' } },
        { at: 5.8, p: 'o', path: { from: 3.2, dur: 9 } },
        { at: 7.2, beam: 'd>o' }, { at: 10.4, beam: 'd>o' },
        { at: 12.4, p: 'd', set: { tripline: 'Arrived · School', tripsub: '6.4 km · 22 min' } },
        { at: 12.6, beam: 'd>o' },
        { at: 13.2, p: 'o', show: 'o-day', props: { status: 'On duty · at School', events: [EV_DUTY, Object.assign({ isNew: true }, EV_TRIP)] }, fx: 'back' }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'errand', title: 'Errand', caption: 'The owner sends an errand', dur: 16, pace: 0.8, quiet: [17.5, 20],
      note: 'The owner asks, the driver answers with taps (no free text). Each tap by the driver moves the owner’s timeline one step.',
      cues: [
        { at: 0, clock: ['Day 2 · Mon', '11:00'] },
        { at: 0, p: 'o', show: 'o-home', props: DAY_ON },
        { at: 0, p: 'd', show: 'd-duty', props: { on: true, line: 'Monday' } },
        { at: 1.5, p: 'o', tap: 'errand' },
        { at: 1.9, p: 'o', show: 'o-errand', props: { stage: 'compose' } },
        { at: 3.2, p: 'o', tap: 'pl-pharm' }, { at: 3.5, p: 'o', add: { 'pl-pharm': 'on' } },
        { at: 5.0, p: 'o', tap: 'send' },
        { at: 5.4, p: 'o', show: 'o-errand', props: { stage: 'status', state: 'requested' } },
        { at: 5.8, beam: 'o>d' },
        { at: 6.4, p: 'd', push: { tone: 'info', title: 'New errand', text: 'Pharmacy · 11:30' } },
        { at: 6.4, p: 'd', show: 'd-errand', props: { state: 'requested' } },
        { at: 8.0, p: 'd', tap: 'accept' }, { at: 8.4, p: 'd', show: 'd-errand', props: { state: 'accepted' } },
        { at: 8.7, beam: 'd>o' }, { at: 9.3, p: 'o', show: 'o-errand', props: { stage: 'status', state: 'accepted' } },
        { at: 10.6, p: 'd', tap: 'go' }, { at: 11.0, p: 'd', show: 'd-errand', props: { state: 'en_route' } },
        { at: 11.3, beam: 'd>o' }, { at: 11.9, p: 'o', show: 'o-errand', props: { stage: 'status', state: 'en_route' } },
        { at: 13.4, p: 'd', tap: 'arrive' }, { at: 13.8, p: 'd', show: 'd-errand', props: { state: 'at_place' } },
        { at: 14.1, beam: 'd>o' }, { at: 14.7, p: 'o', show: 'o-errand', props: { stage: 'status', state: 'at_place' } },
        { at: 15.8, p: 'd', tap: 'done' }, { at: 16.2, p: 'd', show: 'd-errand', props: { state: 'done' } },
        { at: 16.5, beam: 'd>o' }, { at: 17.1, p: 'o', show: 'o-errand', props: { stage: 'status', state: 'done' } }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'fuel', title: 'Fuel fill', caption: 'Fuel, with its evidence', dur: 10, pace: 0.714, quiet: [10.5, 14],
      note: 'Three in-app photos (pump, odometer, receipt); the app proposes the figures and the driver confirms. The owner’s day gets one line.',
      cues: [
        { at: 0, clock: ['Day 2 · Mon', '13:15'] },
        { at: 0, p: 'o', show: 'o-day', props: { status: 'On duty', events: [EV_DUTY, EV_TRIP, EV_ERRAND] }, fx: 'fade' },
        { at: 0, p: 'd', show: 'd-cam', props: { what: 'pump' } },
        { at: 1.4, p: 'd', tap: 'shutter' }, { at: 1.6, p: 'd', add: { cam: 'flash' } },
        { at: 2.5, p: 'd', show: 'd-cam', props: { what: 'odo' } },
        { at: 3.9, p: 'd', tap: 'shutter' }, { at: 4.1, p: 'd', add: { cam: 'flash' } },
        { at: 5.0, p: 'd', show: 'd-cam', props: { what: 'receipt' } },
        { at: 6.4, p: 'd', tap: 'shutter' }, { at: 6.6, p: 'd', add: { cam: 'flash' } },
        { at: 7.5, p: 'd', show: 'd-fuel', props: {} },
        { at: 9.2, p: 'd', tap: 'confirm' },
        { at: 9.5, beam: 'd>o' },
        { at: 10.0, p: 'o', show: 'o-day', props: { status: 'On duty', events: [EV_DUTY, EV_TRIP, EV_ERRAND, { t: '13:18', title: 'Fuel · 28.4 L', sub: 'Rs 8,236 · odometer 48,617', tone: 'info', isNew: true }] } }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'checks', title: 'Checklist and leave', caption: 'A checklist, and a leave request', dur: 20, quiet: [16, 20],
      note: 'The owner publishes a checklist once and binds it to a moment (here: before every trip). The driver answers it on the phone and the owner’s day gets one line. Leave is a request the owner decides; approved leave does not break a streak.',
      cues: [
        { at: 0, clock: ['Day 2 · Mon', '13:40'] },
        { at: 0, p: 'o', show: 'o-template', props: {} },
        { at: 0, p: 'd', show: 'd-duty', props: { on: true, line: 'Monday' } },
        { at: 1.0, p: 'd', push: { tone: 'info', title: 'Before trip', text: 'Checklist · 4 steps' } },
        { at: 2.0, p: 'd', show: 'd-check', props: {} },
        { at: 2.8, p: 'd', add: { c1: 'on' } }, { at: 3.5, p: 'd', add: { c2: 'on' } }, { at: 4.2, p: 'd', add: { c3: 'on' } }, { at: 4.9, p: 'd', add: { c4: 'on' } },
        { at: 5.8, p: 'd', tap: 'fin' }, { at: 6.1, p: 'd', show: 'd-check', props: { done: true } },
        { at: 6.4, beam: 'd>o' },
        { at: 7.0, p: 'o', show: 'o-day', props: { status: 'On duty', events: [EV_DUTY, EV_TRIP, EV_ERRAND, EV_FUEL, { t: '13:46', title: 'Checklist: Before trip', sub: '4 of 4 · photo attached', tone: 'ok', isNew: true }] } },
        { at: 8.8, p: 'd', show: 'd-leave', props: { stage: 'form' } },
        { at: 9.6, p: 'd', tap: 'dt1' }, { at: 9.8, p: 'd', add: { dt1: 'on' } }, { at: 10.2, p: 'd', add: { dt2: 'on' } },
        { at: 10.8, p: 'd', tap: 'send' }, { at: 11.1, p: 'd', show: 'd-leave', props: { stage: 'sent' } },
        { at: 11.3, beam: 'd>o' },
        { at: 11.9, p: 'o', push: { tone: 'info', title: 'Leave to decide', text: 'Imran · Fri 3 – Sat 4 Jan' } },
        { at: 12.1, p: 'o', show: 'o-dec', props: { title: 'Leave request', sub: 'Casual leave', label: 'Details', rows: [['Days', 'Fri 3 – Sat 4 Jan'], ['Kind', 'Casual'], ['Shift days', '2']], marks: [['ok', 'Streak is not broken']], ok: 'Approve', no: 'Decline' } },
        { at: 13.6, p: 'o', tap: 'ok' },
        { at: 13.9, beam: 'o>d' },
        { at: 14.5, p: 'd', show: 'd-leave', props: { stage: 'ok' } },
        { at: 14.5, p: 'o', show: 'o-home', props: DAY_ON, fx: 'back' }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'find', title: 'Find my driver', caption: 'The owner looks for the car', dur: 10, pace: 0.833, quiet: [8.5, 12],
      note: 'A 15-minute session. The driver’s phone shows a notice for its whole length; the owner sees an arrow and a distance range.',
      cues: [
        { at: 0, clock: ['Day 2 · Mon', '15:30'] },
        { at: 0, p: 'o', show: 'o-home', props: DAY_ON },
        { at: 0, p: 'd', show: 'd-duty', props: { on: true, line: 'Monday' } },
        { at: 1.2, p: 'o', tap: 'find' },
        { at: 1.6, p: 'o', show: 'o-find', props: { mode: 'live', dist: '300–400 m', deg: 40 } },
        { at: 2.0, beam: 'o>d' },
        { at: 2.6, p: 'd', show: 'd-duty', props: { on: true, line: 'Monday', finding: true } },
        { at: 4.2, p: 'o', set: { dist: '150–250 m' }, style: { arrow: 'transform:rotate(18deg)' } },
        { at: 6.2, p: 'o', show: 'o-find', props: { mode: 'close', dist: 'Under 50 m', deg: 0 } },
        { at: 8.4, p: 'o', show: 'o-find', props: { mode: 'ended' } },
        { at: 8.4, p: 'd', show: 'd-duty', props: { on: true, line: 'Monday' } }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'safety', title: 'Traffic and emergency', caption: 'Two alerts: traffic, then an emergency', dur: 14, quiet: [10.5, 14],
      note: 'A traffic alert is worded as its effect on a trip or pickup and reaches both phones. An emergency is one tap and a kind (accident, breakdown, other); it is urgent, not a flag, and carries time, position and a call button.',
      cues: [
        { at: 0, clock: ['Day 2 · Mon', '16:20'] },
        { at: 0, p: 'o', show: 'o-home', props: DAY_ON },
        { at: 0, p: 'd', show: 'd-duty', props: { on: true, line: 'Monday' } },
        { at: 1.0, p: 'o', push: { tone: 'warn', title: 'Closure near School', text: 'The 17:00 pickup may be late' } },
        { at: 1.0, p: 'd', push: { tone: 'warn', title: 'Closure near School', text: 'The 17:00 pickup may be late' } },
        { at: 1.5, p: 'o', show: 'o-home', props: { mode: 'day', hlNeeds: true, driverLine: 'On duty', today: DAY_ON.today, needs: { urgent: 0, daily: 1, record: 0, top: { title: 'Closure near School', sub: 'The 17:00 pickup may be late', tone: 'warn' } } } },
        { at: 1.5, p: 'd', show: 'd-alert', props: {} },
        { at: 4.4, clock: ['Day 2 · Mon', '16:34'] },
        { at: 4.4, p: 'd', show: 'd-sos', props: { stage: 'pick' } },
        { at: 5.4, p: 'd', tap: 'sos-brk' }, { at: 5.6, p: 'd', add: { 'sos-brk': 'on' } },
        { at: 6.2, p: 'd', show: 'd-sos', props: { stage: 'sent' } },
        { at: 6.5, beam: 'd>o' },
        { at: 7.1, p: 'o', push: { tone: 'urgent', title: 'Emergency · Breakdown', text: 'Imran · 16:34' } },
        { at: 7.3, p: 'o', show: 'o-sos', props: {} },
        { at: 9.0, p: 'o', tap: 'call' }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'close', title: 'End of day', caption: 'Duty ends', dur: 8, pace: 0.8, quiet: [4.5, 10],
      note: 'The driver ends duty; the owner’s Today closes with the day’s hours and distance. Nothing for the owner to do.',
      cues: [
        { at: 0, clock: ['Day 2 · Mon', '17:30'] },
        { at: 0, p: 'o', show: 'o-home', props: DAY_ON },
        { at: 0, p: 'd', show: 'd-duty', props: { on: true, line: 'Monday', end: true } },
        { at: 1.8, p: 'd', tap: 'end' },
        { at: 2.2, p: 'd', show: 'd-duty', props: { on: false, line: 'Monday', summary: true } },
        { at: 2.6, beam: 'd>o' },
        { at: 3.2, p: 'o', show: 'o-home', props: Object.assign({ hlToday: true }, DAY_CLOSED) }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'flag', title: 'A late start, flagged', caption: 'Something needs the owner', dur: 24, pace: 0.857, quiet: [25, 28],
      note: 'The app never accuses: it raises a flag with its evidence, and only the owner can turn it into a deduction. The driver then gets the evidence and a plain explanation, with no reply field.',
      cues: [
        { at: 0, clock: ['Day 3 · Tue', '08:20'] },
        { at: 0, p: 'o', show: 'o-home', props: { mode: 'day', driverLine: 'Off duty', today: { tone: 'warn', text: 'Not started', marks: [['warn', 'Grace passed'], ['neutral', 'Shift 08:00']] } } },
        { at: 0, p: 'd', show: 'd-duty', props: { on: false } },
        { at: 1.4, p: 'o', push: { tone: 'urgent', title: 'Duty not started', text: 'Shift 08:00 + 15 min grace' } },
        { at: 1.8, p: 'o', show: 'o-home', props: { mode: 'urgent', hlNeeds: true, driverLine: 'Off duty', needs: { urgent: 1, daily: 0, record: 0, top: { title: 'Duty not started', sub: 'Shift 08:00 + 15 min grace' } }, today: { tone: 'warn', text: 'Not started', marks: [['warn', 'Grace passed'], ['neutral', 'Shift 08:00']] } } },
        { at: 4.2, p: 'o', tap: 'open-flag' },
        { at: 4.6, p: 'o', show: 'o-flag', props: {} },
        { at: 6.0, clock: ['Day 3 · Tue', '08:42'] },
        { at: 6.0, p: 'd', tap: 'duty' }, { at: 6.4, p: 'd', show: 'd-duty', props: { on: true, line: 'Tuesday' } },
        { at: 6.8, beam: 'd>o' },
        { at: 7.4, p: 'o', show: 'o-flag', props: { started: '08:42' } },
        { at: 9.0, p: 'o', tap: 'evidence' },
        { at: 9.4, p: 'o', show: 'o-evidence', props: {} },
        { at: 13.2, p: 'o', show: 'o-flag', props: { started: '08:42' }, fx: 'back' },
        { at: 14.4, p: 'o', tap: 'confirm' },
        { at: 14.8, p: 'o', show: 'o-flag', props: { started: '08:42', sheet: 'confirm' } },
        { at: 16.4, p: 'o', tap: 'sheet-ok' },
        { at: 16.8, p: 'o', show: 'o-flag', props: { started: '08:42', sheet: 'auth' } },
        { at: 19.0, p: 'o', show: 'o-flag', props: { started: '08:42', sheet: 'done' } },
        { at: 21.0, beam: 'o>d' },
        { at: 21.6, p: 'd', push: { tone: 'urgent', title: 'Pay notice', text: 'A deduction of Rs 800' } },
        { at: 21.6, p: 'd', show: 'd-deduction', props: {} },
        { at: 24.0, p: 'd', set: { seen: '<span class="sc-mark sc-mark--ok"><i></i>Seen</span>' } },
        { at: 24.2, beam: 'd>o' },
        { at: 24.8, p: 'o', show: 'o-home', props: { mode: 'day', driverLine: 'On duty', today: { tone: 'ok', text: 'On duty · at Home', marks: [['warn', 'Late 27 min'], ['neutral', 'Synced just now']] } }, fx: 'back' }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'asks', title: 'Advance and expense', caption: 'Money the driver asks for', dur: 16, quiet: [13, 16],
      note: 'Both are requests with an owner decision. An advance only exists if the owner’s advance policy is on, and it comes out of the next pay. An expense carries its receipt photo and is paid back in the next run.',
      cues: [
        { at: 0, clock: ['Day 18 · Wed', '12:00'] },
        { at: 0, p: 'o', show: 'o-home', props: DAY_ON },
        { at: 0, p: 'd', show: 'd-ask', props: { stage: 'form' } },
        { at: 1.0, p: 'd', tap: 'am2' }, { at: 1.3, p: 'd', add: { am2: 'on' } },
        { at: 2.0, p: 'd', tap: 'send' }, { at: 2.3, p: 'd', show: 'd-ask', props: { stage: 'sent' } },
        { at: 2.6, beam: 'd>o' },
        { at: 3.2, p: 'o', push: { tone: 'info', title: 'Advance to decide', text: 'Imran · Rs 15,000' } },
        { at: 3.4, p: 'o', show: 'o-dec', props: { title: 'Advance request', sub: 'Asks for an advance', label: 'Request', rows: [['Asked', 'Rs 15,000'], ['Available', 'Rs 22,000'], ['Taken from', 'December pay']], marks: [['ok', 'Within your policy']], ok: 'Approve', no: 'Decline' } },
        { at: 4.9, p: 'o', tap: 'ok' },
        { at: 5.2, beam: 'o>d' },
        { at: 5.8, p: 'd', show: 'd-ask', props: { stage: 'ok' } },
        { at: 7.2, p: 'd', show: 'd-expense', props: { stage: 'form' } },
        { at: 8.2, p: 'd', tap: 'send2' }, { at: 8.5, p: 'd', show: 'd-expense', props: { stage: 'sent' } },
        { at: 8.8, beam: 'd>o' },
        { at: 9.4, p: 'o', push: { tone: 'info', title: 'Expense to approve', text: 'Imran · Parking · Rs 1,200' } },
        { at: 9.6, p: 'o', show: 'o-dec', props: { title: 'Expense', sub: 'Parking', label: 'Expense', rows: [['Parking', 'Rs 1,200'], ['Evidence', 'Receipt photo'], ['Paid by', 'Imran']], marks: [['ok', 'Receipt attached']], ok: 'Approve', no: 'Decline' } },
        { at: 11.2, p: 'o', tap: 'ok' },
        { at: 11.5, beam: 'o>d' },
        { at: 12.1, p: 'd', show: 'd-expense', props: { stage: 'ok' } },
        { at: 12.1, p: 'o', show: 'o-home', props: DAY_ON, fx: 'back' }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'face', title: 'Face check and driving', caption: 'A face check, and the week’s driving', dur: 16, quiet: [12, 16],
      note: 'A face check asks for two or three random actions on the phone; the owner sees one line and the saved selfie. Separately, the owner’s Driving page shows the weekly score beside the last four weeks and the one metric that moved most; the driver sees the same figures without the score.',
      cues: [
        { at: 0, clock: ['Day 26 · Thu', '08:00'] },
        { at: 0, p: 'o', show: 'o-home', props: DAY_NOT_STARTED },
        { at: 0, p: 'd', show: 'd-face', props: { stage: 'ready' } },
        { at: 1.0, p: 'd', show: 'd-face', props: { stage: 'turn' } },
        { at: 2.4, p: 'd', show: 'd-face', props: { stage: 'smile' } },
        { at: 3.8, p: 'd', show: 'd-face', props: { stage: 'pass' } },
        { at: 4.2, beam: 'd>o' },
        { at: 4.8, p: 'o', show: 'o-day', props: { status: 'On duty', events: [EV_DUTY, { t: '08:01', title: 'Face check passed', sub: 'Selfie saved · verified', tone: 'ok', isNew: true }] } },
        { at: 6.0, clock: ['Day 26 · Thu', '18:00'] },
        { at: 6.4, p: 'o', show: 'o-driving', props: { num: 0, arc: 339.3 } },
        { at: 6.9, p: 'o', count: { key: 'score', from: 0, to: 82, dur: 1.4 } },
        { at: 6.9, p: 'o', style: { arc: 'stroke-dashoffset:61' } },
        { at: 8.4, p: 'd', show: 'd-driving', props: {} }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'payday', title: 'Payday', caption: 'Payday, step by step', dur: 30, pace: 0.882, quiet: [30, 34],
      note: 'The owner’s home turns into a stepper: approve hours, run pay, release, record, then wait for the driver’s answer. The driver only ever answers Received or Not received, then confirms the statement.',
      cues: [
        { at: 0, clock: ['Day 30', '18:00'] },
        { at: 0, p: 'o', show: 'o-home', props: { mode: 'payday', driverLine: 'Off duty', today: { tone: 'neutral', text: 'Off duty · day closed', marks: [['ok', 'Present']] }, needs: { urgent: 0, daily: 0, record: 0 }, money: { step: 0 } } },
        { at: 0, p: 'd', show: 'd-pay', props: { stage: 'sofar' } },
        { at: 1.8, p: 'o', tap: 'money-next' },
        { at: 2.2, p: 'o', show: 'o-payrun', props: { step: 0 } },
        { at: 4.4, p: 'o', tap: 'approve' }, { at: 4.8, p: 'o', show: 'o-payrun', props: { step: 1 } },
        { at: 7.2, p: 'o', tap: 'run' }, { at: 7.6, p: 'o', show: 'o-payrun', props: { step: 2 } },
        { at: 9.6, p: 'o', tap: 'release' }, { at: 10.0, p: 'o', show: 'o-payrun', props: { step: 3 } },
        { at: 11.6, p: 'o', tap: 'record' }, { at: 12.0, p: 'o', show: 'o-record', props: {} },
        { at: 13.6, p: 'o', tap: 'rec' }, { at: 14.0, p: 'o', show: 'o-record', props: { sheet: 'auth' } },
        { at: 16.0, p: 'o', show: 'o-payment', props: { answer: 'pending' } },
        { at: 16.4, beam: 'o>d' },
        { at: 17.0, p: 'd', push: { tone: 'info', title: 'Payment from your owner', text: 'Rs 54,200 · Bank' } },
        { at: 17.0, p: 'd', show: 'd-pay', props: { stage: 'notice' } },
        { at: 20.4, p: 'd', tap: 'received' }, { at: 20.8, p: 'd', show: 'd-pay', props: { stage: 'received' } },
        { at: 21.1, beam: 'd>o' },
        { at: 21.7, p: 'o', show: 'o-payment', props: { answer: 'received' } },
        { at: 23.6, p: 'o', show: 'o-home', props: { mode: 'payday', hlMoney: true, driverLine: 'Off duty', today: { tone: 'neutral', text: 'Off duty · day closed', marks: [['ok', 'Present']] }, needs: { urgent: 0, daily: 0, record: 0 }, money: { step: 5 } } , fx: 'back' },
        { at: 25.0, p: 'o', tap: 'money-next' },
        { at: 25.4, p: 'o', show: 'o-home', props: { mode: 'payday', driverLine: 'Off duty', today: { tone: 'neutral', text: 'Off duty · day closed', marks: [['ok', 'Present']] }, needs: { urgent: 0, daily: 0, record: 0 }, money: { step: 5, line: 'Statement sent', btn: false } } },
        { at: 25.7, beam: 'o>d' },
        { at: 26.3, p: 'd', show: 'd-pay', props: { stage: 'statement' } },
        { at: 28.2, p: 'd', tap: 'confirmed' }, { at: 28.6, p: 'd', show: 'd-pay', props: { stage: 'confirmed' } },
        { at: 28.9, beam: 'd>o' },
        { at: 29.5, p: 'o', show: 'o-home', props: { mode: 'payday', hlMoney: true, driverLine: 'Off duty', today: { tone: 'neutral', text: 'Off duty · day closed', marks: [['ok', 'Present']] }, needs: { urgent: 0, daily: 0, record: 0 }, money: { step: 6, line: 'Statement confirmed', btn: false, tone: 'ok' } } }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'goal', title: 'A goal and my progress', caption: 'Incentives: a goal the driver accepts', dur: 18, quiet: [14.5, 18],
      note: 'The owner sets the budget and rules before the period and proposes one goal with a number; it exists only when the driver accepts it. The driver then sees this week’s score against their own baseline, progress to the goal and the streak (counted on scheduled work days only). The owner sees the same progress.',
      cues: [
        { at: 0, clock: ['Day 31 · Tue', '09:00'] },
        { at: 0, p: 'o', show: 'o-rewards', props: { goal: 'none' } },
        { at: 0, p: 'd', show: 'd-duty', props: { on: false } },
        { at: 1.0, p: 'o', tap: 'propose' },
        { at: 1.4, p: 'o', show: 'o-rewards', props: { goal: 'proposed', hlGoal: true } },
        { at: 1.8, beam: 'o>d' },
        { at: 2.4, p: 'd', push: { tone: 'info', title: 'A goal from your owner', text: 'Clean on-time days · Rs 3,000' } },
        { at: 2.4, p: 'd', show: 'd-goal', props: { stage: 'offer' } },
        { at: 4.0, p: 'd', tap: 'accept' }, { at: 4.4, p: 'd', show: 'd-goal', props: { stage: 'accepted' } },
        { at: 4.7, beam: 'd>o' },
        { at: 5.3, p: 'o', show: 'o-rewards', props: { goal: 'accepted', progress: 0, hlGoal: true } },
        { at: 6.8, p: 'd', show: 'd-progress', props: { num: 0, arc: 339.3, days: 0, gbar: 0, streak: 12 } },
        { at: 7.2, p: 'd', count: { key: 'score', from: 0, to: 78, dur: 1.4 } },
        { at: 7.2, p: 'd', style: { arc: 'stroke-dashoffset:75' } },
        { at: 8.6, p: 'd', style: { gbar: 'width:75%' } }, { at: 8.6, p: 'd', set: { days: '18 / 24' } },
        { at: 10.6, p: 'd', set: { streak: '13' }, add: { streak: 'sc-bump' } },
        { at: 12.0, p: 'o', show: 'o-rewards', props: { goal: 'accepted', progress: 75, hlGoal: true } }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'reward', title: 'A reward is earned', caption: 'Incentives: the reward, then a thank-you', dur: 20, quiet: [16.5, 20],
      note: 'Goal reached: the reward is pending until the week closes and the flag-review window passes (a confirmed flag in that window cancels that reward only). Then the owner approves it and it is paid in the pay run or at once, always from the owner’s own reward budget. A recognition reward is sent at will with a reason, and is never a surprise deduction.',
      cues: [
        { at: 0, clock: ['Day 37 · Mon', '18:00'] },
        { at: 0, p: 'o', show: 'o-home', props: DAY_CLOSED },
        { at: 0, p: 'd', show: 'd-rewards', props: { rows: [] } },
        { at: 1.0, p: 'd', push: { tone: 'ok', title: 'Goal reached', text: 'Clean on-time days: 24 of 26' } },
        { at: 1.6, p: 'd', show: 'd-rewards', props: { rows: [{ title: 'Goal: clean on-time days', sub: 'Waiting for the review window', amt: 'Rs 3,000', tone: 'info', label: 'Pending', isNew: true }] } },
        { at: 4.0, clock: ['Day 40 · Thu', '09:00'] },
        { at: 4.2, p: 'd', show: 'd-rewards', props: { rows: [{ title: 'Goal: clean on-time days', sub: 'Review window closed', amt: 'Rs 3,000', tone: 'info', label: 'Payable', isNew: true }] } },
        { at: 4.6, p: 'o', push: { tone: 'info', title: 'Reward due for approval', text: 'Imran · Rs 3,000' } },
        { at: 4.8, p: 'o', show: 'o-dec', props: { title: 'Reward', sub: 'Goal reached', label: 'Clean on-time days', rows: [['Goal', '24 of 26 days'], ['Reached', '24 of 26 days'], ['Reward', 'Rs 3,000'], ['Paid from', 'Reward budget']], marks: [['ok', 'No flag in the review window']], ok: 'Approve', no: 'Not now' } },
        { at: 6.8, p: 'o', tap: 'ok' },
        { at: 7.2, beam: 'o>d' },
        { at: 7.8, p: 'd', push: { tone: 'ok', title: 'Reward approved', text: 'It comes with your next pay' } },
        { at: 7.8, p: 'd', show: 'd-rewards', props: { rows: [{ title: 'Goal: clean on-time days', sub: 'Paid in the pay run', amt: 'Rs 3,000', tone: 'ok', label: 'Approved', isNew: true }] } },
        { at: 9.0, p: 'o', show: 'o-recog', props: {} },
        { at: 10.4, p: 'o', tap: 'r1000' }, { at: 10.6, p: 'o', add: { r1000: 'on' } },
        { at: 11.1, p: 'o', tap: 'rs' }, { at: 11.3, p: 'o', add: { rs: 'on' } },
        { at: 12.0, p: 'o', tap: 'sendr' },
        { at: 12.4, beam: 'o>d' },
        { at: 13.0, p: 'd', push: { tone: 'ok', title: 'A thank-you from your owner', text: 'Rs 1,000 · Careful in the rain' } },
        { at: 13.0, p: 'd', show: 'd-rewards', props: { rows: [{ title: 'Goal: clean on-time days', sub: 'Paid in the pay run', amt: 'Rs 3,000', tone: 'ok', label: 'Approved' }, { title: 'Thank-you', sub: 'Careful in the rain', amt: 'Rs 1,000', tone: 'ok', label: 'Paid', isNew: true }] } },
        { at: 13.4, p: 'o', show: 'o-home', props: DAY_CLOSED, fx: 'back' }
      ] },

    /* ---------------------------------------------------------------------------------------- */
    { id: 'league', title: 'The weekly league', caption: 'Incentives: the league (next release)', dur: 16, quiet: [12.5, 16],
      note: 'ILLUSTRATIVE and not in the first release: drawn from docs\\product\\design\\REWARDS.md. Opt-in, anonymous handles, weekly groups of about 20-30, nobody sees another driver’s score, only positions and the gap to the next place. The owner sees the driver’s tier only if the driver chooses to share it.',
      cues: [
        { at: 0, clock: ['Day 44 · Mon', '09:00'] },
        { at: 0, p: 'o', show: 'o-rewards', props: { goal: 'accepted', progress: 100, league: 'Not shared' } },
        { at: 0, p: 'd', show: 'd-league', props: { stage: 'optin' } },
        { at: 1.6, p: 'd', tap: 'opt' }, { at: 1.9, p: 'd', add: { opt: 'on' } },
        { at: 3.0, p: 'd', tap: 'join' },
        { at: 3.4, p: 'd', show: 'd-league', props: { pos: 9 } },
        { at: 5.4, clock: ['Day 51 · Mon', '20:00'] },
        { at: 5.8, p: 'd', show: 'd-league', props: { pos: 8 } },
        { at: 8.0, p: 'd', tap: 'share' }, { at: 8.3, p: 'd', add: { share: 'on' } },
        { at: 8.6, beam: 'd>o' },
        { at: 9.2, p: 'o', show: 'o-rewards', props: { goal: 'accepted', progress: 100, league: 'Silver · shared', hlLeague: true } }
      ] }
  ];
})();
