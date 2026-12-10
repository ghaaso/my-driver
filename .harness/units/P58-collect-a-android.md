# P58 helper A: Android end-to-end testing learning resources

Collected 2026-12-10 by collect helper A. "Fetched" means a WebFetch in this run. All quotes below are marked web (fetched in this run). No verdict on any product.

## Table

| id | title | URL | fetched | kind | topics | what it covers | scope vs topic | why worth reading |
|---|---|---|---|---|---|---|---|---|
| A1 | Android Debug Bridge (adb) | https://developer.android.com/tools/adb | yes | official doc | 1,2,6 | adb architecture, shell, am/pm/cmd, forward, screenrecord, bugreport | wider | base reference for every device command |
| A2 | UI Automator (modern 2.4 API) | https://developer.android.com/training/testing/other-components/ui-automator | yes | official guide | 1,6 | uiAutomator DSL, onElement waits, watchFor permission dialogs, screenshots, ResultsReporter, legacy migration | equal | the newer UI Automator API; cross-app and system UI |
| A3 | Espresso-Web (WebView) | https://developer.android.com/training/testing/espresso/web | yes | official guide | 1,2 | onWebView, WebDriver atoms, JavaScript must be on, reset() | equal | in-process WebView driver and its limits |
| A4 | Espresso idling resources | https://developer.android.com/training/testing/espresso/idling-resource | yes | official guide | 1,6 | what Espresso syncs, why sleep/latches are bad, CountingIdlingResource, registration | equal | sync model behind flakiness advice |
| A5 | AndroidJUnitRunner and Android Test Orchestrator | https://developer.android.com/training/testing/instrumented-tests/androidx-test-libraries/runner | yes | official doc | 1,6 | runner, size annotations, sharding via am instrument, Orchestrator isolation, clearPackageData | wider | per-test Instrumentation, crash isolation, cost |
| A6 | Scale your tests with build-managed (Gradle Managed) devices | https://developer.android.com/studio/test/gradle-managed-devices | yes | official doc | 1,4,6 | GMD config, groups, sharding, ATD images, GPU flag for CI, Firebase Test Lab (background) | equal | headless snapshot-backed emulators from Gradle |
| A7 | Big test stability | https://developer.android.com/training/testing/instrumented-tests/stability | yes | official guide | 1,6 | flakiness causes, no sleep, wait-until, retries at several levels | equal | Android's own flakiness guidance for big tests |
| A8 | Fundamentals of testing Android apps | https://developer.android.com/training/testing/fundamentals | yes | official guide | 6 | small/medium/big tests, instrumented vs local | wider | vocabulary for "big test" |
| A9 | Maestro documentation home | https://docs.maestro.dev/ | yes | official doc | 1 | section map: flows, CLI, Studio, cloud, commands, known issues | wider | entry point; home page lists no WebView or multi-device page |
| A10 | Maestro known issues | https://docs.maestro.dev/extra-materials/troubleshooting/known-issues.md | yes | official doc | 1,2 | Android device quirks, androidWebViewHierarchy: devtools, flakiness notes | narrower | the only fetched Maestro page naming WebView support |
| A11 | Maestro Android platform support | https://docs.maestro.dev/platform-support/android | yes | official doc | 1,6 | adb connection, emulators and devices, app preinstalled, cloud parallelism | equal | setup facts; no WebView content |
| A12 | Maestro: 5 ways to fix flaky mobile UI tests | https://maestro.dev/insights/5-ways-to-fix-flaky-mobile-ui-tests | no (search result only) | maintainer write-up | 1,6 | Maestro's own take on flakiness and waits | narrower | maintainers' view of waits |
| A13 | Appium documentation | https://appium.io/docs/en/latest/ | yes | official doc | 1 | intro, quickstart, drivers, reference, guides (capabilities, contexts) | wider | official hub for sessions, contexts, capabilities |
| A14 | Appium UiAutomator2 driver docs | https://appium.github.io/appium-uiautomator2-driver/latest/ | yes (landing only) | official doc | 1 | driver reference; nav shows Guides: Hybrid Applications, Testing in Parallel; Reference: Capabilities | equal | driver reference for contexts, chromedriver, parallel |
| A15 | Appium hybrid app guide (legacy docs) | https://appium.github.io/appium.io/docs/en/writing-running-appium/web/hybrid/ | yes | official doc (legacy) | 1,2 | NATIVE_APP / WEBVIEW_* contexts, chromedriver, setWebContentsDebuggingEnabled | equal | context switching on one page; legacy docs |
| A16 | Chrome DevTools: remote debugging WebViews | https://developer.chrome.com/docs/devtools/remote-debugging/webviews | yes | official doc | 2 | enabling WebView debugging in app code, chrome://inspect, troubleshooting | equal | canonical WebView inspection page |
| A17 | Chrome DevTools: remote debug Android devices | https://developer.chrome.com/docs/devtools/remote-debugging | yes | official doc | 2 | USB debugging, chrome://inspect, adb forward to chrome_devtools_remote, /json endpoints | equal | the adb forward and CDP endpoint recipe |
| A18 | Android: Debug using Chrome DevTools | https://developer.android.com/develop/ui/views/layout/webapps/debug-chrome-devtools | no (search result only) | official doc | 2 | Android-side page on WebView debugging | narrower | same topic from the Android side |
| A19 | Chrome DevTools Protocol viewer | https://chromedevtools.github.io/devtools-protocol/ | yes (text mostly navigation) | official doc | 2 | domain reference; tip-of-tree, stable 1.3 | wider | protocol reference behind Puppeteer/Playwright |
| A20 | Playwright: class Android | https://playwright.dev/docs/api/class-android | yes | official doc | 2 | experimental Android support, adb, webView() returns a Page | equal | WebView over CDP without Appium |
| A21 | Chrome DevTools MCP: debugging Android | https://raw.githubusercontent.com/ChromeDevTools/chrome-devtools-mcp/HEAD/docs/debugging-android.md | no (search result only) | maintainer write-up | 2 | adb forward to Chrome on Android and attaching a CDP client | narrower | Chrome-team recipe; unverified |
| A22 | About passkeys (Android) | https://developer.android.com/identity/passkeys | yes | official doc | 3 | passkeys in Credential Manager, Android 9+ | equal | overview and next-step links |
| A23 | Credential Manager overview | https://developer.android.com/identity/sign-in/credential-manager | yes | official doc | 3 | features, WebView compatibility, providers, terminology | wider | scope of the API |
| A24 | Credential Manager in WebView | https://developer.android.com/identity/sign-in/credential-manager-webview | yes | official guide | 3,2 | WebView passkeys via androidx.webkit, setWebAuthenticationSupport, asset linking | equal | the WebView passkey path |
| A25 | Credential Manager codelab | https://codelabs.developers.google.com/credential-manager-api-for-android | yes | codelab | 3 | prerequisites incl. screen lock, asset linking, sample flow | equal | closest thing to a test-setup checklist |
| A26 | Digital Asset Links: getting started | https://developers.google.com/digital-asset-links/v1/getting-started | yes | official doc | 3 | assetlinks.json location and format | equal | file passkeys and app links depend on |
| A27 | Passkey support on Android and Chrome | https://developers.google.com/identity/passkeys/supported-environments | no (search result only) | official doc | 3 | supported environments | narrower | version support table |
| A28 | Emulator command-line options | https://developer.android.com/studio/run/emulator-commandline | yes | official doc | 4 | -no-window, -no-snapshot*, -memory, -gpu, -port, -accel, -wipe-data, -report-console | equal | flags from the brief; -read-only and -cores are not on this page |
| A29 | Emulator console commands | https://developer.android.com/studio/run/emulator-console | yes | official doc | 4,5 | geo fix/nmea, network speed/delay, power, gsm, snapshots, screenrecord, gRPC | equal | console auth, adb emu, gRPC for CI |
| A30 | Configure hardware acceleration | https://developer.android.com/studio/run/emulator-acceleration | yes | official doc | 4 | WHPX, AEHD sunset, -accel-check, -gpu modes, restrictions | equal | Windows hypervisor facts and dates |
| A31 | Extended controls | https://developer.android.com/studio/run/emulator-extended-controls | yes | official doc | 4,5 | location routes, GPX/KML playback, cellular, battery | equal | route playback and speed |
| A32 | Run apps on the Android Emulator | https://developer.android.com/studio/run/emulator | yes | official doc | 4 | system requirements, AVDs, snapshots | wider | stated RAM and disk requirements |
| A33 | What's new in scalable automated testing (ATD post) | https://android-developers.googleblog.com/2021/10/whats-new-in-scalable-automated-testing.html | no (search result only) | maintainer write-up | 4,6 | ATD images, sharding trade-off | narrower | origin and figures of ATD (2021) |
| A34 | Test with Doze and App Standby | https://developer.android.com/training/monitoring-device-state/doze-standby | yes | official doc | 5 | Doze and Standby rules, adb test steps | equal | exact adb commands |
| A35 | Background location limits (Android 8.0) | https://developer.android.com/about/versions/oreo/background-location-limits | yes | official doc | 5 | few-times-per-hour limit, FGS and geofencing exceptions | equal | applies regardless of target SDK |
| A36 | Background location access checklist | https://developer.android.com/develop/sensors-and-location/location/background | yes | official doc | 5 | background permission, limits, Play policy | equal | permission side |
| A37 | Foreground service types | https://developer.android.com/develop/background-work/services/fgs/service-types | yes | official doc | 5 | type declaration (Android 14), location type prerequisites, shortService, BOOT_COMPLETED limits | equal | Android 14/15 type rules |
| A38 | Restrictions on starting foreground services from the background | https://developer.android.com/develop/background-work/services/fgs/restrictions-bg-start | yes | official doc | 5 | Android 12+ start restriction, exemptions, while-in-use, Logcat marker | equal | what breaks a background-started location service |
| A39 | Configure on-device developer options | https://developer.android.com/studio/debug/dev-options | yes | official doc | 5,6 | Don't keep activities, background process limit, mock location app, stay awake, show taps | wider | process-death and device-state toggles |
| A40 | Logcat command-line tool | https://developer.android.com/tools/logcat | yes | official doc | 6 | buffers, filter specs, formats | equal | artifact capture |
| A41 | Perfetto documentation | https://perfetto.dev/docs/ | yes | official doc | 6 | tracing toolkit; Android tutorials listed | wider | trace artifacts |
| A42 | Flaky Tests at Google and How We Mitigate Them | https://testing.googleblog.com/2016/05/flaky-tests-at-google-and-how-we.html | yes (post body NOT captured, only comments) | maintainer write-up | 6 | Google's flakiness experience | equal | read in a browser; no quotes from this run |
| A43 | Where do our flaky tests come from? | https://testing.googleblog.com/2017/04/where-do-our-flaky-tests-come-from.html | yes (post body NOT captured, only comments) | maintainer write-up | 6 | flakiness vs test size | equal | same caveat as A42 |
| A44 | Android Espresso Revealed (Zelenchuk, Apress 2019) | https://link.springer.com/book/9781484243145 | no (search result only) | book | 1,6 | Espresso primer incl. UI Automator pairing | narrower | only proper testing book found; 2019, check currency |

