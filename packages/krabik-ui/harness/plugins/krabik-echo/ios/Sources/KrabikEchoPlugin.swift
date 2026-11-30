import UIKit

/// The iOS side of the echo plugin: answers with what it is given.
final class KrabikEchoPlugin: NSObject, KrabikPlugin, KrabikEcho.Echo {
    func onAttach(_ binding: KrabikPluginBinding) {
        KrabikEcho.setUp(binding, echo: self)
    }

    func echo(
        value: KrabikEcho.Everything,
        flag: Bool,
        small: Int32,
        big: Int64,
        ratio: Double,
        mood: KrabikEcho.Mood,
        maybeNumber: Int32?,
        result: KrabikResult<KrabikEcho.Everything>
    ) {
        var answer = value
        answer.flag = flag
        answer.small = small
        answer.big = big
        answer.ratio = ratio
        answer.mood = mood
        answer.maybeNumber = maybeNumber
        result.success(answer)
    }

    func refuse(reason: String, result: KrabikResult<Void>) {
        result.error(code: "refused", message: reason)
    }

    func count(count: Int32, stream: KrabikStream<Int32>) -> () -> Void {
        DispatchQueue.global().async {
            for number in 1...max(count, 1) where number <= count {
                if !stream.success(number) { break }
            }
        }
        return {}
    }
}
