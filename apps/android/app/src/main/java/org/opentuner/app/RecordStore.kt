package org.opentuner.app

import android.util.AtomicFile
import android.util.Log
import uniffi.opentuner.SavedRecord
import java.io.DataInputStream
import java.io.DataOutputStream
import java.io.File
import java.io.IOException
import java.security.MessageDigest
import java.util.concurrent.Executors

/** The core's saved things, one file each. A write either happens whole or not at all. */
class RecordStore(private val folder: File) {
    private val disk = Executors.newSingleThreadExecutor()

    fun all(): List<SavedRecord> {
        folder.mkdirs()
        // An interrupted write leaves only its backup or its new file behind; AtomicFile sorts that out by the plain name.
        return folder.listFiles().orEmpty().map { it.name.substringBefore('.') }.distinct().mapNotNull { name ->
            try {
                DataInputStream(AtomicFile(File(folder, name)).openRead().buffered()).use {
                    SavedRecord(key = it.bytes().decodeToString(), text = it.bytes().decodeToString(), blob = it.bytes())
                }
            } catch (e: IOException) {
                Log.w("OpenTuner", "Left out a saved record that couldn't be read", e)
                null
            }
        }
    }

    fun save(record: SavedRecord) = background {
        val file = AtomicFile(place(record.key))
        val out = file.startWrite()
        try {
            DataOutputStream(out.buffered()).run {
                bytes(record.key.encodeToByteArray())
                bytes(record.text.encodeToByteArray())
                bytes(record.blob)
                flush()
            }
            file.finishWrite(out)
        } catch (e: IOException) {
            file.failWrite(out)
            throw e
        }
    }

    fun delete(key: String) = background { AtomicFile(place(key)).delete() }

    /** Runs in turn with the writes, so a later one is never overtaken. */
    fun background(job: () -> Unit) {
        disk.execute {
            try {
                job()
            } catch (e: IOException) {
                Log.e("OpenTuner", "Couldn't write to this device", e)
            }
        }
    }

    fun close() = disk.shutdown()

    private fun place(key: String) = File(folder, MessageDigest.getInstance("SHA-256").digest(key.encodeToByteArray()).joinToString("") { "%02x".format(it) })
    private fun DataInputStream.bytes() = ByteArray(readInt()).also(::readFully)
    private fun DataOutputStream.bytes(b: ByteArray) {
        writeInt(b.size)
        write(b)
    }
}
