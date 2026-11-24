// The Android side of the krabik-permissions plugin. Apps include this module through
// `krabik plugin sync`, so it uses the app's version catalog.

plugins {
  alias(libs.plugins.android.library)
}

android {
  namespace = "dev.krabik.permissions"
  compileSdk = 37

  defaultConfig {
    minSdk = 24
  }

  compileOptions {
    sourceCompatibility = JavaVersion.VERSION_17
    targetCompatibility = JavaVersion.VERSION_17
  }
}

kotlin {
  jvmToolchain(17)
}

// Several app builds can include this same directory; keep their outputs apart.
layout.buildDirectory.set(rootProject.layout.buildDirectory.dir("krabik-plugin-krabik-permissions"))

dependencies {
  implementation(project(":krabik-ui"))
}
