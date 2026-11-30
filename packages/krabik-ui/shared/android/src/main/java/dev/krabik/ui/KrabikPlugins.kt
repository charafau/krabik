package dev.krabik.ui

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.os.Handler
import android.os.Looper
import android.util.Log
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Native code that ships in a plugin crate.
 *
 * `krabik plugin sync` lists the plugins an application depends on in a
 * generated `GeneratedPluginRegistrant`, which creates each one and calls
 * [onAttach] once per process, before the first screen is shown.
 *
 * `krabik plugin generate` writes, for each trait of the plugin's Rust API,
 * an interface with one typed method per call and a `setUp` function that
 * makes an implementation of it answer. Rust calls the generated bridge
 * object directly through JNI, with real Kotlin values: no channel, no
 * encoding.
 */
interface KrabikPlugin {
    /** Sets up the plugin's APIs and views. */
    fun onAttach(binding: KrabikPluginBinding)
}

/**
 * Marks a class Rust reaches through JNI by name: generated bridges, data
 * classes and enums. R8 keeps these classes and their members as they are.
 */
@Target(AnnotationTarget.CLASS)
@Retention(AnnotationRetention.BINARY)
annotation class KrabikNative

/** What a plugin can reach when it is attached. */
class KrabikPluginBinding internal constructor(
    /** The application context. */
    val context: Context,
) {
    /** The activity on screen, or `null` between activities. */
    val activity: Activity? get() = KrabikPlugins.activity

    /** Makes `factory` the source of the plugin views named `name`. */
    fun view(name: String, factory: KrabikNativeViews.PluginFactory) {
        KrabikNativeViews.registerPlugin(name, factory)
    }

    /**
     * Hears the result of `ActivityCompat.requestPermissions`. Return `true`
     * from the listener when the request code was the plugin's own.
     */
    fun addPermissionsResultListener(
        listener: (requestCode: Int, permissions: Array<out String>, results: IntArray) -> Boolean,
    ) {
        KrabikPlugins.permissionListeners += listener
    }

    /**
     * Hears the result of `startActivityForResult`. Return `true` from the
     * listener when the request code was the plugin's own.
     */
    fun addActivityResultListener(
        listener: (requestCode: Int, resultCode: Int, data: Intent?) -> Boolean,
    ) {
        KrabikPlugins.activityResultListeners += listener
    }

    /** Hears every intent the activity receives after it started, such as a deep link. */
    fun addNewIntentListener(listener: (Intent) -> Unit) {
        KrabikPlugins.intentListeners += listener
    }
}

/**
 * The plugins of the process, and what their generated bridges use to
 * answer Rust.
 *
 * Rust calls a bridge's static methods on the main thread. Answers and
 * events go back through `native` methods that need no session, so a
 * plugin may answer from any thread, even after the activity that asked
 * was recreated.
 */
object KrabikPlugins {
    private const val TAG = "krabik"

    /** The failure code of a call whose API has no implementation. */
    private const val MISSING_PLUGIN = "missing_plugin"

    private val streams = HashMap<Long, () -> Unit>()
    private val main = Handler(Looper.getMainLooper())
    private var installed = false

    internal var activity: Activity? = null
        private set
    internal val permissionListeners =
        ArrayList<(Int, Array<out String>, IntArray) -> Boolean>()
    internal val activityResultListeners = ArrayList<(Int, Int, Intent?) -> Boolean>()
    internal val intentListeners = ArrayList<(Intent) -> Unit>()

    /**
     * Attaches every plugin the application was linked with, once per
     * process. Called by [KrabikActivity] after `installApp`.
     */
    @JvmStatic
    fun install(context: Context) {
        if (installed) return
        installed = true
        val binding = KrabikPluginBinding(context.applicationContext)
        val registrant = try {
            Class.forName("dev.krabik.generated.GeneratedPluginRegistrant")
        } catch (_: ClassNotFoundException) {
            // An application without plugins has no registrant.
            return
        }
        registrant.getMethod("register", KrabikPluginBinding::class.java).invoke(null, binding)
    }

    /** Registers a plugin by hand, for an application that does not use the generated registrant. */
    @JvmStatic
    fun attach(context: Context, plugin: KrabikPlugin) {
        plugin.onAttach(KrabikPluginBinding(context.applicationContext))
    }

