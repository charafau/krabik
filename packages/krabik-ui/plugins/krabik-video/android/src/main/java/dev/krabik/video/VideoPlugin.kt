package dev.krabik.video

import android.content.Context
import android.media.MediaPlayer
import android.net.Uri
import android.view.View
import android.widget.VideoView
import dev.krabik.ui.KrabikPlugin
import dev.krabik.ui.KrabikPluginBinding

/** The Android side of the video plugin: the platform's `VideoView`. */
class VideoPlugin : KrabikPlugin {
    override fun onAttach(binding: KrabikPluginBinding) {
        VideoPlayerView.register(binding) { context, events -> Player(context, events) }
    }
}

private class Player(context: Context, events: VideoPlayerView.Events) : VideoPlayerView {
    private var shown: String? = null
    private var looping = true
    private var muted = false
    private var player: MediaPlayer? = null

    private val video = VideoView(context).apply {
        setOnPreparedListener { prepared ->
            player = prepared
            apply(prepared)
            start()
            events.playing()
        }
        setOnErrorListener { _, _, _ ->
            player = null
            events.failed()
            true
        }
    }

    override val view: View = video

    override fun update(props: VideoPlayerProps) {
        looping = props.looping != false
        muted = props.muted == true
        player?.let(::apply)
        if (props.url != shown) {
            shown = props.url
            player = null
            video.setVideoURI(Uri.parse(props.url))
        }
    }

    private fun apply(player: MediaPlayer) {
        player.isLooping = looping
        val volume = if (muted) 0f else 1f
        player.setVolume(volume, volume)
    }
}
