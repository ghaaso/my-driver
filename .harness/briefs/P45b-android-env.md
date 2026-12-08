# Brief P45b-android-env: Android toolchain installs on this PC (run I2)

Start line for the orchestrator: kind `run`, model **Sonnet**, effort **medium**. Title: `run: android environment`. Start only after the orchestrator's go for decision D4 of docs/plan/INTEGRATION-PLAN.md section 14.

Deliverable: docs\ops\ANDROID-ENV-RECORD.md

token limit 2.6 M (expected about 1.4 M, basis hc1-0110)

Never address the user (C19); if blocked, end with a closing message that begins `BLOCKED:`. No commit, no push. Load no skill. Read docs\orchestration\ORCHESTRATION.md in full first (a hook requires it), then docs\plan\INTEGRATION-PLAN.md sections 8.1 and 12 (wave B and C rows).

Do: install exactly the wave B rows of section 12 on Windows (JDK 17 Temurin; Android command-line tools into C:\Android\sdk; sdkmanager packages platform-tools, platforms;android-35, build-tools;35.0.0, the newest ndk;28.* it lists, emulator, system-images;android-35;google_apis;x86_64; the three rustup Android targets; `cargo install cargo-ndk --locked`), set ANDROID_HOME / ANDROID_NDK_HOME for the user, and check Windows Hypervisor Platform with `Get-WindowsOptionalFeature -Online -FeatureName HypervisorPlatform`. Do NOT enable a Windows feature or restart: if it is disabled, record that and end with `BLOCKED: Windows Hypervisor Platform is disabled; enabling it may need a restart (the user's machine)`. Long downloads in the background with a log; shell calls under 240 s. Nothing else is installed.

Record in the deliverable: each item, its exact version, its folder, and the output line of `java -version`, `sdkmanager --list_installed`, `rustup target list --installed`, `cargo ndk --version`, free space on C: before and after; `DONE <clock>` last. Closing message under 2 K tokens: outcome, path, blockers first, then the six phase-close answers (ORCHESTRATION section 7).
