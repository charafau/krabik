import UIKit

/// Native code that ships in a plugin crate.
///
/// `krabik plugin sync` adds each plugin's Swift sources to the app and lists
/// the plugins in a generated `GeneratedPluginRegistrant`, which creates each
/// one and calls `onAttach` once, before Rust first needs a plugin.
///
/// `krabik plugin generate` writes, for each trait of the plugin's Rust API,
/// a protocol with one typed method per call and a `setUp` function that
/// makes an implementation of it answer. Rust calls the generated bridge
/// class directly through the Objective-C runtime, with Foundation values
/// and generated value objects: no channel, no encoding.
protocol KrabikPlugin: AnyObject {
    /// Sets up the plugin's APIs and views.
    func onAttach(_ binding: KrabikPluginBinding)
}

/// The class `krabik plugin sync` generates, found by name so an app without
/// plugins needs none.
@objc protocol KrabikPluginRegistrant {
    static func register(_ binding: KrabikPluginBinding)
}

/// The block Rust gives a call: the answer, or `nil` and a failure's code
/// and message. A generated bridge wraps it in a `KrabikResult`.
typealias KrabikReplyBlock = @convention(block) (AnyObject?, NSString?, NSString?) -> Void

/// The block Rust gives a stream, like `KrabikReplyBlock`; it returns
/// whether the application still listens.
typealias KrabikEventBlock = @convention(block) (AnyObject?, NSString?, NSString?) -> Bool

/// What a plugin can reach when it is attached.
final class KrabikPluginBinding: NSObject {
    /// The view controller at the root of the key window, to present from.
    var rootViewController: UIViewController? {
        let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
        let window = scenes.flatMap(\.windows).first(where: \.isKeyWindow) ?? scenes.first?.windows.first
        var top = window?.rootViewController
        while let presented = top?.presentedViewController {
            top = presented
        }
        return top
    }

    /// Makes `factory` the source of the plugin views named `name`.
    func view(_ name: String, _ factory: @escaping KrabikNativeViews.PluginFactory) {
        KrabikNativeViews.register(name, plugin: factory)
    }

    /// Hears every URL the app is opened with, such as a deep link. Return
    /// `true` from the listener when the URL was the plugin's own. The app
    /// passes URLs on with `KrabikPlugins.open(_:)`, for example from
    /// SwiftUI's `.onOpenURL`.
    func addOpenURLListener(_ listener: @escaping (URL) -> Bool) {
        KrabikPlugins.urlListeners.append(listener)
    }
}

/// The plugins of the app, and what their generated bridges use to answer
/// Rust.
///
/// Rust calls a bridge's class methods on the main thread. Each call
/// carries a block for the answer, which a plugin may call from any thread.
@objc(KrabikPlugins)
final class KrabikPlugins: NSObject {
    fileprivate static var urlListeners: [(URL) -> Bool] = []
    private static var streams: [Int64: () -> Void] = [:]
    private static var installed = false

    /// The failure code of a call whose API has no implementation.
    private static let missingPlugin = "missing_plugin"

    /// Attaches every plugin the app was linked with, once. Called before
    /// the first call and the first view; an app may call it earlier.
    static func install() {
        guard !installed else { return }
        installed = true
        let registrant: AnyClass? = NSClassFromString("KrabikGeneratedPluginRegistrant")
        (registrant as? KrabikPluginRegistrant.Type)?.register(KrabikPluginBinding())
    }

    /// Registers a plugin by hand, for an app that does not use the generated registrant.
    static func attach(_ plugin: KrabikPlugin) {
        plugin.onAttach(KrabikPluginBinding())
    }

    /// Offers `url` to the plugins, and to the Rust application when none
    /// of them takes it. Returns whether a plugin took it. The app calls it
    /// from SwiftUI's `.onOpenURL`.
    @discardableResult
    static func open(_ url: URL) -> Bool {
        install()
        if urlListeners.contains(where: { $0(url) }) {
            return true
        }
        KrabikHostController.open(url)
        return false
    }

    /// Runs a call of the API on `channel` with its implementation, or
    /// answers that nothing implements it. A value from Rust that `body`
    /// cannot read is answered as a failure. Used by generated bridges.
    static func call<T>(
        _ channel: String,
        _ api: @autoclosure () -> T?,
        _ reply: @escaping KrabikReplyBlock,
        _ body: (T) throws -> Void
    ) {
        install()
        guard let api = api() else {
            NSLog("krabik: nothing implements \"%@\"; was the plugin attached?", channel)
            reply(nil, missingPlugin as NSString, channel as NSString)
            return
        }
        do {
            try body(api)
        } catch {
            reply(nil, "bad_arguments", "\(error)" as NSString)
        }
    }

    /// Starts stream `stream` of the API on `channel` with its
    /// implementation and keeps what stops it. Used by generated bridges.
    static func listen<T>(
        _ stream: Int64,
        _ channel: String,
        _ api: @autoclosure () -> T?,
        _ events: @escaping KrabikEventBlock,
        _ body: (T) throws -> () -> Void
    ) {
        install()
        guard let api = api() else {
            NSLog("krabik: nothing implements \"%@\"; was the plugin attached?", channel)
            _ = events(nil, missingPlugin as NSString, channel as NSString)
            return
        }
        do {
            streams[stream] = try body(api)
        } catch {
            _ = events(nil, "bad_arguments", "\(error)" as NSString)
        }
    }

    /// Stops a stream. Called by Rust.
    @objc static func cancel(_ stream: Int64) {
        streams.removeValue(forKey: stream)?()
    }
}

