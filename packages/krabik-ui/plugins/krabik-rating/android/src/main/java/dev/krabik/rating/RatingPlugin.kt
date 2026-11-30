package dev.krabik.rating

import android.content.Context
import android.view.View
import android.widget.RatingBar
import dev.krabik.ui.KrabikPlugin
import dev.krabik.ui.KrabikPluginBinding

/** The Android side of the rating plugin: the platform's `RatingBar`. */
class RatingPlugin : KrabikPlugin {
    override fun onAttach(binding: KrabikPluginBinding) {
        RatingView.register(binding) { context, events -> Stars(context, events) }
    }
}

private class Stars(context: Context, events: RatingView.Events) : RatingView {
    private val bar = RatingBar(context).apply {
        stepSize = 1f
        setOnRatingBarChangeListener { _, rating, fromUser ->
            if (fromUser) events.changed(rating.toInt())
        }
    }

    override val view: View = bar

    override fun update(props: RatingProps) {
        val outOf = props.outOf ?: 5
        if (bar.numStars != outOf) bar.numStars = outOf
        // Setting the same rating again would be harmless, but skipping it
        // keeps a tap in progress undisturbed.
        if (bar.rating != props.stars.toFloat()) bar.rating = props.stars.toFloat()
    }
}
