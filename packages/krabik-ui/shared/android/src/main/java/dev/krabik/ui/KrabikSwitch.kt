package dev.krabik.ui

import android.content.Context
import com.google.android.material.materialswitch.MaterialSwitch

/**
 * The native widget used for `Switch` nodes: the Material 3 switch, which
 * takes its colors and shape from the app's Material 3 theme, or from the
 * theme Rust sent ([KrabikTheme]) once there is one.
 *
 * It owns the checked-state listener so user toggles are forwarded to Rust,
 * while state applied from Rust does not echo back as another event.
 */
class KrabikSwitch(
    context: Context,
    private val root: RustRootView,
    private val nodeId: Long,
) : MaterialSwitch(context) {

    private var silent = false

    init {
        applyTheme()
        setOnCheckedChangeListener { _, isChecked ->
            if (!silent) {
                root.onCheckedChanged(nodeId, isChecked)
            }
        }
    }

    /** Applies the checked state from Rust without reporting it back. */
    fun setCheckedSilently(checked: Boolean) {
        if (isChecked == checked) {
            return
        }

        silent = true
        try {
            isChecked = checked
        } finally {
            silent = false
        }
    }

    /**
     * Colors the switch with the theme Rust sent, the way Material 3 does
     * with its theme attributes: the accent track when on, an outlined
     * container track when off. Without a theme the XML theme stays.
     */
    fun applyTheme() {
        if (!KrabikTheme.isSet) return
        val color = { role: Int -> KrabikTheme.color(context, role)!! }
        val outline = color(KrabikTheme.OUTLINE)
        thumbTintList = KrabikTheme.checkedStates(color(KrabikTheme.ON_PRIMARY), outline)
        trackTintList = KrabikTheme.checkedStates(
            color(KrabikTheme.PRIMARY),
            color(KrabikTheme.SURFACE_CONTAINER_HIGHEST),
        )
        trackDecorationTintList = KrabikTheme.checkedStates(color(KrabikTheme.PRIMARY), outline)
    }
}