## Verbatim quotes (all: web (fetched in this run))

### A1 adb
- "The `screenrecord` utility can record at any supported resolution and bit rate you request ... with a maximum length of three minutes."
- "`--time-limit time` | Set the maximum recording time, in seconds. The default and maximum value is 180 (3 minutes)."
- "adb forward tcp:6100 tcp:7100"

### A2 UI Automator
- "This documentation covers the modern approach to writing UI Automator tests, introduced with UI Automator 2.4 ... The API is under development"
- "Built-in waiting mechanism for conditional elements `onElement*(timeoutMs: Long = 10000)`"
- "UI Automator lets you test an app from outside of the app's process. This lets you test release versions with minification applied."
- "`waitForStable()` works by waiting until no changes are detected in the accessibility tree for a set period. Note that this UI stability check doesn't guarantee that the app is fully idle, as background tasks might still be running."
- dependency shown: `androidx.test.uiautomator:uiautomator:2.4.0-alpha05`

### A3 Espresso-Web
- "the WebView under test must have JavaScript enabled."
- "Enabling JavaScript may cause the WebView under test to be reloaded."
- "If you need to test only the `WebView` itself ... consider writing a general web test using a framework like WebDriver."

### A4 Idling resources
- "Espresso isn't aware of any other asynchronous operations, including those running on a background thread"
- "you must register these idling resources **before** you need them."
- Bad workarounds named: Thread.sleep(), retry wrappers, CountDownLatch.

