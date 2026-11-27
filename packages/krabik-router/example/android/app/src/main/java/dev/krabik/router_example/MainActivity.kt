package dev.krabik.router_example

import dev.krabik.ui.KrabikActivity

/** Loads the app's library, which includes the framework, and installs the app. */
class MainActivity : KrabikActivity() {
    override fun loadNativeLibrary() {
        System.loadLibrary("router_example")
    }

    override fun installApp() {
        AppBridge.install()
    }
}