    internal fun attachActivity(activity: Activity) {
        this.activity = activity
    }

    internal fun detachActivity(activity: Activity) {
        if (this.activity === activity) this.activity = null
    }

    internal fun onRequestPermissionsResult(
        requestCode: Int,
        permissions: Array<out String>,
        results: IntArray,
    ) {
        permissionListeners.any { it(requestCode, permissions, results) }
    }

    internal fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?): Boolean =
        activityResultListeners.any { it(requestCode, resultCode, data) }

    internal fun onNewIntent(intent: Intent) {
        intentListeners.forEach { it(intent) }
    }

    /**
     * Runs call `call` of the API on `channel` with `api`, or answers that
     * nothing implements it. Used by generated bridges.
     */
    @JvmStatic
    fun <T : Any> call(call: Long, channel: String, api: T?, body: (T) -> Unit) {
        if (api == null) {
            Log.w(TAG, "nothing implements \"$channel\"; was the plugin attached?")
            nativeFail(call, MISSING_PLUGIN, channel)
            return
        }
        try {
            body(api)
        } catch (error: Exception) {
            Log.e(TAG, "plugin \"$channel\" failed", error)
            nativeFail(call, "exception", error.toString())
        }
    }

    /**
     * Starts stream `stream` of the API on `channel` with `api` and keeps
     * what stops it. Used by generated bridges.
     */
    @JvmStatic
    fun <T : Any> listen(stream: Long, channel: String, api: T?, body: (T) -> () -> Unit) {
        if (api == null) {
            Log.w(TAG, "nothing implements \"$channel\"; was the plugin attached?")
            nativeStreamFail(stream, MISSING_PLUGIN, channel)
            return
        }
        try {
            val stop = body(api)
            synchronized(streams) { streams[stream] = stop }
        } catch (error: Exception) {
            Log.e(TAG, "plugin \"$channel\" failed to start a stream", error)
            nativeStreamFail(stream, "exception", error.toString())
        }
    }

    /** Stops a stream. Called by Rust. */
    @JvmStatic
    fun cancel(stream: Long) {
        val stop = synchronized(streams) { streams.remove(stream) }
        stop?.invoke()
    }

    internal fun event(stream: Long, value: Any?): Boolean = listening(stream, nativeEvent(stream, value))

    internal fun streamFail(stream: Long, code: String, message: String): Boolean =
        listening(stream, nativeStreamFail(stream, code, message))

    private fun listening(stream: Long, listening: Boolean): Boolean {
        if (!listening) {
            // Nobody listens any more: stop the plugin's work, on the main
            // thread like every other call into it.
            main.post { cancel(stream) }
        }
        return listening
    }

    // Internal names are mangled in bytecode; JNI looks these up by their
    // plain names.
    @JvmStatic
    @JvmName("nativeReply")
    internal external fun nativeReply(call: Long, value: Any?)

    @JvmStatic
    @JvmName("nativeFail")
    internal external fun nativeFail(call: Long, code: String, message: String)

    @JvmStatic
    private external fun nativeEvent(stream: Long, value: Any?): Boolean

    @JvmStatic
    private external fun nativeStreamFail(stream: Long, code: String, message: String): Boolean
}

/**
 * The answer to one call; what generated API interfaces receive. Answer
 * exactly once, from any thread.
 */
class KrabikResult<T>(private val call: Long) {
    private val answered = AtomicBoolean(false)

    /** Answers with `value`. */
    fun success(value: T) {
        if (first()) KrabikPlugins.nativeReply(call, if (value is Unit) null else value)
    }

    /** Answers with a failure the application receives as `PluginError::Native`. */
    fun error(code: String, message: String) {
        if (first()) KrabikPlugins.nativeFail(call, code, message)
    }

    private fun first(): Boolean {
        if (answered.compareAndSet(false, true)) return true
        Log.w("krabik", "a plugin answered call $call twice; the second answer is ignored")
        return false
    }
}

/** The events of one stream; what generated API interfaces receive. Send from any thread. */
class KrabikStream<T>(private val stream: Long) {
    /** Sends `value`. Returns `false` once the application no longer listens. */
    fun success(value: T): Boolean = KrabikPlugins.event(stream, value)

    /** Sends a failure. Returns `false` once the application no longer listens. */
    fun error(code: String, message: String): Boolean = KrabikPlugins.streamFail(stream, code, message)
}
