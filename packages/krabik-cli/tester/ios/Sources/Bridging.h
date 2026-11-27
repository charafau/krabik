// Exposes the framework's C interface and this app's install function to Swift.

#include "/Users/rafal_wachol/Projects/oss/krabik/packages/krabik-ui-dsl/shared/ios/KrabikIOS.h"

/// Registers the app with the framework. Call once at startup, before any
/// root view is created. Implemented in `rust/src/lib.rs`.
void tester_install(void);
