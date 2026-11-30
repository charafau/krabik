package dev.krabik.echo

import dev.krabik.ui.KrabikPlugin
import dev.krabik.ui.KrabikPluginBinding
import dev.krabik.ui.KrabikResult
import dev.krabik.ui.KrabikStream

/** The Android side of the echo plugin: answers with what it is given. */
class EchoPlugin : KrabikPlugin, Echo {
    override fun onAttach(binding: KrabikPluginBinding) {
        Echo.setUp(binding, this)
    }

    override fun echo(
        value: Everything,
        flag: Boolean,
        small: Int,
        big: Long,
        ratio: Double,
        mood: Mood,
        maybeNumber: Int?,
        result: KrabikResult<Everything>,
    ) {
        result.success(
            value.copy(flag = flag, small = small, big = big, ratio = ratio, mood = mood, maybeNumber = maybeNumber),
        )
    }

    override fun refuse(reason: String, result: KrabikResult<Unit>) {
        result.error("refused", reason)
    }

    override fun count(count: Int, stream: KrabikStream<Int>): () -> Unit {
        Thread {
            for (number in 1..count) {
                if (!stream.success(number)) break
            }
        }.start()
        return {}
    }
}
