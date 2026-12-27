package org.openpianotuner.app

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.media.ExifInterface
import android.net.Uri
import androidx.core.content.FileProvider
import androidx.core.graphics.scale
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.IOException

/** The longest side in points, and the most bytes: with room to spare under what the core takes. */
private const val SIDE = 1600
private const val BYTES = 550_000

/** Where the camera app puts a new photo until it is shrunk and saved. */
fun Context.cameraFile(): File = File(File(cacheDir, "camera").apply { mkdirs() }, "photo.jpg")
fun Context.shared(file: File): Uri = FileProvider.getUriForFile(this, "$packageName.files", file)

/** A photo as the core takes it: small, turned the right way up, and written anew, so that nothing of where it was taken stays in it. */
fun Context.shrunk(photo: Uri): ByteArray? = try {
    val turn = contentResolver.openInputStream(photo)?.use { ExifInterface(it).turn() }
    val size = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    contentResolver.openInputStream(photo)?.use { BitmapFactory.decodeStream(it, null, size) }
    val rough = BitmapFactory.Options().apply { inSampleSize = sample(maxOf(size.outWidth, size.outHeight), SIDE) }
    val read = contentResolver.openInputStream(photo)?.use { BitmapFactory.decodeStream(it, null, rough) }
    read?.let { bitmap ->
        val turned = if (turn == null || turn.isIdentity) bitmap else Bitmap.createBitmap(bitmap, 0, 0, bitmap.width, bitmap.height, turn, true)
        jpeg(turned)
    }
} catch (_: IOException) {
    null
} catch (_: SecurityException) {
    null // the app it came from took it back
}

private fun jpeg(photo: Bitmap): ByteArray {
    var side = SIDE
    while (true) {
        val share = minOf(1f, side.toFloat() / maxOf(photo.width, photo.height))
        val small = if (share == 1f) photo else photo.scale(maxOf(1, (photo.width * share).toInt()), maxOf(1, (photo.height * share).toInt()))
        for (quality in intArrayOf(82, 70, 58, 46)) {
            val out = ByteArrayOutputStream()
            small.compress(Bitmap.CompressFormat.JPEG, quality, out)
            if (out.size() <= BYTES) return out.toByteArray()
        }
        side = side * 7 / 10
    }
}

/** How a camera held its picture. */
private fun ExifInterface.turn() = Matrix().apply {
    when (getAttributeInt(ExifInterface.TAG_ORIENTATION, ExifInterface.ORIENTATION_NORMAL)) {
        ExifInterface.ORIENTATION_FLIP_HORIZONTAL -> postScale(-1f, 1f)
        ExifInterface.ORIENTATION_ROTATE_180 -> postRotate(180f)
        ExifInterface.ORIENTATION_FLIP_VERTICAL -> postScale(1f, -1f)
        ExifInterface.ORIENTATION_TRANSPOSE -> { postRotate(90f); postScale(-1f, 1f) }
        ExifInterface.ORIENTATION_ROTATE_90 -> postRotate(90f)
        ExifInterface.ORIENTATION_TRANSVERSE -> { postRotate(-90f); postScale(-1f, 1f) }
        ExifInterface.ORIENTATION_ROTATE_270 -> postRotate(270f)
    }
}

/** Android reads a picture at a half, a quarter and so on of its size. This is the smallest that is still as large as wanted. */
private fun sample(side: Int, wanted: Int): Int {
    var by = 1
    while (side / (by * 2) >= wanted) by *= 2
    return by
}

/** Photos or sounds, a file each. They aren't read at the start, and stay out of the backup, which has room for little. */
open class SideFiles(context: Context, /** What the key of such a record begins with. */ private val key: String, folder: String, private val ending: String) {
    private val folder = File(context.filesDir, folder)

    fun has(key: String) = key.startsWith(this.key)
    fun write(key: String, file: ByteArray) {
        folder.mkdirs()
        // Written beside it first, so that nobody sees half of it.
        val new = File(folder, key.removePrefix(this.key) + ".new")
        new.writeBytes(file)
        if (!new.renameTo(place(key))) throw IOException(place(key).path)
    }
    fun read(key: String): ByteArray? = try { place(key).readBytes() } catch (_: IOException) { null }
    fun delete(key: String) { place(key).delete() }
    protected fun place(key: String) = File(folder, "${key.removePrefix(this.key)}.$ending")
}
class PhotoFiles(context: Context) : SideFiles(context, KEY, "images", "jpg") {
    /** Read just large enough for this many pixels. */
    fun open(id: String, side: Int): Bitmap? {
        val path = place(KEY + id).path
        val size = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeFile(path, size)
        return BitmapFactory.decodeFile(path, BitmapFactory.Options().apply { inSampleSize = sample(minOf(size.outWidth, size.outHeight), side) })
    }

    companion object {
        const val KEY = "image/"
    }
}
