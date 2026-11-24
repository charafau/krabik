package com.example.krabik_ui_dsl

import android.net.Uri
import android.view.View
import android.widget.VideoView
import dev.krabik.ui.KrabikNativeView
import dev.krabik.ui.KrabikNativeViews

/**
 * The view this application makes itself, for a `NativeView` node of the
 * showcase: a video. The star rating comes from the `krabik-rating` plugin.
 */
object NativeViews {
    fun register() {
        KrabikNativeViews.register("video") { context, emit ->
            object : KrabikNativeView {
                private val video = VideoView(context).apply {
                    setOnPreparedListener { player ->
                        player.isLooping = true
                        start()
                        emit("playing")
                    }
                    setOnErrorListener { _, _, _ ->
                        emit("failed")
                        true
                    }
                }
                private var shown: String? = null
                override val view: View = video

                override fun update(props: Map<String, String>) {
                    val url = props["url"].orEmpty()
                    if (url != shown) {
                        shown = url
                        video.setVideoURI(Uri.parse(url))
                    }
                }
            }
        }
    }
}
