import AVFoundation
import UIKit

/// The iOS side of the video plugin: an `AVPlayerLayer`.
final class KrabikVideoPlugin: NSObject, KrabikPlugin {
    func onAttach(_ binding: KrabikPluginBinding) {
        KrabikVideo.register(binding, videoPlayer: { events in KrabikVideoPlayer(events) })
    }
}

/// A video from an address, which starts as soon as it is ready.
private final class KrabikVideoPlayer: NSObject, KrabikVideo.VideoPlayerView {
    private final class LayerView: UIView {
        override class var layerClass: AnyClass { AVPlayerLayer.self }
    }

    private let surface = LayerView()
    private let player = AVQueuePlayer()
    private let events: KrabikVideo.VideoPlayerEvents
    private var looper: AVPlayerLooper?
    private var status: NSKeyValueObservation?
    private var shown: String?
    private var looping: Bool?

    var view: UIView { surface }

    init(_ events: KrabikVideo.VideoPlayerEvents) {
        self.events = events
        super.init()
        (surface.layer as? AVPlayerLayer)?.player = player
        surface.backgroundColor = .black
    }

    func update(_ props: KrabikVideo.VideoPlayerProps) {
        player.isMuted = props.muted == true
        let looping = props.looping != false
        guard props.url != shown || looping != self.looping else { return }
        shown = props.url
        self.looping = looping
        looper = nil
        status = nil
        player.removeAllItems()
        guard let url = URL(string: props.url), !props.url.isEmpty else {
            events.failed()
            return
        }
        let item = AVPlayerItem(url: url)
        if looping {
            // The looper plays copies of the item; the first one says when it is ready.
            looper = AVPlayerLooper(player: player, templateItem: item)
        } else {
            player.insert(item, after: nil)
        }
        status = player.observe(\.currentItem?.status, options: [.initial, .new]) { [weak self] player, _ in
            guard let self, let item = player.currentItem else { return }
            switch item.status {
            case .readyToPlay:
                self.status = nil
                DispatchQueue.main.async { self.events.playing() }
            case .failed:
                self.status = nil
                DispatchQueue.main.async { self.events.failed() }
            default:
                break
            }
        }
        player.play()
    }
}
