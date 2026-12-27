package org.openpianotuner.app

import android.annotation.SuppressLint
import android.content.Context
import android.media.AudioFormat
import android.media.AudioManager
import android.media.AudioRecord
import android.media.MediaRecorder
import android.os.Process
import kotlin.concurrent.thread

/** Untouched sound from the microphone, a hundredth of a second at a time. */
class Microphone(private val context: Context, private val heard: (FloatArray, Double) -> Unit) {
    private class Session(val record: AudioRecord) {
        @Volatile var on = true
    }
    private var session: Session? = null
    val isOn get() = session != null

    /** False when there is no microphone to be had. Ask for permission first. */
    @SuppressLint("MissingPermission")
    fun start(): Boolean {
        if (isOn) return true
        val least = AudioRecord.getMinBufferSize(RATE, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_FLOAT)
        if (least <= 0) return false
        val raw = context.getSystemService(AudioManager::class.java).getProperty(AudioManager.PROPERTY_SUPPORT_AUDIO_SOURCE_UNPROCESSED) == "true"
        val record = try {
            AudioRecord(
                // Noise removal and automatic gain would eat the quiet partials.
                if (raw) MediaRecorder.AudioSource.UNPROCESSED else MediaRecorder.AudioSource.VOICE_RECOGNITION,
                RATE, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_FLOAT, maxOf(least * 2, RATE / 5 * Float.SIZE_BYTES),
            )
        } catch (_: IllegalArgumentException) {
            return false
        }
        if (record.state == AudioRecord.STATE_INITIALIZED) record.startRecording()
        if (record.recordingState != AudioRecord.RECORDSTATE_RECORDING) {
            record.release()
            return false
        }
        val mine = Session(record)
        session = mine
        thread(name = "microphone") {
            Process.setThreadPriority(Process.THREAD_PRIORITY_URGENT_AUDIO)
            val chunk = FloatArray(RATE / 100)
            while (mine.on) {
                val n = record.read(chunk, 0, chunk.size, AudioRecord.READ_BLOCKING)
                if (n < 0) break
                if (n > 0 && mine.on) heard(chunk.copyOf(n), record.sampleRate.toDouble())
            }
            record.stop()
            record.release()
        }
        return true
    }

    fun stop() {
        session?.on = false
        session = null
    }

    private companion object {
        const val RATE = 48_000
    }
}
