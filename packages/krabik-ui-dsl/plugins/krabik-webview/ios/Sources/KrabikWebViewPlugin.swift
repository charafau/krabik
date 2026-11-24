import UIKit
import WebKit

/// The iOS side of the web view plugin: a `WKWebView`.
final class KrabikWebViewPlugin: NSObject, KrabikPlugin {
    func onAttach(_ binding: KrabikPluginBinding) {
        KrabikWebview.register(binding, webView: { events in KrabikWebViewPage(events) })
    }
}

/// A page in a `WKWebView`, which reports each page that finished loading.
private final class KrabikWebViewPage: NSObject, KrabikWebview.WebView, WKNavigationDelegate {
    private let web = WKWebView(frame: .zero)
    private let events: KrabikWebview.WebViewEvents
    private var shown: String?

    var view: UIView { web }

    init(_ events: KrabikWebview.WebViewEvents) {
        self.events = events
        super.init()
        web.navigationDelegate = self
    }

    func update(_ props: KrabikWebview.WebViewProps) {
        web.configuration.defaultWebpagePreferences.allowsContentJavaScript = props.javascript != false
        // Only an address the application newly asks for is loaded, so the
        // pages the user reached by following links are left alone.
        guard props.url != shown else { return }
        shown = props.url
        if let url = URL(string: props.url), !props.url.isEmpty {
            web.load(URLRequest(url: url))
        } else {
            web.loadHTMLString("", baseURL: nil)
        }
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        if let address = webView.url?.absoluteString {
            events.navigate(address)
        }
    }
}
