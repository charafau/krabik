import SwiftUI

@main
struct KrabikUiTodoMinimalApp: App {
    init() {
        // Registers this example's minimal todo app with the framework before any view
        // is created.
        krabik_ui_todo_minimal_install()
    }

    var body: some Scene {
        WindowGroup {
            ContentView()
        }
    }
}
