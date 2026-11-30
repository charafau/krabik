package com.example.krabik_ui

import dev.krabik.ui.*
/**
 * Installs the minimal todo app.
 *
 * [MainActivity] loads `krabik_ui_todo_minimal` first, then calls [install]
 * before any [RustRootView] is created: the framework has no application
 * until one is registered.
 */
object MinimalTodoBridge {
    /** Registers the minimal todo app factory with the DSL runtime. */
    external fun install()
}
