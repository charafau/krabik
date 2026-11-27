import SwiftUI

@main
struct TesterApp: App {
    init() {
        // Registers the app with the framework before any view is created.
        tester_install()
    }

    var body: some Scene {
        WindowGroup {
            ContentView()
        }
    }
}