### A5 Runner and Orchestrator
- "Each test runs in its own `Instrumentation` instance."
- "This isolation results in a possible increase in test execution time as the Android Test Orchestrator restarts the application after each test."
- "adb shell am instrument -w -e numShards 10 -e shardIndex 2"
- "`@RequiresDevice`: Specifies that the test should run only on physical devices, not on emulators."
- "testInstrumentationRunnerArguments clearPackageData: 'true'" makes the Orchestrator run "pm clear" after each test.

### A6 Gradle Managed Devices
- "This feature, available for API levels 27 and higher"
- "android.experimental.androidTest.numManagedDeviceShards=<number_of_shards>"; three devices with two shards gives "a total of six virtual devices".
- "ATDs currently support only API level 30." with `systemImageSource = "aosp-atd"` or "google-atd".
- "Screenshot tests that depend on hardware rendering currently aren't supported when using ATDs."
- "-Pandroid.testoptions.manageddevices.emulator.gpu=swiftshader_indirect" for servers without hardware rendering (note A30 lists swiftshader_indirect as deprecated since 36.4.9).

### A7 Big test stability
- "You should avoid pausing your tests for an arbitrary period (sleep) to let the app run and stabilize."
- "The primary measures you can take to reduce flakiness are the following: Configure devices correctly; Prevent synchronization issues; Implement retries"
- "UI Automator tests might require more manual synchronization so they tend to be less reliable."
- "Add retrying mechanisms to big tests, but always fix flaky tests."

