package dev.krabik.ui

import android.annotation.SuppressLint
import android.content.Context
import android.util.Log
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout

/**
 * A view of the application's own inside a Rust-described screen.
 *
 * Rust lays [view] out and calls [update] with the properties the
 * description gives, at first and whenever they change.
 */
interface KrabikNativeView {
    val view: View

    /** Shows the string properties of a plain `NativeView`. */
    fun update(props: Map<String, String>) {}

    /** Shows the properties of a plugin's view: an instance of its generated `…Props` class. */
    fun updateNative(props: Any) {}
}

/**
 * The views an application supplies for `NativeView` nodes, by name.
 *
 * Register a factory before the first screen is shown, for example in
 * `Application.onCreate` or at the top of the activity's `onCreate`:
 *
 * ```kotlin
 * KrabikNativeViews.register("rating") { context, emit ->
 *     object : KrabikNativeView {
 *         override val view = RatingBar(context).apply {
 *             setOnRatingBarChangeListener { _, rating, fromUser ->
 *                 if (fromUser) emit(rating.toString())
 *             }
 *         }
 *         override fun update(props: Map<String, String>) {
 *             view.rating = props["value"]?.toFloatOrNull() ?: 0f
 *         }
 *     }
 * }
 * ```
 *
 * `emit` sends a string to the application's `on_event`.
 */
object KrabikNativeViews {
    fun interface Factory {
        fun create(context: Context, emit: (String) -> Unit): KrabikNativeView
    }

    /**
     * Makes the views of a plugin. The code `krabik plugin generate` writes
     * registers one for each view in the plugin's Rust API.
     */
    fun interface PluginFactory {
        fun create(context: Context, events: KrabikViewEvents): KrabikNativeView
    }

    /** The name the framework's own web view is registered under. */
    const val WEB_VIEW = "krabik.webview"

    private val factories = HashMap<String, PluginFactory>()
    private val missing = HashSet<String>()

    init {
        register(WEB_VIEW) { context, emit -> KrabikWebView(context, emit) }
    }

    /** Makes `factory` the source of the views named `name`. */
    @JvmStatic
    fun register(name: String, factory: Factory) {
        factories[name] = PluginFactory { context, events ->
            factory.create(context) { value -> events.emit("", value) }
        }
    }

    /** Makes `factory` the source of the plugin views named `name`. */
    @JvmStatic
    fun registerPlugin(name: String, factory: PluginFactory) {
        factories[name] = factory
    }

    /** Creates the host view of one `NativeView` node. Called by Rust. */
    @JvmStatic
    fun create(context: Context, root: RustRootView, nodeId: Long): View =
        Host(context, root, nodeId)

    /** Gives a host its name and properties. Called by Rust. */
    @JvmStatic
    fun update(host: View, name: String, keys: Array<String>, values: Array<String>) {
        (host as? Host)?.show(name)?.update(keys.zip(values).toMap())
    }

    /** Gives a plugin view's host its name and properties. Called by Rust. */
    @JvmStatic
    fun updateTyped(host: View, name: String, props: Any) {
        (host as? Host)?.show(name)?.updateNative(props)
    }

    /** The frame Rust positions; the application's view fills it. */
    private class Host(
        context: Context,
        private val root: RustRootView,
        private val nodeId: Long,
    ) : FrameLayout(context) {
        private var name: String? = null
        private var content: KrabikNativeView? = null

        /** Shows the view registered as `name`; returns it, when there is one. */
        fun show(name: String): KrabikNativeView? {
            if (name != this.name) {
                this.name = name
                removeAllViews()
                val factory = factories[name]
                if (factory == null && missing.add(name)) {
                    Log.w("krabik", "no native view is registered as \"$name\"")
                }
                content = factory?.create(context) { event, value ->
                    root.onNativeEvent(nodeId, event, value)
                }
                content?.let {
                    addView(
                        it.view,
                        LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT),
                    )
                }
            }
            return content
        }
    }
}

/**
 * How a plugin's view reports an event: its name and its value, which is
 * of the type the Rust API declares (`null` for `()`). The generated
 * `Events` class of each view wraps this in one typed method per event.
 */
fun interface KrabikViewEvents {
    fun emit(event: String, value: Any?)
}

/** The framework's own native view: the platform's web view. */
private class KrabikWebView(context: Context, emit: (String) -> Unit) : KrabikNativeView {
    private var shown: String? = null

    override val view = WebView(context).apply {
        webViewClient = object : WebViewClient() {
            override fun onPageFinished(view: WebView, url: String) {
                emit(url)
            }
        }
    }

    @SuppressLint("SetJavaScriptEnabled")
    override fun update(props: Map<String, String>) {
        view.settings.javaScriptEnabled = props["javascript"] != "false"
        val url = props["url"].orEmpty()
        // Only an address the application newly asks for is loaded, so the
        // pages the user reached by following links are left alone.
        if (url != shown) {
            shown = url
            if (url.isEmpty()) view.loadUrl("about:blank") else view.loadUrl(url)
        }
    }
}
