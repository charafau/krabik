package com.example.example_rop

/** Installs the app. [MainActivity] calls this once the library is loaded. */
object AppBridge {
    /** Registers the app with the framework; implemented in `rust/src/lib.rs`. */
    external fun install()
}
