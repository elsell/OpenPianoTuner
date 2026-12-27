package org.openpianotuner.app

import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack
import kotlin.concurrent.thread

/** Plays one sound at a time; a new one takes over. `ended` is only called for a sound that got to its end. */
class Speaker(private val ended: () -> Unit) {
    private class Sound {
        @Volatile var on = true
    }
    private var now: Sound? = null

    fun play(samples: FloatArray, rate: Int) {
        stop()
        val mine = Sound()
        now = mine
        thread(name = "speaker") {
            val track = AudioTrack.Builder()
                .setAudioAttributes(AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_MEDIA).setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build())
                .setAudioFormat(AudioFormat.Builder().setSampleRate(rate).setEncoding(AudioFormat.ENCODING_PCM_FLOAT).setChannelMask(AudioFormat.CHANNEL_OUT_MONO).build())
                .setBufferSizeInBytes(maxOf(AudioTrack.getMinBufferSize(rate, AudioFormat.CHANNEL_OUT_MONO, AudioFormat.ENCODING_PCM_FLOAT), rate / 10 * Float.SIZE_BYTES))
                .build()
            try {
                track.play()
                var at = 0
                while (mine.on && at < samples.size) {
                    val n = track.write(samples, at, minOf(rate / 50, samples.size - at), AudioTrack.WRITE_BLOCKING)
                    if (n <= 0) break
                    at += n
                }
                if (mine.on) {
                    track.stop() // lets what is written play out
                    val limit = System.nanoTime() + 1_000_000_000L
                    while (mine.on && track.playbackHeadPosition < at && System.nanoTime() < limit) Thread.sleep(10)
                } else {
                    track.pause()
                    track.flush()
                }
            } finally {
                track.release()
            }
            if (mine.on) {
                mine.on = false
                ended()
            }
        }
    }

    /** True when it cut something off. */
    fun stop(): Boolean {
        val playing = now?.on == true
        now?.on = false
        now = null
        return playing
    }
}
