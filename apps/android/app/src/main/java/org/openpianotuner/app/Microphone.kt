package org.openpianotuner.app

import android.annotation.SuppressLint
import android.content.Context
import android.media.AudioFormat
import android.media.AudioManager
import android.media.AudioRecord
import android.media.MediaRecorder
import android.os.Process
import kotlin.concurrent.thread

/**
 * Untouched sound from the microphone, a hundredth of a second at a time. Opening it can take longer than a few frames, so that happens
 * on the thread that reads it.
 */
class Microphone(private val context: Context, private val heard: (FloatArray, Double) -> Unit) {
    private class Session {
        @Volatile var on = true
    }
    @Volatile private var session: Session? = null
    val isOn get() = session?.on == true

    /** Ask for permission first. `opened` hears, on another thread, whether there is a microphone to be had, unless it was stopped before. */
    fun start(opened: (Boolean) -> Unit) {
        if (isOn) return opened(true)
        val mine = Session()
        session = mine
        thread(name = "microphone") {
            Process.setThreadPriority(Process.THREAD_PRIORITY_URGENT_AUDIO)
            val record = open()
            if (record == null) {
                if (mine.on) {
                    mine.on = false
                    opened(false)
                }
                return@thread
            }
            if (mine.on) opened(true)
            val chunk = FloatArray(RATE / 100)
            while (mine.on) {
                val n = record.read(chunk, 0, chunk.size, AudioRecord.READ_BLOCKING)
                if (n < 0) break
                if (n > 0 && mine.on) heard(chunk.copyOf(n), record.sampleRate.toDouble())
            }
            record.stop()
            record.release()
        }
    }

    /** A record that is running, or nothing where there is no microphone to be had. */
    @SuppressLint("MissingPermission")
    private fun open(): AudioRecord? {
        val least = AudioRecord.getMinBufferSize(RATE, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_FLOAT)
        if (least <= 0) return null
        val raw = context.getSystemService(AudioManager::class.java).getProperty(AudioManager.PROPERTY_SUPPORT_AUDIO_SOURCE_UNPROCESSED) == "true"
        val record = try {
            AudioRecord(
                // Noise removal and automatic gain would eat the quiet partials.
                if (raw) MediaRecorder.AudioSource.UNPROCESSED else MediaRecorder.AudioSource.VOICE_RECOGNITION,
                RATE, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_FLOAT, maxOf(least * 2, RATE / 5 * Float.SIZE_BYTES),
            )
        } catch (_: IllegalArgumentException) {
            return null
        }
        if (record.state == AudioRecord.STATE_INITIALIZED) record.startRecording()
        if (record.recordingState == AudioRecord.RECORDSTATE_RECORDING) return record
        record.release()
        return null
    }

    fun stop() {
        session?.on = false
        session = null
    }

    private companion object {
        const val RATE = 48_000
    }
}