### A8 Fundamentals
- "Instrumented tests run on an Android device, either physical or emulated."
- "Not all unit tests are local, and not all end-to-end tests run on a device."

### A10 Maestro known issues
- "Add `androidWebViewHierarchy: devtools` at the top of the flow to use Chrome DevTools. This isn't yet supported in Maestro Studio Desktop."
- "Devices that block installation of the companion APK are not supported."
- The fetch result stated the page does not cover running tests across multiple devices.

### A11 Maestro Android
- "Maestro assumes the application is already installed on the target device/emulator before the test begins." (the fetch tool labelled its quotes paraphrases; confirm in the page)
- Maestro Cloud "spins up multiple virtual Android devices to run your tests in parallel." (same caveat)

### A15 Appium hybrid (legacy docs)
- "Appium comes with built-in hybrid support via Chromedriver"
- "it is necessary to set to true the setWebContentsDebuggingEnabled property"
- "This returns a list of contexts we can access, like 'NATIVE_APP' or 'WEBVIEW_1'"
- "with the native context id (generally 'NATIVE_APP') to leave the web context"

### A16 WebView remote debugging
- "On Android 4.4 (KitKat) or later, use DevTools to debug WebView content in native Android applications."
- "WebView debugging must be enabled from within your application."
- "WebView debugging is not affected by the state of the debuggable flag in the application's manifest."

### A17 Remote debug devices
- "adb forward tcp:9222 localabstract:chrome_devtools_remote" then `http://localhost:9222/json` and `http://localhost:9222/json/version`.
- Open "chrome://inspect#devices" and make sure Discover USB devices is on.

### A20 Playwright Android
- Support is "experimental", for Chrome for Android and Android WebView.
- Needs "Chrome 105" or newer and "Enable command line on non-rooted devices" on in chrome://flags.
- "Raw USB operation is not yet supported, so you need ADB."

### A22 Passkeys
- "Credential Manager's passkeys implementation works on devices running Android 9 (API level 28) and higher."
- "The public key is stored on the app server and the private key is securely stored on the user's device on a credential provider like Google Password Manager."

