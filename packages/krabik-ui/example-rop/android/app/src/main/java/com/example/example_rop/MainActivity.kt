package com.example.example_rop

import dev.krabik.ui.KrabikActivity

/** Loads the app's library, which includes the framework, and installs the app. */
class MainActivity : KrabikActivity() {
    override fun loadNativeLibrary() {
        System.loadLibrary("example_rop")
    }

    override fun installApp() {
        AppBridge.install()
    }
}
