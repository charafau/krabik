package dev.krabik.webview

import android.annotation.SuppressLint
import android.content.Context
import android.webkit.WebViewClient
import dev.krabik.ui.KrabikPlugin
import dev.krabik.ui.KrabikPluginBinding
import android.webkit.WebView as PlatformWebView

/** The Android side of the web view plugin: the platform's `WebView`. */
class WebViewPlugin : KrabikPlugin {
    override fun onAttach(binding: KrabikPluginBinding) {
        WebView.register(binding) { context, events -> Page(context, events) }
    }
}

private class Page(context: Context, events: WebView.Events) : WebView {
    private var shown: String? = null

    override val view = PlatformWebView(context).apply {
        webViewClient = object : WebViewClient() {
            override fun onPageFinished(view: PlatformWebView, url: String) {
                events.navigate(url)
            }
        }
    }

    @SuppressLint("SetJavaScriptEnabled")
    override fun update(props: WebViewProps) {
        view.settings.javaScriptEnabled = props.javascript != false
        // Only an address the application newly asks for is loaded, so the
        // pages the user reached by following links are left alone.
        if (props.url != shown) {
            shown = props.url
            if (props.url.isEmpty()) view.loadUrl("about:blank") else view.loadUrl(props.url)
        }
    }
}