### A24 WebView passkeys
- "Credential Manager is supported natively in the `android.webkit.WebView` library in version 1.12.0 and later."
- "You will also need to associate your app with a website that your app owns using digital asset linking."
- "The WebKit library doesn't support `mediation:"conditional"` requests."
- Sample dependencies shown: credentials 1.6.0-beta02, webkit 1.14.0.

### A25 Codelab
- "Make sure to register a screen lock (biometric or otherwise)." (the page also lists Android 9 or higher for passkeys)
- "This sample app requires a digital asset linking to a website for Credential Manager to validate the linking."
- The fetch reported the page lists no Google account prerequisite and does not address emulator support.

### A26 Digital Asset Links
- Statement list at "https://www.example.com/.well-known/assetlinks.json" "must use that exact name and location."

### A28 Emulator command line
- "`-memory size` Specifies the physical RAM size, from 1536 to 8192 MBs."
- "`-no-window` Disables graphical window display on the emulator. This option is useful when running the emulator on servers that have no display."
- "`-no-snapshot` Inhibits both the automatic load and save operations, causing the emulator to execute a full boot sequence and to lose its state when closed."
- "The range is 5554 to 5682, allowing for 64 concurrent virtual devices." and "If any of the console or `adb` ports are already in use, the emulator won't start."
- "The `emulator` tool is deprecated. Instead, use the Android CLI `android emulator` command"

### A29 Emulator console
- "The emulator listens for connections on ports 5554 to 5585 and accepts connections from localhost only."
- "`geo fix longitude latitude [altitude] [satellites] [velocity]`" (longitude first; velocity in knots).
- "`geo nmea sentence` ... Only '$GPGGA' and '$GPRCM' sentences are currently supported."
- "If you have multiple emulators running at the same time, you must pass in the serial of the specific emulator you're targeting: `adb -s emulator-serial emu command commandParameter`"
- "`power capacity percent`: Sets remaining battery capacity state as a percent from 0 to 100."

### A30 Hardware acceleration
- "On Windows, we recommend using the Microsoft-supplied Windows Hypervisor Platform (WHPX), which requires Windows 10 version 1803 or higher."
- "the Android Emulator hypervisor driver will be sunset on December 31, 2026."
- "You can't run a VM-accelerated emulator inside another VM, such as a VM hosted by VirtualBox, VMWare, or Docker."
- "-gpu modes: auto, host, software, lavapipe, swiftshader, swangle"; swiftshader_indirect, guest, swangle_indirect "deprecated in version 36.4.9".
- From A28: acceleration "off" "is not supported and is very slow. To use it, set the `ANDROID_I_WANT_MY_TCG` environment variable to `yes`."

### A31 Extended controls
- "Controls for the device's location information are organized under two tabs: Single points and Routes."
- "The speed defaults to the Delay value (Speed 1X). You can increase the speed by double (Speed 2X), triple (Speed 3X), and so on."
- "some of these extended control options are only available when you run the emulator in a separate window, outside of Android Studio."

### A32 Emulator overview
- Requirements: "16 GB RAM", "64-bit Windows 10 or higher", "16 GB disk space"; "Running higher API levels and/or virtual devices with larger screens may require higher system specs than listed above."

### A34 Doze and Standby
- "Configure a hardware device or virtual device with an Android 6.0 (API level 23) or higher system image."
- `adb shell dumpsys deviceidle force-idle`, then `adb shell dumpsys deviceidle unforce`, then `adb shell dumpsys battery reset`.
- `adb shell dumpsys battery unplug` and `adb shell am set-inactive <packageName> true`; wake with `... false`; check with `adb shell am get-inactive <packageName>`.
- "Neither `setAndAllowWhileIdle()` nor `setExactAndAllowWhileIdle()` can fire alarms more than once per nine minutes, per app."
- "Doesn't let `JobScheduler` run. `WorkManager` uses `JobScheduler` internally, so `WorkManager` tasks don't run."

