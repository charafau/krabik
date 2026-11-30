import SwiftUI

@main
struct KrabikUiExampleApp: App {
    init() {
        // Registers this example's showcase app with the framework before any view
        // is created.
        krabik_ui_example_install()
    }

    var body: some Scene {
        WindowGroup {
            ContentView()
        }
    }
}
