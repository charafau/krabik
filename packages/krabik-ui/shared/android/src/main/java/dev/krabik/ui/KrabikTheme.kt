package dev.krabik.ui

import android.content.Context
import android.content.res.ColorStateList
import android.content.res.Configuration

/**
 * The application's theme, as Rust's `App::theme` returns it, for the native
 * chrome: the toolbar, the window behind the content, the bottom navigation,
 * the floating action button and the switch.
 *
 * Rust sends a light and a dark ARGB value per role, in the order of
 * `CHROME_ROLES` in `rust/src/theme.rs`; the indexes below must match it.
 * The value shown is picked from the configuration, so a switch between
 * light and dark needs nothing from Rust.
 *
 * Until Rust sends a theme the chrome keeps the colors of the app's XML
 * theme, which is what the default theme stands for.
 */
internal object KrabikTheme {
    const val PRIMARY = 0
    const val ON_PRIMARY = 1
    const val PRIMARY_CONTAINER = 2
    const val ON_PRIMARY_CONTAINER = 3
    const val SECONDARY_CONTAINER = 4
    const val SURFACE = 5
    const val ON_SURFACE = 6
    const val ON_SURFACE_VARIANT = 7
    const val BACKGROUND = 8
    const val OUTLINE = 9
    const val SURFACE_CONTAINER = 10
    const val SURFACE_CONTAINER_HIGHEST = 11
    private const val ROLES = 12

    /** Light and dark value per role, or null while the XML theme applies. */
    @Volatile
    private var colors: IntArray? = null

    /** Whether Rust has sent a theme. */
    val isSet: Boolean get() = colors != null

    /** Stores the colors Rust sent. An array of the wrong size is ignored. */
    fun set(values: IntArray) {
        if (values.size == ROLES * 2) {
            colors = values
        }
    }

    /** The color of [role] in the appearance [context] shows, or null. */
    fun color(context: Context, role: Int): Int? {
        val values = colors ?: return null
        val night = context.resources.configuration.uiMode and
            Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
        return values[role * 2 + if (night) 1 else 0]
    }

    /** One color for checked views and another for the rest. */
    fun checkedStates(checked: Int, other: Int): ColorStateList = ColorStateList(
        arrayOf(intArrayOf(android.R.attr.state_checked), intArrayOf()),
        intArrayOf(checked, other),
    )
}
