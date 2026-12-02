import org.gradle.api.tasks.testing.Test
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.kotlin.serialization)
    alias(libs.plugins.ksp)
}

// The backend base URL. Override for a physical device with
// ./gradlew :app:assembleDebug -Ppekwaab.apiBaseUrl=http://192.168.0.10:8080
val apiBaseUrl: String = (project.findProperty("pekwaab.apiBaseUrl") as String?)
    ?: "http://10.0.2.2:8080"

// Release signing is opt-in: set the PEKWAAB_KEYSTORE* environment variables to sign; without them
// `assembleRelease` still produces an unsigned APK for smoke testing.
val releaseKeystore: String? = System.getenv("PEKWAAB_KEYSTORE")
val releaseStorePassword: String? = System.getenv("PEKWAAB_KEYSTORE_PASSWORD")
val releaseKeyAlias: String? = System.getenv("PEKWAAB_KEY_ALIAS")
val releaseKeyPassword: String? = System.getenv("PEKWAAB_KEY_PASSWORD")

android {
    namespace = "com.pekwaab.app"
    compileSdk = 36
    buildToolsVersion = "36.0.0"

    defaultConfig {
        applicationId = "com.pekwaab.app"
        minSdk = 26
        targetSdk = 36
        versionCode = (project.findProperty("pekwaab.versionCode") as String?)?.toIntOrNull() ?: 1
        versionName = (project.findProperty("pekwaab.versionName") as String?) ?: "0.0.1"

        buildConfigField("String", "API_BASE_URL", "\"$apiBaseUrl\"")
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    signingConfigs {
        if (releaseKeystore != null) {
            create("release") {
                storeFile = file(releaseKeystore)
                storePassword = releaseStorePassword
                keyAlias = releaseKeyAlias
                keyPassword = releaseKeyPassword
            }
        }
    }

    buildTypes {
        debug {
            isMinifyEnabled = false
        }
        release {
            if (releaseKeystore != null) {
                signingConfig = signingConfigs.getByName("release")
            }
            isMinifyEnabled = false
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
        }
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    packaging {
        resources {
            excludes += "/META-INF/{AL2.0,LGPL2.1}"
        }
    }

    bundle {
        language {
            // Keep every translation in the base APK so the in-app picker also works offline.
            enableSplit = false
        }
    }

    testOptions {
        unitTests.isReturnDefaultValues = true
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_17)
    }
}

// LocalizationTest reads the resource XML directly, so translation edits must rerun the JVM tests.
tasks.withType<Test>().configureEach {
    inputs.dir("src/main/res")
}

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.lifecycle.runtime.ktx)
    implementation(libs.androidx.lifecycle.runtime.compose)
    implementation(libs.androidx.lifecycle.viewmodel.compose)

    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.graphics)
    implementation(libs.androidx.compose.ui.tooling.preview)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.compose.material.icons.core)
    debugImplementation(libs.androidx.compose.ui.tooling)

    implementation(libs.androidx.car.app)
    implementation(libs.androidx.car.app.projected)

    implementation(libs.play.services.location)
    implementation(libs.osmdroid.android)

    implementation(libs.okhttp)
    implementation(libs.okhttp.logging)
    implementation(libs.kotlinx.serialization.json)
    implementation(libs.kotlinx.coroutines.android)

    implementation(libs.androidx.room.runtime)
    implementation(libs.androidx.room.ktx)
    ksp(libs.androidx.room.compiler)

    implementation(libs.androidx.work.runtime)

    testImplementation(libs.junit)
}
