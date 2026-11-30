import SwiftUI

@main
struct KrabikUiApp: App {
    init() {
        // Registers the gallery with the framework before any view is created.
        krabik_ui_harness_install()
    }

    var body: some Scene {
        WindowGroup {
            ContentView()
        }
    }
}
