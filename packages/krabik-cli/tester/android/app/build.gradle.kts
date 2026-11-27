plugins {
  alias(libs.plugins.android.application)
}

android {
  namespace = "com.example.tester"
  compileSdk = 37

  defaultConfig {
    applicationId = "com.example.tester"
    minSdk = 24
    targetSdk = 37
    versionCode = 1
    versionName = "1.0"
  }

  buildTypes {
    release {
      isMinifyEnabled = false
    }
  }
  compileOptions {
    sourceCompatibility = JavaVersion.VERSION_17
    targetCompatibility = JavaVersion.VERSION_17
  }
}

kotlin {
  jvmToolchain(17)
}

dependencies {
  // The framework's Android half.
  implementation(project(":krabik-ui"))
  // The plugins the Rust crate depends on; see krabik-plugins.settings.gradle.kts.
  implementation(project(":krabik-plugins"))
}

// Builds ../rust for Android and packages the library with the app.
extra["krabikMinSdk"] = android.defaultConfig.minSdk
apply(from = project(":krabik-ui").projectDir.resolve("rust.gradle.kts"))