### A35 Background location limits
- "Under these conditions, apps can receive location updates only a few times each hour."
- "These limitations apply to all apps used on devices running Android 8.0 (API level 26) or higher, regardless of an app's target SDK version."
- "If your app starts a foreground service while running in the background on a device that runs Android 11 (API level 30) or higher, your app cannot access location information unless the user has granted the ACCESS_BACKGROUND_LOCATION permission"
- Geofencing: "The average responsiveness for a geofencing event is every couple of minutes or so."

### A37 Foreground service types
- "Beginning with Android 14 (API level 34), you must declare an appropriate service type for each foreground service."
- Location type: "you cannot create a `location` foreground service while your app is in the background, unless you've been granted the ACCESS_BACKGROUND_LOCATION runtime permission."
- "Apps that target Android 15 or higher are not allowed to launch a data sync foreground service from a `BOOT_COMPLETED` broadcast receiver." (same for mediaPlayback, mediaProjection, phoneCall)
- shortService "can only run for a short period of time (about 3 minutes)."

### A38 FGS background start
- "Apps that target Android 12 (API level 31) or higher can't start foreground services while the app is running in the background, except for a few special cases" (system throws ForegroundServiceStartNotAllowedException).
- Logcat marker: "Foreground service started from background can not have location/camera/microphone access: service SERVICE_NAME"
- Exemption: "Your app receives an event that's related to geofencing or activity recognition transition."

### A39 Developer options
- "Enable **Don't keep activities** to increase battery life by destroying every activity as soon as the user leaves the activity's main view."
- "**Select mock location app:** Use this option to fake the GPS location of the device ... download and install a GPS mock location app."
- "The `adb` demo mode commands might not work on all devices ... only verified to work on Nexus and Pixel devices."

### A40 Logcat
- "adb logcat ActivityManager:I MyApp:D *:S"; "`*:S` lets your filters serve as an allowlist"
- "many of the options are only usable as `root`."

### A41 Perfetto
- Fetch summary: "officially supported" for Android system traces, heap dumps, native heap profiles, callstack sampling; the landing page has no dedicated Android quickstart.

### A42, A43 Google Testing Blog
- No usable quotes: the fetches returned reader comments, not the post bodies. Do not cite figures from this run.

## Searched, nothing usable; tool notes

- Official page for passkey testing on an emulator (Google account, Play image): none found. https://developer.android.com/identity/credential-manager/testing returned 404. The codelab says nothing on emulators or a Google account. Only third-party items seen (Bitwarden issue, Corbado blog); not collected.
- Official doc for `cmd connectivity airplane-mode`: none found; only gists and AOSP fork commits. Not collected.
- Official doc for `cmd location` test providers: none found. https://developer.android.com/develop/sensors-and-location/location/mock returned 404; only mirrors of the legacy "Testing Using Mock Locations" page.
- Process death by adb (`am kill`): no official page found; the adb page text had no `am kill` (grep of the fetched text). Only A39 "Don't keep activities".
- Maestro: no fetched page on multiple local devices, WebView waits or flakiness waits; subpage URLs not found from the home and flows pages.
- Appium: UiAutomator2 landing page was navigation only; Hybrid Applications and Testing in Parallel guides exist per navigation but were not fetched (URLs unknown, not guessed).
- Emulator `-read-only` and `-cores`: not on the command-line page (A28); not found elsewhere in this run.
- Firebase Test Lab own docs: not fetched; background only inside A6.
- Puppeteer official Android page: none found.
- Books: one proper book (A44); two Leanpub self-published titles seen, dated or unclear, not listed.
- Maintainer conference talks: not searched separately.
- Passkey create page https://developer.android.com/identity/credential-manager/passkeys/create-passkeys returned 404 (the page is under /identity/passkeys/; not fetched).
- Tool failures: WebFetch 404 on three guessed URLs above; Google Testing Blog fetches lost the post body; the adb and emulator console fetches returned very large text (adb saved to a file). WebSearch worked but returns summaries, so no search-only text is quoted.
- Rule note: a hook required reading docs/orchestration/ORCHESTRATION.md once before any other tool; that is the only repository file read (the brief said none). No project name or path went into any query.
DONE Thu Dec 10 03:12:06 PST 2026
