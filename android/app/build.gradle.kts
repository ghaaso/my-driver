plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

// The repository root (android/ is one level below it).
val repoRoot: File = rootProject.projectDir.parentFile

android {
    namespace = "cc.mydriver.app"
    compileSdk = 35
    // The build-tools of the SDK record (docs/ops/ANDROID-ENV-RECORD.md); without this AGP 8.7 would download 34.0.0.
    buildToolsVersion = "35.0.0"

    defaultConfig {
        applicationId = "cc.mydriver.app"
        minSdk = 28
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        // The three libmd_ffi.so of ops/android/build-lib.ps1 (jniLibs is Gradle's default native folder).
        ndk { abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64") }
    }

    // Release signing is never in the repo and never read from a fixed path here: pass the four properties
    // (md.release.keystore, md.release.storepass, md.release.alias, md.release.keypass) on the command line or in the
    // user's gradle.properties (ops/android/README.md). Without them assembleRelease makes an unsigned APK.
    val releaseKeystore = providers.gradleProperty("md.release.keystore").orNull
    signingConfigs {
        if (releaseKeystore != null) {
            create("release") {
                storeFile = file(releaseKeystore)
                storePassword = providers.gradleProperty("md.release.storepass").get()
                keyAlias = providers.gradleProperty("md.release.alias").get()
                keyPassword = providers.gradleProperty("md.release.keypass").get()
            }
        }
    }

    buildTypes {
        debug {
            // The emulator's address for the PC (WSL forwards md-server's port there); cleartext is allowed for it in
            // src/debug/res/xml/network_security_config.xml only.
            buildConfigField("String", "BASE_URL", "\"http://10.0.2.2:18080\"")
            buildConfigField("boolean", "SOFTWARE_PASSKEY", "true")
        }
        release {
            buildConfigField("String", "BASE_URL", "\"https://api.mydriver.cc\"")
            buildConfigField("boolean", "SOFTWARE_PASSKEY", "false")
            isMinifyEnabled = false
            if (releaseKeystore != null) signingConfig = signingConfigs.getByName("release")
        }
    }

    buildFeatures {
        buildConfig = true
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }

    packaging {
        // Uncompressed, page-aligned native libraries (AGP 8.5.1+ aligns them to 16 KB).
        jniLibs { useLegacyPackaging = false }
    }

    testOptions {
        unitTests { isReturnDefaultValues = true }
    }

    // The UI pages (prototype/owner-ui, and prototype/driver-ui when it exists) are copied into the assets at build time.
    sourceSets {
        getByName("main") {
            assets.srcDir(layout.buildDirectory.dir("generated/uiAssets"))
        }
    }
}

// Copies the prototype pages unchanged into the build folder; the pages are never edited here.
val copyUiAssets = tasks.register<Sync>("copyUiAssets") {
    into(layout.buildDirectory.dir("generated/uiAssets"))
    from(File(repoRoot, "prototype/owner-ui")) {
        into("owner-ui")
        exclude("test/**")
    }
    val driverUi = File(repoRoot, "prototype/driver-ui")
    if (driverUi.isDirectory) {
        from(driverUi) {
            into("driver-ui")
            exclude("test/**")
        }
    }
}
// Every task that reads the assets folder waits for the copy (merge...Assets, lint, and so on).
tasks.matching { it.name.startsWith("merge") && it.name.endsWith("Assets") }.configureEach { dependsOn(copyUiAssets) }
tasks.matching { it.name.startsWith("generate") && it.name.endsWith("LintReportModel") }.configureEach { dependsOn(copyUiAssets) }

dependencies {
    implementation("androidx.webkit:webkit:1.12.1")
    implementation("androidx.biometric:biometric:1.1.0")
    implementation("androidx.credentials:credentials:1.3.0")
    implementation("androidx.credentials:credentials-play-services-auth:1.3.0")
    implementation("androidx.work:work-runtime-ktx:2.9.1")
    implementation("androidx.camera:camera-core:1.3.4")
    implementation("androidx.camera:camera-camera2:1.3.4")
    implementation("androidx.camera:camera-lifecycle:1.3.4")
    implementation("androidx.camera:camera-view:1.3.4")
    // On-device QR decoding (the model is bundled; no Google Play services needed).
    implementation("com.google.mlkit:barcode-scanning:17.3.0")
    // The generated UniFFI Kotlin bindings call the native library through JNA.
    implementation("net.java.dev.jna:jna:5.14.0@aar")

    // md-x-int-shell-duty:begin (INTEGRATION-PLAN 17.4: the phone own location, activity recognition and geofencing, UR-1)
    implementation("com.google.android.gms:play-services-location:21.3.0")
    // md-x-int-shell-duty:end

    testImplementation("junit:junit:4.13.2")

    androidTestImplementation("androidx.test.ext:junit:1.2.1")
    androidTestImplementation("androidx.test:runner:1.6.2")
    androidTestImplementation("androidx.test.espresso:espresso-web:3.6.1")
}

// int_android_shell_001 reads the debug APK, so the unit tests wait for it.
tasks.matching { it.name == "testDebugUnitTest" }.configureEach {
    dependsOn("assembleDebug")
}

// The tests find the project folders through these properties (the working directory of a test is the module).
tasks.withType<Test>().configureEach {
    systemProperty("md.repoRoot", repoRoot.absolutePath)
    systemProperty("md.moduleDir", projectDir.absolutePath)
}
