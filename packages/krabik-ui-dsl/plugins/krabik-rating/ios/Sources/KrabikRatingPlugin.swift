import UIKit

/// The iOS side of the rating plugin: a row of star buttons.
final class KrabikRatingPlugin: NSObject, KrabikPlugin {
    func onAttach(_ binding: KrabikPluginBinding) {
        KrabikRating.register(binding, rating: { events in KrabikRatingStars(events) })
    }
}

/// Stars in a row; a tap on one fills it and the ones before it.
private final class KrabikRatingStars: NSObject, KrabikRating.RatingView {
    private let stack = UIStackView()
    private let events: KrabikRating.RatingEvents

    var view: UIView { stack }

    init(_ events: KrabikRating.RatingEvents) {
        self.events = events
        super.init()
        stack.axis = .horizontal
        stack.distribution = .fillEqually
    }

    func update(_ props: KrabikRating.RatingProps) {
        let outOf = Int(props.outOf ?? 5)
        while stack.arrangedSubviews.count < outOf {
            let star = UIButton(type: .system)
            star.tag = stack.arrangedSubviews.count + 1
            star.accessibilityLabel = "\(star.tag) stars"
            star.addTarget(self, action: #selector(tapped(_:)), for: .touchUpInside)
            stack.addArrangedSubview(star)
        }
        while stack.arrangedSubviews.count > outOf, let last = stack.arrangedSubviews.last {
            last.removeFromSuperview()
        }
        for case let star as UIButton in stack.arrangedSubviews {
            let name = star.tag <= Int(props.stars) ? "star.fill" : "star"
            star.setImage(UIImage(systemName: name), for: .normal)
        }
    }

    @objc private func tapped(_ sender: UIButton) {
        events.changed(Int32(sender.tag))
    }
}
