import AVFoundation
import UIKit

/// The view this application makes itself, for a `NativeView` node of the
/// showcase: a video. The star rating comes from the `krabik-rating` plugin.
enum NativeViews {
    static func register() {
        KrabikNativeViews.register("video") { emit in VideoView(emit: emit) }
    }
}

/// A looping video from an address.
private final class VideoView: NSObject, KrabikNativeView {
    private final class LayerView: UIView {
        override class var layerClass: AnyClass { AVPlayerLayer.self }
    }

    private let surface = LayerView()
    private let player = AVQueuePlayer()
    private var looper: AVPlayerLooper?
    private var shown: String?
    private let emit: (String) -> Void

    var view: UIView { surface }

    init(emit: @escaping (String) -> Void) {
        self.emit = emit
        super.init()
        (surface.layer as? AVPlayerLayer)?.player = player
        surface.backgroundColor = .black
        player.isMuted = true
    }

    func update(_ props: [String: String]) {
        let address = props["url"] ?? ""
        guard address != shown, let url = URL(string: address) else { return }
        shown = address
        looper = AVPlayerLooper(player: player, templateItem: AVPlayerItem(url: url))
        player.play()
        emit("playing")
    }
}
