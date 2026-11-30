import SwiftUI

@main
struct KrabikUiTodoApp: App {
    init() {
        // Registers this example's todo app with the framework before any view
        // is created.
        krabik_ui_todo_install()
    }

    var body: some Scene {
        WindowGroup {
            ContentView()
        }
    }
}