/// The answer to one call; what generated API protocols receive. Answer
/// exactly once, from any thread.
final class KrabikResult<T> {
    private let reply: KrabikReplyBlock
    private let encode: (T) -> AnyObject?
    private var answered = false
    private let lock = NSLock()

    init(_ reply: @escaping KrabikReplyBlock, encode: @escaping (T) -> AnyObject?) {
        self.reply = reply
        self.encode = encode
    }

    /// Answers with `value`.
    func success(_ value: T) {
        if first() { reply(encode(value), nil, nil) }
    }

    /// Answers with a failure the application receives as `PluginError::Native`.
    func error(code: String, message: String) {
        if first() { reply(nil, code as NSString, message as NSString) }
    }

    private func first() -> Bool {
        lock.lock()
        defer { lock.unlock() }
        if answered {
            NSLog("krabik: a plugin answered a call twice; the second answer is ignored")
            return false
        }
        answered = true
        return true
    }
}

/// The events of one stream; what generated API protocols receive. Send
/// from any thread.
final class KrabikStream<T> {
    private let stream: Int64
    private let events: KrabikEventBlock
    private let encode: (T) -> AnyObject?

    init(_ stream: Int64, _ events: @escaping KrabikEventBlock, encode: @escaping (T) -> AnyObject?) {
        self.stream = stream
        self.events = events
        self.encode = encode
    }

    /// Sends `value`. Returns `false` once the application no longer listens.
    @discardableResult func success(_ value: T) -> Bool {
        listening(events(encode(value), nil, nil))
    }

    /// Sends a failure. Returns `false` once the application no longer listens.
    @discardableResult func error(code: String, message: String) -> Bool {
        listening(events(nil, code as NSString, message as NSString))
    }

    private func listening(_ listening: Bool) -> Bool {
        if !listening {
            // Nobody listens any more: stop the plugin's work, on the main
            // thread like every other call into it.
            let stream = self.stream
            DispatchQueue.main.async { KrabikPlugins.cancel(stream) }
        }
        return listening
    }
}

/// A value from Rust did not have the type the plugin's API declares.
struct KrabikDecodeError: Error, CustomStringConvertible {
    let description: String

    init(_ description: String) {
        self.description = description
    }
}

/// Turns the Foundation objects Rust sends into the Swift types a plugin's
/// API declares, and back. Used by generated code.
enum KrabikNative {
    static func bool(_ value: AnyObject?) throws -> Bool {
        try number(value).boolValue
    }

    static func int32(_ value: AnyObject?) throws -> Int32 {
        try number(value).int32Value
    }

    static func int64(_ value: AnyObject?) throws -> Int64 {
        try number(value).int64Value
    }

    static func double(_ value: AnyObject?) throws -> Double {
        try number(value).doubleValue
    }

    static func string(_ value: AnyObject?) throws -> String {
        guard let value = value as? NSString else { throw mismatch("a string", value) }
        return value as String
    }

    static func data(_ value: AnyObject?) throws -> Data {
        guard let value = value as? NSData else { throw mismatch("data", value) }
        return value as Data
    }

    /// The items of an array; `NSNull` items are `nil`.
    static func array(_ value: AnyObject?) throws -> [AnyObject?] {
        guard let value = value as? NSArray else { throw mismatch("an array", value) }
        return value.map { item in item is NSNull ? nil : item as AnyObject }
    }

    /// The entries of a dictionary with string keys; `NSNull` values are `nil`.
    static func dictionary(_ value: AnyObject?) throws -> [String: AnyObject?] {
        guard let value = value as? NSDictionary else { throw mismatch("a dictionary", value) }
        var entries: [String: AnyObject?] = [:]
        for (key, item) in value {
            guard let key = key as? String else { throw mismatch("a string key", key as AnyObject) }
            entries[key] = item is NSNull ? nil : item as AnyObject
        }
        return entries
    }

    /// `nil` for `nil` or `NSNull`, otherwise what `read` makes of it.
    static func optional<T>(_ value: AnyObject?, _ read: (AnyObject) throws -> T) rethrows -> T? {
        guard let value, !(value is NSNull) else { return nil }
        return try read(value)
    }

    /// The case of an `@objc` enum with raw value `raw`.
    static func enumCase<T: RawRepresentable>(_ raw: Int32, _: T.Type) throws -> T where T.RawValue == Int32 {
        guard let value = T(rawValue: raw) else { throw KrabikDecodeError("\(T.self) has no case \(raw)") }
        return value
    }

    /// An object of the generated class `T`.
    static func object<T: NSObject>(_ value: AnyObject?, _: T.Type) throws -> T {
        guard let value = value as? T else { throw mismatch("a \(T.self)", value) }
        return value
    }

    /// An array for Rust: `nil` items become `NSNull`.
    static func array(_ items: [AnyObject?]) -> NSArray {
        items.map { $0 ?? NSNull() } as NSArray
    }

    /// A dictionary for Rust: `nil` values become `NSNull`.
    static func dictionary(_ entries: [String: AnyObject?]) -> NSDictionary {
        entries.mapValues { $0 ?? NSNull() } as NSDictionary
    }

    private static func number(_ value: AnyObject?) throws -> NSNumber {
        guard let value = value as? NSNumber else { throw mismatch("a number", value) }
        return value
    }

    private static func mismatch(_ expected: String, _ value: AnyObject?) -> KrabikDecodeError {
        KrabikDecodeError("expected \(expected), got \(String(describing: value))")
    }
}
