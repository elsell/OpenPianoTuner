package org.openpianotuner.app

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import android.util.Log
import uniffi.openpianotuner.Request
import uniffi.openpianotuner.SavedRecord
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.security.GeneralSecurityException
import java.security.KeyStore
import java.util.concurrent.Executors
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** The one way out to a server. It keeps nothing, sends no cookies and follows no redirects. No status means that no answer came. */
class Server(private val answered: (id: ULong, status: UShort?, body: ByteArray) -> Unit) {
    private val line = Executors.newFixedThreadPool(2)

    fun ask(request: Request) {
        line.execute {
            try {
                val c = URL(request.url).openConnection() as HttpURLConnection
                c.requestMethod = request.method
                c.instanceFollowRedirects = false
                c.useCaches = false
                c.connectTimeout = 15_000
                c.readTimeout = 30_000
                request.headers.forEach(c::setRequestProperty)
                if (request.body.isNotEmpty()) {
                    c.doOutput = true
                    c.setFixedLengthStreamingMode(request.body.size)
                    c.outputStream.use { it.write(request.body) }
                }
                val status = c.responseCode
                val body = (if (status < 400) c.inputStream else c.errorStream)?.use { it.readBytes() } ?: ByteArray(0)
                answered(request.id, status.toUShort(), body)
            } catch (_: IOException) {
                answered(request.id, null, ByteArray(0))
            }
        }
    }
    fun close() = line.shutdownNow()
}

/** What only this device may know: locked with a key that never leaves the Keystore, and left out of backups. */
class Secrets(context: Context) {
    private val kept = context.getSharedPreferences(FILE, Context.MODE_PRIVATE)

    private fun key(): SecretKey {
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (store.getKey(KEY, null) as? SecretKey)?.let { return it }
        val how = KeyGenParameterSpec.Builder(KEY, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).build()
        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore").apply { init(how) }.generateKey()
    }

    fun all(): List<SavedRecord> = kept.all.mapNotNull { (name, value) ->
        try {
            val whole = Base64.decode(value as String, Base64.NO_WRAP)
            val cipher = Cipher.getInstance(WAY).apply { init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, whole, 0, 12)) }
            SavedRecord(key = name, text = cipher.doFinal(whole, 12, whole.size - 12).decodeToString(), blob = ByteArray(0))
        } catch (e: GeneralSecurityException) {
            Log.w("OpenPianoTuner", "Left out a secret that couldn't be read", e) // a restored phone has another key; signing in again helps
            null
        }
    }
    fun save(name: String, text: String) {
        try {
            val cipher = Cipher.getInstance(WAY).apply { init(Cipher.ENCRYPT_MODE, key()) }
            val whole = cipher.iv + cipher.doFinal(text.encodeToByteArray())
            kept.edit().putString(name, Base64.encodeToString(whole, Base64.NO_WRAP)).commit()
        } catch (e: GeneralSecurityException) {
            Log.e("OpenPianoTuner", "Couldn't keep a secret", e)
        }
    }
    fun delete(name: String) {
        kept.edit().remove(name).commit()
    }

    private companion object {
        const val FILE = "secrets"
        const val KEY = "secrets"
        const val WAY = "AES/GCM/NoPadding"
    }
}

/** Shows a page in the person's own browser, over the app where the browser can do that. */
fun signInPage(page: String): Intent =
    Intent(Intent.ACTION_VIEW, Uri.parse(page)).putExtras(Bundle().apply { putBinder("android.support.customtabs.extra.SESSION", null) })
