# P42b design system: generic UI/UX decisions and one token set (owner app)

Kind read, Sonnet, helper of session P42b. Written 2026-12-08. Light theme only (see section 2). Status: decisions drawn from WRITTEN skill guidance; no skill script run; the skills' "interview the user" steps were not done, each decision is recorded instead.

Source tags (all under `C:\Users\User\.claude\skills\`):
- IMP = `impeccable\` (SKILL.md; `reference\` clarify, delight, android, harden)
- UXD = `ux-designer\` (SKILL.md; `references\` 08, 12b, 16, 17, 20, 23)
- WDG = `web-design-guidelines\references\command.md`
- PRO = `ui-ux-pro-max\` (look-up only: SKILL.md, `references\quick-reference.md`)

Marking: "quote" = text of the skill; "decision" = my choice from the settled facts; "inferred" = my reasoning, not stated by a skill.

---

## 1. Decisions Q1 to Q7

### Q1. Where finished setup steps go

**Decision.** Home shows only the next 1 (at most 2) available setup steps as chain-step cards. A finished step leaves home and is kept on a "Setup" page under the last tab ("More"), as a short ticked list; each ticked row opens that step to review or change it. When every step is done, the chain card leaves home for good, one calm completion line shows once, and the Setup page stays as the record. Never re-shown on home. The list is never a progress-bar-for-motivation on home (home carries "next", not "done").

**Why.** Completed items are pre-checked, kept recoverable, and not re-shown; the user's method already says show only the next steps.

Sources:
- `UXD references\16-onboarding.md:92` — "Pre-check completed items (account creation counts!)"
- `UXD references\16-onboarding.md:95` — "Dismissible but recoverable from settings"
- `UXD references\16-onboarding.md:370` — "Don't re-show completed onboarding steps"
- `UXD references\16-onboarding.md:94` — "Link each item directly to the relevant action"
- `UXD SKILL.md:69` — "Guide the user to the first real value, not a tour. Make it skippable and never show it again once finished."
- Deviation (decision): 16-onboarding:91 says "4-6 items" visible and :93 a progress bar; the user's method (3-4 things per page, only next steps) wins, so home shows 1-2 and no progress bar.

### Q2. Navigation

**Decision.**
- Bottom tab bar, 5 tabs at most, labels always visible next to icons, Home first. Home plus 3 areas plus "More" is the default shape; if the product has 5 areas besides home, the least-used 2 fold under "More" (settings, setup list, language, help live there). The prototype fixes the exact tab list in the navigation tree, not here.
- Back: the top bar shows a back arrow on every screen below a tab root; it goes up one level in the tree, the same as the system Back button/gesture. Each tab keeps its own place. Back on a tab root (other than Home) goes to Home; Back on Home leaves the app. Back never traps and never skips a level. Arrow mirrors in RTL.
- Alert deep link: a push or digest item opens the exact detail screen (one tap, no home stop). Back from that detail goes to its parent list in its area, then Home; the tab bar stays visible so the owner can leave. Each key screen has a stable route (hash route in the prototype) so it can be linked.
- Tab badge: count badge only for items that need the owner (urgent), clears on visit; 99+ cap. Daily and record items show no tab badge.
- One tab bar only; no drawer, no hamburger for primary areas.

**Why.** Bottom navigation is faster and in the thumb zone; 3-5 tabs; Material demands working system Back; notifications must reach their screen.

Sources:
- `UXD SKILL.md:59` — "Keep the top level scannable: about 5–7 items on desktop and 3–5 in a mobile bottom bar."
- `IMP reference\android.md:13` — "Navigation bar (bottom, 3–5 destinations) on compact width"
- `IMP reference\android.md:14` — "System Back always works. Honor the predictive Back gesture and Back button; never trap the user or hijack the gesture."
- `PRO SKILL.md:30` — "Predictable back, Bottom nav ≤5, Deep linking"
- `PRO references\quick-reference.md:211` — "`deep-linking` - All key screens must be reachable via deep link / URL for sharing and notifications"
- `PRO references\quick-reference.md:210` — "`back-behavior` - Back navigation must be predictable and consistent; preserve scroll/state"
- `PRO references\quick-reference.md:228` — "`avoid-mixed-patterns` - Don't mix Tab + Sidebar + Bottom Nav at the same hierarchy level"
- `PRO references\quick-reference.md:222` — "`tab-badge` - Use badges on nav items sparingly to indicate unread/pending; clear after user visits"
- `UXD SKILL.md:97` — "Background event, elsewhere → Nav badge (+ optional push)"
- `UXD references\17-notifications.md:173` — "Numeric badge: 1-99, then \"99+\" for overflow"
- `UXD references\23-internationalization.md:76` — "Directional icons: back/forward arrows, chevrons, breadcrumb separators" (mirror)
- `WDG command.md:97-99` — "URL reflects state—filters, tabs, pagination, expanded panels in query params" / "Deep-link all stateful UI"
- `UXD references\08-mobile-ux.md:238` (Edge swipe → Back navigation, found by search).

### Q3. Empty, error, offline/stale, loading, sync-pending

**Decision.** One rule above all: **unknown is never shown as a guess or as zero.** If the data is not yet known (first load, offline with nothing cached, stale beyond its meaning), the place shows the neutral state: `--c-neutral` mark, a dash "–" where a number would be, and words "Not known yet". Known zero is a different, positive state ("Nothing to check", with when it was last updated). Counts are never drawn as 0 unless they are known 0.

- **Offline is normal, not an error.** No red, no alarm, no blocking. A quiet line under the top bar: "Saved on this phone. Last updated 9:05 am." (neutral colour). The full offline banner (component list) appears only when what the owner is looking at depends on fresh data and the data is older than its limit, or when an action needs the network. Wording avoids jargon: "offline", never "no network connection".
- **Stale data:** the screen shows the data with "Last updated 2 days ago" in `--c-text-muted`; anything derived from it that could mislead (a "worst state" aggregate) falls back to neutral instead of the last computed colour.
- **Loading:** show nothing for the first 300 ms (no flash); then a static placeholder block (no shimmer animation, for low-cost phones) with words naming the operation: "Loading trips…". Never fake progress. Cached content shows first, if any, marked "Last updated …".
- **Error:** three parts: what failed, why if known, what to do; plus reassurance that records are safe when true. "Couldn't open this trip. Your records on this phone are safe. [Try again]". No codes as the main message. Errors stay until dismissed or fixed; no joke, no blame.
- **Empty:** distinguish four cases: first use (say what the area is for, one next action), nothing to report (calm, positive, last-updated time), no results for a filter ("No trips this week", with "Show all"), and failure (an error state, not an empty one).
- **Sync-pending mark:** a change made on this phone and not yet sent shows a small clock mark and the words "Waiting to sync" in the row's secondary line (never colour alone). It clears silently when synced; no toast per item. Many pending: one line in the top-bar status "3 changes waiting to sync". A change that cannot sync after retry shows "Not synced yet. [Try again]" in `--c-warn` with the record kept. Dismissing pending marks is not possible; the mark is the truth.
- Announce async changes with `aria-live="polite"`.

Sources:
- `IMP reference\harden.md:164` — "Offer offline mode (if applicable)"; `:160-163` — "Show clear error messages / Provide retry button / Explain what happened"
- `IMP reference\harden.md:201-206` — "Empty states: No items in list … Provide clear next action"
- `IMP reference\harden.md:212` — "Show what's loading (\"Loading your projects...\")"
- `IMP reference\clarify.md:47-51` — "An actionable error answers: 1. what failed; 2. why, when known and useful; 3. how to recover or what alternative remains."
- `IMP reference\clarify.md:52` — "Do not promise a cause or resolution the system cannot know."
- `IMP reference\clarify.md:57-59` — "Show determinate progress when available; never invent progress." / "An empty state distinguishes first use, no results, filters, permissions, and failure."
- `UXD references\12b-conflict-resolution-sync.md:345-348` — "Avoid technical jargon (\"no network connection\" vs \"offline\")" / "Show last sync time" / "Indicate that work is safe"
- `UXD references\12b-conflict-resolution-sync.md:406-407` — "Silent failures - Sync errors without user notification" / "No offline indication - Users think they're connected"
- `UXD SKILL.md:35` — "Design every state, not only the happy path: empty, loading, partial, error, offline, permission-denied, and overflow"
- `UXD SKILL.md:63` — "make sync and offline state visible"
- `UXD SKILL.md:99` — "System status (maintenance, connectivity) → Persistent banner" (here softened to a quiet line by decision, because offline is normal; banner only when it matters)
- `UXD references\22-performance-ux.md` loading delay value in `UXD SKILL.md:151` — "Loading indicator delay | ~300ms before showing, to avoid flashes"
- `PRO references\quick-reference.md:74` — "`offline-support` - Provide offline state messaging and basic fallback"
- `PRO references\quick-reference.md:169` — "`empty-states` - Helpful message and action when no content"
- `PRO references\quick-reference.md:203` — "`persistent-errors` - Errors stay until fixed or dismissed"
- `WDG command.md:22` — "Async updates (toasts, validation) need `aria-live=\"polite\"`"
- `WDG command.md:75` — "Handle empty states—don't render broken UI for empty strings/arrays"
- Decision (the record rule, user's facts): neutral never guessed. Static placeholder instead of shimmer is inferred (PRO :70 recommends skeleton/shimmer; I drop the shimmer animation for 1-2 GB phones).

### Q4. Wording, language, numbers, money, dates

**Tone (English).** Plain, short, calm, second person, active voice, numerals for counts. One fact first, then the one next action. Same noun for the same thing everywhere (driver, trip, payment, deduction, flag). Warm but never jokey near money, flags, or errors. Sentence case for buttons and headings (decision; WDG :145 says Title Case, the plain-reading Pakistani household audience and Urdu parity favour sentence case; recorded deviation).

**Buttons.** Verb + object, never Yes / No / OK / Submit / Continue: "Mark as paid", "Pay Rs 25,000", "Save note", "Go back", "Not now", "Show details", "Try again". The label says what happens, not the gesture. Cancel-side button is always "Go back" or "Not now", equal in size to the other option on confirm sheets (no confirmshaming).

**Evidence and flags (never accusatory).** A flag is a difference the app noticed, shown as facts with the owner in charge.
- Pattern: what was seen, what was expected, the source, then "You decide": "Trip ended 38 min later than usual. Usual: about 40 min. This trip: 78 min. [Add a note] [Looks fine]".
- Use: "worth a look", "differs from", "doesn't match", "not recorded", "to check". Avoid: suspicious, fraud, cheat, caught, violation, failed, wrong, lied, "driver did", "warning!", exclamation marks, red skull-type icons, the driver's name in a verdict.
- The app never says a deduction or conclusion; it says "Evidence for you to review". Owner actions are "Looks fine", "Add a note", "Record a deduction".
- Subject of a flag sentence is the record, not the person: "The trip log shows…", "No fuel receipt recorded".
- Urgent push text states the fact plainly and the action: "Trip started outside the usual hours. Open to review."

**Urdu.** Language switch lives in More > Language and on first launch; endonyms ("English" and "اردو"), no flags. Setting `lang="ur" dir="rtl"` on `<html>`; layout built with logical CSS properties only (`margin-inline-start`, `text-align: start`, `inset-inline-start`), no `left`/`right`. Mirror: tab order, list rows, back and forward chevrons, progress. Do not mirror: digits, Rs amounts, clocks, logos, checkmarks. Messages are whole translatable strings, with numbers as variables (no concatenated fragments), 30-40% text expansion allowed (no fixed-width labels), Nastaliq needs taller lines (token override below). Numbers and amounts inside Urdu text sit in `<bdi>` / `unicode-bidi: isolate` so they do not scramble. Nastaliq may be missing on Android Go: the stack falls back to Naskh then system-ui, accepted (inferred). Do not strip ZWNJ (U+200C) from Urdu strings.

**Numbers and money.** "Rs 25,000": prefix "Rs", a non-breaking space, 3-digit grouping, no decimals unless paise exist, tabular figures, large figures use `--fs-num`. Negative amounts: "−Rs 1,500" with the words "deduction" nearby, not red alone. Use `Intl.NumberFormat` with explicit latin digits (`ur-PK-u-nu-latn` / `en-PK-u-nu-latn`): decision, Western digits 0-9 in both languages because bank and wallet figures the owner compares are in Western digits; one switch to Arabic-Indic digits if the owner wants. (Grouping style, 3-digit vs lakh 1,25,000, is a product choice I record as 3-digit; the builder keeps it behind one formatter function.) Never abbreviate to "25k".

**Dates and time.** Gregorian only (decision). "Today", "Yesterday", then "8 Dec 2026" (day, short month, year; year omitted within the current year); 12-hour time "9:05 am" in English; weekday short "Tue 8 Dec" in lists. Use `Intl.DateTimeFormat` (en-GB / ur-PK), never hard-coded formats. Durations: "38 min", "1 h 20 min".

Sources:
- `IMP reference\clarify.md:35` — "Use a specific verb and object when the outcome is not already obvious. Labels should describe what will happen, not the gesture used to trigger it. Keep the same noun and verb for the same concept throughout the product."
- `IMP reference\clarify.md:37` — "name the action on both the message and button instead of using `Yes`, `No`, `OK`, or `Submit`."
- `IMP reference\clarify.md:29` — "Say each idea once."
- `IMP reference\clarify.md:71-72` — "Write complete translatable messages rather than concatenated fragments. / Keep variables and numbers structured so translators can reorder them."
- `IMP reference\clarify.md:75-76` — "Do not rely on punctuation, color, or iconography to carry the message alone."
- `UXD references\20-emotional-design.md:248` — "Never blame the user (\"you failed\", \"invalid\", \"wrong\")"
- `UXD references\20-emotional-design.md:249-251` — "Explain what happened in plain language / Suggest a clear next step"
- `UXD SKILL.md:73` — "Accept and reject get equal prominence … No confirmshaming."
- `UXD SKILL.md:75` — "Use logical CSS properties and verify the layout in `dir=\"rtl\"`. Allow 30–40% text expansion and no fixed-width labels. … Format dates, numbers, and currency with `Intl` … Language switchers use endonyms, not flags."
- `UXD references\23-internationalization.md:64` — `<html lang="ar" dir="rtl">`; `:76` mirror list; `:83` — "Numbers themselves (digits are written left-to-right even within RTL text)"; `:69-70` — "isolate embedded runs with `<bdi>` or CSS `unicode-bidi: isolate`"
- `IMP reference\harden.md:101-110` — "Use logical properties … Or use dir attribute"; `:113` — "Preserve Zero-Width Non-Joiner (U+200C)"; `:115` — "Support locale-aware digits … Use `Intl.NumberFormat` with the correct locale rather than hardcoding Western digits." (decision: I follow the mechanism but fix latin digits with `-u-nu-latn`; recorded deviation)
- `WDG command.md:126-127` — "Dates/times: use `Intl.DateTimeFormat` not hardcoded formats / Numbers/currency: use `Intl.NumberFormat`"
- `WDG command.md:68` — "`font-variant-numeric: tabular-nums` for number columns/comparisons"
- `WDG command.md:66` — "Non-breaking spaces: `10&nbsp;MB`"
- `WDG command.md:144-148` — "Active voice … Numerals for counts … Specific button labels: \"Save API Key\" not \"Continue\" / Error messages include fix/next step"
- `PRO references\quick-reference.md:129` — "`number-tabular` - Use tabular/monospaced figures for data columns, prices, and timers to prevent layout shift"

### Q5. Confirmations: money, deductions, destructive actions

**Decision.**
- **Money and deductions.** Every operation goes through its own confirm sheet (a bottom sheet over a scrim), never a quick tap: (1) the sheet restates amount in `--fs-num`, who it is for, what for, the date it applies to, and for a deduction the evidence it rests on and the new total; the amount cannot be edited on the sheet; (2) the primary button carries the action and amount ("Pay Rs 25,000", "Record deduction of Rs 1,500"), the other button is "Go back"; (3) after the owner taps, a separate per-operation authentication step runs (device PIN or biometric in the real app; a simulated PIN step in the prototype), every time, never remembered across operations; (4) the button disables with a spinner and the words "Saving…" so a second tap cannot double-submit; (5) result: a quiet success line "Saved. Rs 25,000 paid to ... on 8 Dec." with the entry now visible in the record. No undo toast on money; a correction is a new, visible entry (inferred; the record is append-only by the product's record rule).
- The sheet cannot be dismissed by tapping the scrim or by accident once authentication has started; before that, scrim tap and Back both mean "Go back" and lose nothing.
- **Deductions** use the same sheet and add: the sentence "This is your decision. The app has not decided anything." and a note field (optional).
- **Destructive, non-money** (remove a driver, delete a note, clear data): where safe, do it at once and show "Removed. [Undo]" for 8 s, manual dismiss; where it cannot be undone, a confirm sheet that names the object and consequence on message and button ("Remove Ali from your drivers. Trip history stays in the record. [Remove Ali] [Go back]"), the destructive button in `--c-urgent`, spatially apart from the safe button.
- Disabled buttons always say why in a line beneath.

Sources:
- `IMP reference\clarify.md:37` — "For destructive actions, name the object and consequence. Prefer undo over confirmation when recovery is safe. When confirmation is necessary, name the action on both the message and button"
- `IMP reference\harden.md:222` — "Prevent double-submission (disable button while loading)"
- `WDG command.md:100` — "Destructive actions need confirmation modal or undo window—never immediate"
- `UXD SKILL.md:55` — "Never disable a button without saying why."
- `UXD SKILL.md:73` — "Accept and reject get equal prominence."
- `UXD SKILL.md:88` (decision tree) — "Quick confirmation or 1-3 fields? → Modal" (here a bottom sheet, same role; Material's bottom sheet, `IMP reference\android.md:39`: "dialogs only for decisions that must interrupt")
- `PRO references\quick-reference.md:171,179,191` — "`confirmation-dialogs` - Confirm before destructive actions" / "`undo-support` - Allow undo for destructive or bulk actions" / "`destructive-emphasis` - Destructive actions use semantic danger color (red) and are visually separated from primary actions"
- `PRO references\quick-reference.md:184` — "`sheet-dismiss-confirm` - Confirm before dismissing a sheet/modal with unsaved changes"
- `UXD references\20-emotional-design.md:184` — "In critical workflows (checkout, payment)" (no fun there)
- `UXD references\17-notifications.md:137-138` — "Error messages: 8-10 seconds or until dismissed / Never auto-dismiss critical errors"
- Per-operation authentication and "a correction is a new entry" come from the user's record rules in the brief, not from a skill.

### Q6. Touch, text, contrast, motion for low-cost phones

**Decision.**
- Touch target: 48 x 48 CSS px minimum for every tappable thing (`--tap-min: 48px`), at least 8 px between neighbours (`--sp-2`); small icons get an invisible expanded hit area. Primary actions sit in the lower half of the screen (thumb zone). `touch-action: manipulation` on controls.
- Text: body 16 px (1 rem) minimum; nothing below 14 px (0.875 rem), and 14 px only for secondary text (timestamps, tab labels, hints). Sizes in rem so the system font size applies; layout survives 130% font scale and 200% zoom; zoom is never disabled (no `user-scalable=no`). Line length 50-75 characters (naturally met at 360 px).
- Contrast: text 4.5:1 minimum (all tokens in section 2 are 5.1:1 or better against surface), non-text (icons, control outlines, focus ring) 3:1. Colour never the only signal: every state has a shape/icon and a word. Control outlines use `--c-text-muted`, not `--c-border` (border is decorative, 1.4-1.7:1).
- Focus: `:focus-visible` ring of `--c-focus`, 3 px, 2 px offset; never `outline: none` without a replacement; sticky bars must not cover the focused control.
- Motion: durations 100/200/300 ms; animate only `transform` and `opacity`; never `transition: all`; interruptible; no looping or autoplay animation, no parallax. `@media (prefers-reduced-motion: reduce)` sets all durations to ~0 and removes the check-pop. Exits are shorter than entries (about 65%).
- Low-cost-phone budget (inferred, 1-2 GB Android Go): no `backdrop-filter`, no blur, shadows only the two tokens, no web fonts, no images beyond inline SVG, no animated shimmer, lists above 50 rows use `content-visibility: auto`.
- Safe areas: `env(safe-area-inset-*)` padding on the top bar and tab bar; keyboard must not hide the focused input.

Sources:
- `IMP reference\android.md:20` — "48×48 dp minimum for every touch target, with at least 8 dp between them."
- `UXD SKILL.md:61` — "Targets are at least 24×24 CSS px (WCAG 2.5.8 AA), with 44pt (iOS) or 48dp (Android) recommended on touch."
- `UXD references\08-mobile-ux.md:68-70` — "Material Design | 48×48dp | 48dp"
- `PRO SKILL.md:23` — "Min size 44×44px, 8px+ spacing, Loading feedback"
- `UXD SKILL.md:53` — "Body text is 16px or larger, with 1.4–1.6 line height and 50–75 characters per line. Text contrast is at least 4.5:1, or 3:1 for large text and UI component boundaries."
- `IMP reference\harden.md:81` — "Set minimum readable sizes (16px body on mobile, the same floor the typography guidance sets; 14px only for genuinely secondary text …)"; `:82` — "Test text scaling (zoom to 200%)"
- `IMP reference\android.md:27` — "sp units, never fixed px, so type follows the system font-size setting."; `:45` font scale 1.3 test.
- `WDG command.md:154` — "`user-scalable=no` or `maximum-scale=1` disabling zoom" (anti-pattern)
- `WDG command.md:31-35` — "Interactive elements need visible focus … Never `outline-none` … Use `:focus-visible` … Sticky headers/footers/overlays must not cover the focused element"
- `UXD SKILL.md:55` — "Show visible feedback within 100ms. Most UI transitions run 150–300ms, and only large or spatial motion goes up to 500ms. Honor `prefers-reduced-motion`."
- `WDG command.md:53-58` — "Honor `prefers-reduced-motion` … Animate `transform`/`opacity` only … Never `transition: all` … Animations interruptible"
- `PRO references\quick-reference.md:20,146` — "`reduced-motion` - Respect prefers-reduced-motion" / "`exit-faster-than-enter` - Exit animations shorter than enter (~60–70% of enter duration)"
- `IMP reference\android.md:40` — "honor the system Remove animations setting with a crossfade or instant cut."
- `PRO references\quick-reference.md:126` — "`color-not-decorative-only` - Functional color (error red, success green) must include icon/text; avoid color-only meaning"
- `UXD SKILL.md:61` — "Color is never the only signal."
- `WDG command.md:86` — "Large lists (>50 items): virtualize (`virtua`, `content-visibility: auto`)"; `:114` — "Full-bleed layouts need `env(safe-area-inset-*)` for notches"

### Q7. Fun and nice without noise

**Delight allowed (one thesis).** "The owner feels looked after: the app speaks little, is always ready, and says 'all clear' warmly." Fun here comes from ease: instant response, few things per page, a human voice. Allowed:
1. Setup chain: when a step is done, its card gets a 200 ms check pop and a short warm line ("Done. Next: add the driver's phone number."); when the whole chain is done, one friendly line, once.
2. "All clear" moments: calm one-line, warm wording for nothing to report ("Nothing needs you today."), with a small static glyph.
3. First use and empty states: a plain static illustration-free glyph, orientation, and one clear next action.
4. Daily digest opening line with a human greeting by time of day, no emoji.
5. Recovery: after an error is fixed, a quiet "Back to normal."
6. Small press feedback on every control (a 100 ms scale to 0.98 and a colour change), plus an optional light haptic on confirm (off when the system is muted).

**Not allowed:** anything on or beside flags, evidence, deductions, payments, errors, or authentication; confetti; sound; jokes; emoji in place of icons; the same celebration on every save; mandatory or unskippable animation; looping animation; delay to stage a flourish; "streaks", scores, or badges about the owner or the driver (shaming risk).

Sources:
- `IMP SKILL.md:38` — "Operate: … Scanability, consistency, native expectations, and the real usage scene outrank expression."
- `IMP reference\delight.md:10` — "Operate + Read: concentrate delight at meaningful moments such as first use, completion, recovery, or mastery. Reliability carries everything else."
- `IMP reference\delight.md:23` — "Do not manufacture a celebration for an ordinary click."
- `IMP reference\delight.md:39` — "Success: match the response to the effort and consequence. Major milestones can expand; routine saves should simply feel certain."
- `IMP reference\delight.md:41` — "Empty and first use: make the next action clear before adding personality."
- `IMP reference\delight.md:42` — "Error and recovery: lead with the problem and recovery. Warmth may reduce stress; jokes must not trivialize loss, money, privacy, or blocked work."
- `IMP reference\delight.md:40` — "Never fake work or delay completion to stage a flourish."
- `IMP reference\delight.md:50-57` — "Delight must not: delay, block, or obscure the primary task; … play sound without consent …; become mandatory, unskippable, or exhausting on repeat"
- `IMP reference\clarify.md:53` — "Treat privacy, payment, deletion, access loss, and blocked work seriously; warmth is welcome, jokes are not."
- `UXD references\20-emotional-design.md:183-185` — "Bad moments for delight: During errors … In critical workflows (checkout, payment) … Repeated actions (animation fatigue)"
- `UXD references\20-emotional-design.md:207-209` — "Use sparingly … Always respect `prefers-reduced-motion` / Keep animations short (< 2 seconds)"
- `UXD SKILL.md:12` — "Calm over clever. Motion, color, and density have to help the user understand something. Decoration that only impresses is noise."
- `UXD SKILL.md:42` — "Emoji standing in for icons, and decorative icons on every heading or list item" (avoid)
- Daily digest and urgent split: `UXD references\17-notifications.md:236` — "Batch non-urgent notifications (daily/weekly digest)"; `:296` — "Critical alerts: No limit"; `UXD SKILL.md:71` — "Match visual severity to real severity."

---

## 2. Token set (light theme only)

Light theme only for the prototype (decision): one theme means one set of contrast numbers to prove; dark theme is a later addition through the same names (IMP android.md:32 "Dark theme is a first-class scheme" is deferred, not rejected). `color-scheme: light` is declared. All colours are hex; no `color-mix`, no `oklch`, for old Android WebViews.

```css
:root {
  color-scheme: light;

  /* colour */
  --c-bg:           #FAF8F5;
  --c-surface:      #FFFFFF;
  --c-surface-2:    #F1EEE8;
  --c-text:         #1D2327;
  --c-text-muted:   #4F585E;
  --c-border:       #CFC9BD;
  --c-primary:      #0F5C5A;
  --c-on-primary:   #FFFFFF;
  --c-urgent:       #B3261E;
  --c-on-urgent:    #FFFFFF;
  --c-warn:         #8A5A00;
  --c-ok:           #1B6B3A;
  --c-info:         #1F5F99;
  --c-neutral:      #5B646B;
  --c-focus:        #1457C8;

  /* type (system stacks only; no web fonts) */
  --font-ui:    system-ui, -apple-system, "Segoe UI", Roboto, "Noto Sans", "Helvetica Neue", Arial, sans-serif;
  --font-urdu:  "Noto Nastaliq Urdu", "Jameel Noori Nastaleeq", "Noto Naskh Arabic", "Geeza Pro", "Segoe UI", system-ui, sans-serif;
  --fs-xs:   0.875rem;  /* 14px secondary only */
  --fs-s:    1rem;      /* 16px body */
  --fs-m:    1.125rem;  /* 18px row titles, button labels */
  --fs-l:    1.375rem;  /* 22px section and page titles */
  --fs-xl:   1.75rem;   /* 28px screen headline */
  --fs-num:  2.5rem;    /* 40px big figures */
  --fw-regular: 400;
  --fw-strong:  650;
  --lh-tight: 1.25;
  --lh-body:  1.5;

  /* space and shape (4px scale) */
  --sp-1: 4px;
  --sp-2: 8px;
  --sp-3: 12px;
  --sp-4: 16px;
  --sp-5: 24px;
  --sp-6: 32px;
  --radius-s: 8px;
  --radius-m: 12px;
  --radius-l: 20px;
  --shadow-1: 0 1px 2px rgba(29, 35, 39, 0.10);
  --shadow-2: 0 4px 12px rgba(29, 35, 39, 0.16);
  --tap-min: 48px;

  /* motion */
  --dur-fast: 100ms;
  --dur-base: 200ms;
  --dur-slow: 300ms;
  --ease-out:    cubic-bezier(0.2, 0.8, 0.2, 1);
  --ease-in-out: cubic-bezier(0.4, 0, 0.2, 1);
}

/* Urdu: taller lines for Nastaliq; same token names, no new ones */
:root[lang="ur"] {
  --font-ui: var(--font-urdu);
  --lh-tight: 1.6;
  --lh-body: 1.9;
}

@media (prefers-reduced-motion: reduce) {
  :root { --dur-fast: 0.01ms; --dur-base: 0.01ms; --dur-slow: 0.01ms; }
}
```

Base rules the builders add (not tokens): `body { font-family: var(--font-ui); font-size: var(--fs-s); line-height: var(--lh-body); background: var(--c-bg); color: var(--c-text); }`, `font-variant-numeric: tabular-nums` on figures, `:focus-visible { outline: 3px solid var(--c-focus); outline-offset: 2px; }`, numbers and amounts isolated with `<bdi>` in RTL.

### 2.1 Reason per token (one line each)

| Token | Value | Reason |
|---|---|---|
| `--c-bg` | #FAF8F5 | Warm off-white: calmer than pure white on cheap LCDs, less glare indoors; text on it is 14.99:1. |
| `--c-surface` | #FFFFFF | Cards sit lighter than the page, so no border or shadow is needed to separate them. |
| `--c-surface-2` | #F1EEE8 | Second level (grouped blocks, pressed rows, neutral placeholder); text on it 13.72:1. |
| `--c-text` | #1D2327 | Near-black, not pure black: easy reading, 15.89:1 on surface. |
| `--c-text-muted` | #4F585E | Secondary text and control outlines; 6.85:1 on bg, 6.28:1 on surface-2. |
| `--c-border` | #CFC9BD | Hairline dividers only (1.55:1, decorative); never the only edge of a control. |
| `--c-primary` | #0F5C5A | Deep teal: calm, trustworthy, not the red/green of status colours; 7.34:1 on bg. |
| `--c-on-primary` | #FFFFFF | White on primary: 7.78:1. |
| `--c-urgent` | #B3261E | The one alarm colour, kept for items pushed at once and destructive buttons; 6.17:1 on bg. |
| `--c-on-urgent` | #FFFFFF | White on urgent: 6.54:1. |
| `--c-warn` | #8A5A00 | Dark amber, text-safe (a bright amber fails on white); used for the daily-digest state and "not synced yet"; 5.59:1 on bg. |
| `--c-ok` | #1B6B3A | Dark green for "nothing to check" and done steps; 6.17:1 on bg. |
| `--c-info` | #1F5F99 | Blue for record-only (evidence logged, no alert) and information; 6.28:1 on bg. |
| `--c-neutral` | #5B646B | Grey for unknown, offline, not-yet-loaded; deliberately not green, red or amber so it can never read as a verdict; 5.69:1 on bg. |
| `--c-focus` | #1457C8 | Distinct blue ring, 6.14:1 on bg and 6.51:1 on surface (needs 3:1). |
| `--font-ui` | system stack | No web fonts, no network; Roboto on Android, San Francisco on iPhone. |
| `--font-urdu` | Nastaliq then Naskh then system | Real Nastaliq where installed, Naskh fallback on Android Go where it is not (inferred). |
| `--fs-xs` | 0.875rem | The 14 px floor, secondary text only. |
| `--fs-s` | 1rem | Body at 16 px, the minimum for body. |
| `--fs-m` | 1.125rem | Row titles and button labels read first on a small screen. |
| `--fs-l` | 1.375rem | Page and section titles; counts as large text. |
| `--fs-xl` | 1.75rem | One screen headline at most. |
| `--fs-num` | 2.5rem | Big figures (amounts, counts) are the point of many screens. |
| `--fw-regular` / `--fw-strong` | 400 / 650 | Two weights only; 650 falls to 700 where variable weight is missing. |
| `--lh-tight` / `--lh-body` | 1.25 / 1.5 | Titles and body; Urdu overrides to 1.6 / 1.9 so Nastaliq marks are not clipped. |
| `--sp-1` to `--sp-6` | 4, 8, 12, 16, 24, 32 | One 4 px scale for all spacing; `--sp-2` is the minimum gap between tap targets. |
| `--radius-s/m/l` | 8 / 12 / 20 | Chips and inputs / cards / sheets and large buttons; friendly, not bubbly. |
| `--shadow-1` / `--shadow-2` | 0 1px 2px / 0 4px 12px | Only two, cheap to paint: cards at rest, sheets and toasts. |
| `--tap-min` | 48px | Material minimum touch target. |
| `--dur-fast/base/slow` | 100 / 200 / 300 ms | Press feedback / transitions / sheets; none above 300 ms. |
| `--ease-out` | cubic-bezier(0.2,0.8,0.2,1) | Entering things decelerate: feels quick. |
| `--ease-in-out` | cubic-bezier(0.4,0,0.2,1) | Things that move across the screen. |

### 2.2 Contrast ratios (computed with the WCAG 2.x relative-luminance formula, my own script, rounded to 2 places)

Text and on-colour pairs (AA needs 4.5:1; all pass):

| Pair | Ratio | AA |
|---|---|---|
| `--c-text` on `--c-bg` | 14.99:1 | pass |
| `--c-text` on `--c-surface` | 15.89:1 | pass |
| `--c-text` on `--c-surface-2` | 13.72:1 | pass |
| `--c-text-muted` on `--c-bg` | 6.85:1 | pass |
| `--c-text-muted` on `--c-surface` | 7.27:1 | pass |
| `--c-text-muted` on `--c-surface-2` | 6.28:1 | pass |
| `--c-on-primary` (#FFFFFF) on `--c-primary` | 7.78:1 | pass |
| `--c-on-urgent` (#FFFFFF) on `--c-urgent` | 6.54:1 | pass |

Status and accent colours as text or icons (all pass 4.5:1 on bg, surface and surface-2):

| Token | on bg | on surface | on surface-2 |
|---|---|---|---|
| `--c-primary` | 7.34 | 7.78 | 6.72 |
| `--c-urgent` | 6.17 | 6.54 | 5.64 |
| `--c-warn` | 5.59 | 5.93 | 5.12 |
| `--c-ok` | 6.17 | 6.54 | 5.65 |
| `--c-info` | 6.28 | 6.66 | 5.75 |
| `--c-neutral` | 5.69 | 6.03 | 5.21 |
| `--c-focus` | 6.14 | 6.51 | 5.62 |

Notes: `--c-border` on bg is 1.55:1 (decorative hairline only, not relied upon; controls use `--c-text-muted` outlines at 6.85:1 against the 3:1 non-text rule). If a builder needs a tinted state background, ask for new tokens; tints I checked, for the orchestrator's later use only: #E3F0EF (primary), #FBE9E7 (urgent), #FFF1D6 (warn), #E3F2E8 (ok), #E4EEF8 (info), #ECEEF0 (neutral) all keep their colour at 5.19:1 or better.

Source for the thresholds: `UXD SKILL.md:147-148` — "Text contrast | 4.5:1 normal, 3:1 large … Non-text contrast | 3:1 (UI boundaries, focus rings, icons)"; `PRO references\quick-reference.md:123` — "`color-semantic` - Define semantic color tokens (primary, secondary, error, surface, on-surface) not raw hex in components"; `IMP reference\android.md:30` — "Material color roles (primary, on-primary, surface …)".

---

## 3. Components

Common: every tappable part is at least `--tap-min` high; radius from tokens; text `--c-text` on `--c-surface`; states for every control: rest, pressed (100 ms, surface-2 and scale 0.98), focus-visible (3 px `--c-focus`), disabled (50% opacity plus a line saying why), loading (label becomes "Saving…" and the control locks).

Status marks (shared by several components), always icon + word, never colour alone: **none** = ring with tick, `--c-ok`, word "Nothing to check"; **urgent** = filled disc with "!" bar, `--c-urgent`, word "Needs you now"; **daily** = half-filled disc with a sun shape, `--c-warn`, word "In today's digest"; **record** = outlined square with a line, `--c-info`, word "Recorded"; plus **unknown/offline** = dashed ring with a dash, `--c-neutral`, word "Not known yet". Aggregation shows the worst state of its children: urgent over daily over record over none; any unknown child shows unknown unless a known urgent exists.

- **Card:** `--c-surface`, `--radius-m`, `--shadow-1`, padding `--sp-4`, one title at `--fs-m` strong and at most 3 lines of content; whole card tappable when it opens a detail, with a chevron (mirrors in RTL). States: rest, pressed (surface-2), loading (static placeholder), unknown (neutral mark, dash for figures). Never nested.
- **Chain-step card:** a card with a step number in a `--c-primary` disc, one-line title, one-line "why", and one primary button for the next action; only the next available step (1-2) appears on home. States: available, in progress (button reads "Continue"), done (check pop 200 ms, then leaves home, appears ticked on the Setup page), locked steps are not shown at all.
- **Count badge:** pill, minimum 24 px wide, `--fs-xs` strong, text on colour (`--c-on-urgent` on `--c-urgent`); shows 1-99 then "99+"; urgent colour only for urgent counts, `--c-neutral` background with white text for plain counts; hidden at zero; shows "–" in neutral when unknown, never 0.
- **Status mark:** the five marks above, 24 px icon with the word beside it at `--fs-xs`, or icon-only with an accessible name on tight rows. States: the four plus unknown.
- **List row:** minimum 56 px high, leading status mark (optional), title `--fs-m`, secondary line `--fs-xs` muted (time, "Waiting to sync"), trailing chevron or value (figures with tabular numerals); 1 px `--c-border` divider inset; whole row tappable. States: rest, pressed, pending-sync (clock mark, "Waiting to sync"), unknown.
- **Timeline row:** vertical line and a node on the start side (`inset-inline-start`), time at `--fs-xs` muted, event text `--fs-s`, node uses the status-mark shape/colour for that event; the evidence behind a flag expands inline under the row ("Show details"). States: past (solid node), now (ring node), pending sync (dashed node). Reads top to bottom in both languages; in RTL the line moves to the right side.
- **Primary button:** `--c-primary` fill, `--c-on-primary` text, `--fs-m` strong, min-height `--tap-min`, full width inside sheets and chain cards, `--radius-m`; one per screen region. States: rest, pressed (darker via transform scale only, no new colour), disabled (reason line), loading ("Saving…"). The destructive variant uses `--c-urgent` / `--c-on-urgent` and is spatially apart.
- **Secondary button:** transparent, 2 px `--c-primary` outline (3:1 or better), `--c-primary` text; same size as primary on confirm sheets (equal prominence); a text-only tertiary form for "Not now". States as primary.
- **Confirm sheet:** bottom sheet, `--c-surface`, `--radius-l` top corners, `--shadow-2`, scrim over the page, drag handle optional; contents in this order: title naming the action, amount at `--fs-num`, recipient/reason/date lines, evidence line for deductions, "This is your decision" line, primary then secondary button; focus moves into the sheet and returns on close; scrim tap or Back = "Go back" (before authentication). Opens in 300 ms from the bottom with `--ease-out` (transform only), exits in 200 ms. States: review, authenticating (PIN step, buttons locked), saving, saved (closes to a toast), failed (error text stays in the sheet with "Try again", nothing lost).
- **Tab bar:** bottom, `--c-surface`, top 1 px `--c-border`, height 64 px plus safe-area inset, 3-5 tabs equal width, icon 24 px over label at `--fs-xs` always visible; selected tab `--c-primary` icon and label plus a 3 px bar (not colour alone), others `--c-text-muted`; count badge on the icon corner (inline-end side). Order mirrors in RTL. States: selected, rest, pressed, badge, unknown-badge.
- **Top bar with back:** height 56 px plus top inset, `--c-surface`; back arrow button (48 px tap, mirrors in RTL) at the start, title `--fs-l` strong, one optional action at the end; a quiet status line below it when offline/stale/pending ("Saved on this phone. Last updated 9:05 am") in `--c-text-muted` at `--fs-xs`. Home has no back arrow, only title and the date.
- **Toast:** snackbar above the tab bar, `--c-text` fill with `--c-bg` text (high contrast), `--radius-m`, `--shadow-2`; text only (no emoji), at most one action ("Undo", "View"); plain confirmations auto-dismiss at 4 s, ones with an action stay 8 s, errors and anything about money stay until dismissed; `aria-live="polite"`; at most 3 stacked; never used for urgent items or flags (those are cards).
- **Empty state:** centred block inside the area: a 48 px static glyph in `--c-neutral` or `--c-ok`, a title at `--fs-m` strong, one line at `--fs-s` muted, one primary button when there is a useful next action. Four variants: first use, nothing to report ("Nothing to check" with last-updated time, glyph `--c-ok`), no results (button "Show all"), failure (this is an error state, with "Try again").
- **Offline banner:** strip below the top bar, `--c-surface-2` fill, 4 px start-side bar in `--c-neutral`, dash-ring mark, text "You're offline. Your records are safe on this phone." plus "Last updated 9:05 am"; appears only when fresh data matters or an action needs the network (otherwise the quiet status line is enough); dismissible per session, comes back if the situation changes; when back online it reads "Back online. Syncing 3 changes…" for 3 s and then goes. Not urgent-coloured: offline is normal. `aria-live="polite"`.

---

## 4. Open points left for the orchestrator (decided here, flagged for the record)

1. Money grouping is 3-digit ("Rs 125,000") and digits are Western in both languages: behind one formatter so the owner can change either.
2. Sentence case for English buttons (deviates from WDG :145 "Title Case").
3. No dark theme in the prototype.
4. The exact tab list belongs to the navigation tree session; this file fixes only the pattern (bottom bar, up to 5, "More" as last).
5. "No undo on money; a correction is a new entry" is inferred from the record rule; confirm against the definition.
6. Nastaliq availability on Android Go is unverified (no device evidence; code yields candidates, device evidence yields conclusions: ORCHESTRATION.md:160).

DONE 2026-12-08 00:25 +0500
