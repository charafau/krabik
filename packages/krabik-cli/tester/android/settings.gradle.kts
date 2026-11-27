pluginManagement {
  repositories {
    google {
      content {
        includeGroupByRegex("androidx.*")
        includeGroupByRegex("com\\.android.*")
        includeGroupByRegex("com\\.google.*")
      }
    }
    mavenCentral()
    gradlePluginPortal()
  }
}

dependencyResolutionManagement {
  repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
  repositories {
    google {
      content {
        includeGroupByRegex("androidx.*")
        includeGroupByRegex("com\\.android.*")
        includeGroupByRegex("com\\.google.*")
      }
    }
    mavenCentral()
  }
}

plugins {
  id("org.gradle.toolchains.foojay-resolver-convention") version "1.0.0"
}

rootProject.name = "tester"

include(":app")

// The framework's Android library, in a local krabik checkout.
include(":krabik-ui")
project(":krabik-ui").projectDir = file("/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/shared/android")

// The plugins the Rust crate depends on, linked by `krabik plugin sync`.
apply(from = "krabik-plugins.settings.gradle.kts")
