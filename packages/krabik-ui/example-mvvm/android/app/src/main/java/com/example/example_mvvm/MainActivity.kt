package com.example.example_mvvm

import dev.krabik.ui.KrabikActivity

/** Loads the app's library, which includes the framework, and installs the app. */
class MainActivity : KrabikActivity() {
    override fun loadNativeLibrary() {
        System.loadLibrary("example_mvvm")
    }

    override fun installApp() {
        AppBridge.install()
    }
}
