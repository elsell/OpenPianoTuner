package org.opentuner.app

import android.content.Context
import android.util.AtomicFile
import android.util.Base64
import android.util.Log
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import uniffi.opentuner.SavedRecord
import java.io.DataInputStream
import java.io.DataOutputStream
import java.io.File
import java.io.IOException
import java.security.MessageDigest
import java.util.concurrent.Executors

/** The core's saved things, one file each. A write either happens whole or not at all. */
class RecordStore(context: Context) {
    private val folder = File(context.filesDir, "records")
    val photos = PhotoFiles(context)
    /** The sound of strikes and recordings, as FLAC. */
    private val sounds = SideFiles(context, "sound/", "sounds", "flac")
    private fun files(key: String): SideFiles? = listOf(photos, sounds).find { it.has(key) }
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

    fun save(record: SavedRecord) = background { write(record) }
    /** Saves the picture of a photo, and says when it can be looked at. */
    fun savePhoto(record: SavedRecord, done: () -> Unit) = background {
        write(record)
        done()
    }
    /** Reads a photo or a sound. */
    fun read(key: String, done: (ByteArray?) -> Unit) = background { done(files(key)?.read(key)) }

    /** The review's made-up piano, in place of everything saved. Written before it returns, because the core reads it next. */
    fun replace(samples: List<String>, more: Map<String, String>) {
        folder.deleteRecursively()
        for (r in samples.flatMap { Json.parseToJsonElement(it).jsonArray }.map { it.jsonObject }) {
            val key = r.getValue("key").jsonPrimitive.content
            r["jpeg"]?.let { photos.write(key, Base64.decode(it.jsonPrimitive.content, Base64.DEFAULT)) }
                ?: write(SavedRecord(key = key, text = r["text"]?.jsonPrimitive?.content.orEmpty(), blob = r["sound"]?.let { Base64.decode(it.jsonPrimitive.content, Base64.DEFAULT) } ?: ByteArray(0)))
        }
        for ((key, text) in more) write(SavedRecord(key, text, ByteArray(0)))
    }

    private fun write(record: SavedRecord) {
        files(record.key)?.let { return it.write(record.key, record.blob) }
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

    fun delete(key: String) = background { files(key)?.delete(key) ?: AtomicFile(place(key)).delete() }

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
