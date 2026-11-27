import SwiftUI

@main
struct RouterExampleApp: App {
    init() {
        // Registers the app with the framework before any view is created.
        router_example_install()
    }

    var body: some Scene {
        WindowGroup {
            ContentView()
                // Deep links: plugins get them first, then App::open_url.
                .onOpenURL { url in KrabikPlugins.open(url) }
        }
    }
}
