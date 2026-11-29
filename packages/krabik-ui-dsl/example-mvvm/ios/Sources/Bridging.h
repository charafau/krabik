// Exposes the framework's C interface and this app's install function to Swift.

#include "../../../shared/ios/KrabikIOS.h"

/// Registers the app with the framework. Call once at startup, before any
/// root view is created. Implemented in `rust/src/lib.rs`.
void example_mvvm_install(void);
