package dev.krabik.ui

import android.content.Context
import android.graphics.Color
import android.os.Bundle
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import androidx.fragment.app.Fragment

/** One native navigation screen hosting a Rust-rendered subtree. */
class KrabikScreenFragment : Fragment() {
    private var host: RustRootView? = null

    override fun onCreateView(
        inflater: LayoutInflater,
        container: ViewGroup?,
        savedInstanceState: Bundle?,
    ): View {
        val context = requireContext()
        val view = RustRootView(
            context,
            requireArguments().getLong(SESSION),
            requireArguments().getLong(HOST),
        )
        // Screens are opaque, like native destinations. Without this the
        // outgoing screen shows through the incoming one during a transition.
        view.setBackgroundColor(themeBackground(context))
        host = view
        return view
    }

    override fun onDestroyView() {
        // The session owns the host; a screen can recreate its view after a
        // pop, and a modal host is removed by the Rust presentation sync.
        host = null
        super.onDestroyView()
    }

    companion object {
        private const val SESSION = "session"
        private const val HOST = "host"

        fun newInstance(session: Long, host: Long): KrabikScreenFragment =
            KrabikScreenFragment().apply {
                arguments = Bundle().apply {
                    putLong(SESSION, session)
                    putLong(HOST, host)
                }
            }
    }
}

/**
 * The background of opaque screens: the theme Rust sent, or the activity
 * theme's background before there is one.
 */
internal fun themeBackground(context: Context): Int {
    KrabikTheme.color(context, KrabikTheme.BACKGROUND)?.let { return it }
    val attributes = context.obtainStyledAttributes(intArrayOf(android.R.attr.colorBackground))
    return try {
        attributes.getColor(0, Color.WHITE)
    } finally {
        attributes.recycle()
    }
}
