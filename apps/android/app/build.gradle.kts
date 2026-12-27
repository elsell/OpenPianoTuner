plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "org.openpianotuner.app"
    compileSdk {
        version = release(37) { minorApiLevel = 2 }
    }
    defaultConfig {
        applicationId = "com.jsksell.openpianotuner.app"
        minSdk = 26
        targetSdk = 37
        ndk { abiFilters += listOf("arm64-v8a", "x86_64") } // what build-core.sh builds: without the core, the app can't start
        versionCode = System.getenv("BUILD_NUMBER")?.toInt() ?: 1
        versionName = System.getenv("VERSION") ?: "0.0.0" // the Deliver workflow works it out (docs/releases.md)
    }
    // Only the Deliver workflow has the upload key.
    val uploadKey = System.getenv("UPLOAD_KEY")
    if (uploadKey != null) signingConfigs.create("upload") {
        storeFile = file(uploadKey)
        storeType = "pkcs12"
        storePassword = System.getenv("UPLOAD_KEY_PASSWORD")
        keyAlias = "upload"
        keyPassword = storePassword
    }
    buildTypes {
        release {
            if (uploadKey != null) signingConfig = signingConfigs.getByName("upload")
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    buildFeatures {
        compose = true
    }
    // Both written by build-core.sh.
    sourceSets.getByName("main") {
        jniLibs.directories.add("build/core/jniLibs")
        kotlin.directories.add("build/core/kotlin")
    }
    // The made-up piano for the review pictures.
    sourceSets.getByName("debug") {
        assets.directories.add("../../../review")
    }
}

val buildCore by tasks.registering(Exec::class) {
    description = "Builds the Rust core and its Kotlin face."
    workingDir = rootDir
    commandLine("sh", "build-core.sh")
    // Cargo knows best whether anything changed.
    outputs.upToDateWhen { false }
}
tasks.named("preBuild") { dependsOn(buildCore) }

dependencies {
    implementation(platform(libs.compose.bom))
    implementation(libs.compose.ui)
    implementation(libs.compose.material3)
    implementation(libs.compose.navigation.suite)
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.core)
    implementation(libs.androidx.splashscreen)
    implementation(libs.androidx.lifecycle.runtime)
    implementation(libs.androidx.lifecycle.viewmodel)
    implementation(libs.kotlinx.serialization.json)
    implementation(variantOf(libs.jna) { artifactType("aar") })
}
