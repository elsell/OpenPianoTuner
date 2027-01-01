package org.openpianotuner.app

import android.Manifest
import android.app.Application
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.Uri
import android.os.Handler
import android.os.HandlerThread
import android.os.LocaleList
import android.os.Looper
import android.os.Process
import android.os.SystemClock
import android.text.format.DateFormat
import android.webkit.MimeTypeMap
import androidx.core.content.ContextCompat
import androidx.core.content.FileProvider
import org.openpianotuner.app.generated.ActionCall
import org.openpianotuner.app.generated.DrawingName
import org.openpianotuner.app.generated.ScreenId
import uniffi.openpianotuner.Core
import uniffi.openpianotuner.Device
import uniffi.openpianotuner.Effect
import uniffi.openpianotuner.Cover
import uniffi.openpianotuner.Export
import uniffi.openpianotuner.Mic
import uniffi.openpianotuner.Question
import java.io.File
import java.util.EnumMap
import java.util.TimeZone

/** A finished drawing: the core's list of strokes (core/crates/app/src/ink.rs). */
class Picture(val drawing: DrawingName, val strokes: FloatArray, val words: List<String>)

/** Owns the core on a thread of its own. Sound and touches go in; state, pictures and effects come out on the main thread. */
class CoreRunner(private val app: Application, private val screen: Screen) {
    /** Always called on the main thread. */
    interface Screen {
        fun words(json: String)
        fun screens(json: String)
        fun state(json: String)
        fun picture(picture: Picture)
        fun open(screen: ScreenId)
        fun close()
        fun back()
        fun knock()
        fun stayAwake(on: Boolean)
        fun ask(ask: Ask)
        /** A dialog before something that can't be undone. */
        fun question(question: Question)
        /** New pictures of photos were saved. */
        fun photosKept()
    }

    private val thread = HandlerThread("core", Process.THREAD_PRIORITY_DISPLAY).apply { start() }
    private val work = Handler(thread.looper)
    private val main = Handler(Looper.getMainLooper())
    private val records = RecordStore(app)
    private val secrets = Secrets(app)
    private val server = Server { id, status, body -> work.post { core.answered(id, status, body) } }
    private val microphone = Microphone(app) { samples, rate -> work.post { core.hear(samples.bytes(), rate) } }
    private val speaker = Speaker { work.post { core.soundEnded() } }
    private lateinit var core: Core
    private val network = app.getSystemService(ConnectivityManager::class.java)
    /** Mobile data, or a hotspot: sounds and photos wait for a better line. */
    private val line = object : ConnectivityManager.NetworkCallback() {
        override fun onCapabilitiesChanged(which: Network, can: NetworkCapabilities) {
            val metered = !can.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_METERED)
            work.post { core.metered(metered) }
        }
    }

    private val drawingNames = DrawingName.entries.associateBy { it.word }
    private val screenIds = ScreenId.entries.associateBy { it.word }

    init {
        work.post {
            core = Core(
                Device(
                    // words-ok: the name of the app, the same in every language
                    app = "Open Piano Tuner " + app.packageManager.getPackageInfo(app.packageName, 0).versionName,
                    minutesFromUtc = TimeZone.getDefault().getOffset(System.currentTimeMillis()) / 60_000,
                    clock24Hours = DateFormat.is24HourFormat(app),
                    languages = app.resources.configuration.locales.tags(),
                    camera = app.packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY),
                )
            )
            core.restore(records.all() + secrets.all())
            network.registerDefaultNetworkCallback(line)
        }
    }

    // ---- 60 times a second, while the app is showing ----

    private var ticking = false // on the core's thread
    private var next = 0L
    /** Milliseconds between two ticks. Only a review on a slow emulator ever changes it. */
    @Volatile var pace = 16L
    private val beat = object : Runnable {
        override fun run() {
            if (!ticking) return
            tick()
            next = maxOf(next + pace, SystemClock.uptimeMillis())
            work.postAtTime(this, next)
        }
    }

    private var ticks = 0
    private var spent = 0L
    private var said = 0L
    private fun tick() {
        val from = System.nanoTime()
        val t = core.tick(System.currentTimeMillis().toDouble())
        ticks++
        spent += System.nanoTime() - from
        if (from - said > 1_000_000_000) {
            android.util.Log.i("probe", "ticks $ticks in ${(from - said) / 1_000_000} ms, ${spent / 1_000_000} ms at work")
            ticks = 0; spent = 0; said = from
        }
        val effects = t.effects.filterNot(::keep)
        if (t.words == null && t.screens == null && t.state == null && t.pictures.isEmpty() && effects.isEmpty()) return
        synchronized(mail) {
            t.words?.let { mail.words = it }
            t.screens?.let { mail.screens = it }
            t.state?.let(mail.states::add)
            for (p in t.pictures) drawingNames[p.drawing]?.let { mail.pictures[it] = Picture(it, p.strokes.floats(), p.words) }
            mail.effects += effects
            if (mail.sent) return
            mail.sent = true
        }
        main.post(deliver)
    }

    /** What waits for the main thread. When it is busy, newer pictures replace older ones instead of queueing up. */
    private class Mail {
        var words: String? = null
        var screens: String? = null
        val states = ArrayList<String>()
        val pictures = EnumMap<DrawingName, Picture>(DrawingName::class.java)
        val effects = ArrayList<Effect>()
        var sent = false
    }
    private val mail = Mail()
    private val deliver = Runnable {
        val words: String?
        val screens: String?
        val states: List<String>
        val pictures: List<Picture>
        val effects: List<Effect>
        synchronized(mail) {
            words = mail.words
            screens = mail.screens
            states = mail.states.toList()
            pictures = mail.pictures.values.toList()
            effects = mail.effects.toList()
            mail.words = null
            mail.screens = null
            mail.states.clear()
            mail.pictures.clear()
            mail.effects.clear()
            mail.sent = false
        }
        words?.let(screen::words)
        screens?.let(screen::screens)
        states.forEach(screen::state)
        pictures.forEach(screen::picture)
        effects.forEach(::perform)
    }

    // ---- what the core asks for ----

    /** Saving needs no screen, so it never waits for one. */
    private fun keep(effect: Effect): Boolean {
        when (effect) {
            is Effect.Save -> if (effect.record.key.startsWith(PhotoFiles.KEY)) records.savePhoto(effect.record) { main.post { screen.photosKept() } } else records.save(effect.record)
            is Effect.Load -> records.read(effect.key) { work.post { core.loaded(effect.key, it) } }
            is Effect.Delete -> records.delete(effect.key)
            is Effect.SaveSecret -> secrets.save(effect.key, effect.text)
            is Effect.DeleteSecret -> secrets.delete(effect.key)
            is Effect.Fetch -> server.ask(effect.request)
            is Effect.Remind -> records.background { Reminders.set(app, effect.all) }
            else -> return false
        }
        return true
    }

    private fun perform(effect: Effect) {
        when (effect) {
            is Effect.Save, is Effect.Delete, is Effect.Load, is Effect.SaveSecret, is Effect.DeleteSecret, is Effect.Fetch -> Unit
            is Effect.SignIn -> screen.ask(Ask.SignIn(effect.page))
            Effect.StartMic -> startMic()
            Effect.StopMic -> {
                resumeMic = false
                microphone.stop()
                tellMic(Mic.OFF)
            }
            is Effect.Play -> speaker.play(effect.samples.floats(), effect.rate.toInt())
            Effect.StopSound -> speaker.stop()
            Effect.Knock -> screen.knock()
            is Effect.Open -> screenIds[effect.screen]?.let(screen::open)
            Effect.Close -> screen.close()
            Effect.Back -> screen.back()
            is Effect.Reach -> screen.ask(Ask.Reach(effect.contact))
            is Effect.ShowTab -> screenIds[effect.screen]?.let(screen::open)
            is Effect.Share -> share(effect.files, effect.cover)
            Effect.AskToRemind -> if (Reminders.allowed(app)) mayRemind(true) else screen.ask(Ask.Reminders)
            is Effect.Remind -> Unit
            is Effect.TakePhoto -> screen.ask(if (effect.camera) Ask.Camera else Ask.Photos)
            Effect.PickFile -> screen.ask(Ask.File)
            is Effect.Ask -> screen.question(effect.question)
            is Effect.StayAwake -> screen.stayAwake(effect.on)
        }
    }

    private fun share(files: List<Export>, cover: Cover) {
        records.background {
            val folder = File(app.cacheDir, "share").apply { deleteRecursively(); mkdirs() }
            val uris = files.map {
                val made = File(folder, it.name.replace(Regex("[^\\p{L}\\p{N} ._-]"), "_")).apply { writeBytes(it.data) }
                FileProvider.getUriForFile(app, app.packageName + ".files", made)
            }
            val send = if (uris.isEmpty()) Intent(Intent.ACTION_SEND)
            else if (uris.size == 1) Intent(Intent.ACTION_SEND).putExtra(Intent.EXTRA_STREAM, uris[0])
            else Intent(Intent.ACTION_SEND_MULTIPLE).putParcelableArrayListExtra(Intent.EXTRA_STREAM, ArrayList(uris))
            val kinds = files.map { MimeTypeMap.getSingleton().getMimeTypeFromExtension(it.name.substringAfterLast('.')) ?: "application/octet-stream" }.distinct()
            send.setType(if (uris.isEmpty()) "text/plain" else kinds.singleOrNull() ?: "*/*").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            if (cover.text.isNotEmpty()) send.putExtra(Intent.EXTRA_TEXT, cover.text).putExtra(Intent.EXTRA_SUBJECT, cover.subject)
            if (cover.to.isNotEmpty()) send.putExtra(Intent.EXTRA_EMAIL, arrayOf(cover.to))
            main.post { screen.ask(Ask.Share(Intent.createChooser(send, null))) }
        }
    }

    fun mayRemind(yes: Boolean) {
        work.post { core.mayRemind(yes) }
    }

    // ---- photos ----

    /** Hands photos the person took or picked to the core, one by one. */
    fun photos(taken: List<Uri>) = records.background {
        for (photo in taken) {
            val jpeg = app.shrunk(photo)
            work.post { if (jpeg == null) core.noPhoto(false) else core.photo(jpeg) }
        }
        app.cameraFile().delete()
    }
    /** A saved picture. Not for the main thread. */
    fun openPhoto(id: String, pixels: Int): Bitmap? = records.photos.open(id, pixels)

    // ---- microphone, on the main thread ----

    private var resumeMic = false

    private fun startMic() {
        if (ContextCompat.checkSelfPermission(app, Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) {
            screen.ask(Ask.Microphone)
            return
        }
        tellMic(if (microphone.start()) Mic.ON else Mic.REFUSED)
    }

    fun micAnswered(yes: Boolean) = if (yes) startMic() else tellMic(Mic.REFUSED)

    /** The sign-in page came back to this address, or to none when the person closed it. */
    fun cameBack(address: String) {
        work.post { core.cameBack(address) }
    }

    /** The person picked this file, or none. */
    fun opened(file: Uri?) {
        if (file == null) return
        records.background {
            val data = runCatching { app.contentResolver.openInputStream(file)?.use { it.readBytes() } }.getOrNull() ?: ByteArray(0)
            work.post { core.opened(data) }
        }
    }

    private fun tellMic(mic: Mic) {
        work.post { core.mic(mic) }
    }

    // ---- the app ----

    fun start() {
        work.post {
            if (ticking) return@post
            ticking = true
            next = SystemClock.uptimeMillis()
            beat.run()
        }
        if (resumeMic) startMic()
        resumeMic = false
    }

    /** Nothing listens or plays while the app is out of sight. */
    fun stop() {
        resumeMic = microphone.isOn
        if (resumeMic) {
            microphone.stop()
            tellMic(Mic.OFF)
        }
        if (speaker.stop()) work.post { core.soundEnded() }
        work.post {
            tick() // so that nothing just asked for goes unsaved
            ticking = false
            work.removeCallbacks(beat) // or a quick return would run it beside a new one
        }
    }

    fun end() {
        microphone.stop()
        speaker.stop()
        work.post {
            network.unregisterNetworkCallback(line)
            core.close()
            records.close()
            server.close()
            thread.quitSafely()
        }
    }

    /** The languages the person asked the device for, the most wanted first. */
    fun languages(tags: List<String>) {
        work.post { core.languages(tags) }
    }

    fun act(action: ActionCall) = act(action.json)
    fun act(json: String) {
        work.post { core.act(json) }
    }

    fun refuseScreens() {
        work.post { core.refuseScreens() }
    }

    /** The room a drawing has, in points. None means it isn't showing. */
    fun place(drawing: DrawingName, width: Float, height: Float) {
        work.post { core.place(drawing.word, width, height) }
    }
}

fun LocaleList.tags(): List<String> = (0 until size()).map { get(it).toLanguageTag() }

/** The core passes lists of numbers as raw 32-bit floats, little-endian. */
private fun ByteArray.floats() = FloatArray(size / 4).also { java.nio.ByteBuffer.wrap(this).order(java.nio.ByteOrder.LITTLE_ENDIAN).asFloatBuffer().get(it) }
private fun FloatArray.bytes(): ByteArray = java.nio.ByteBuffer.allocate(size * 4).order(java.nio.ByteOrder.LITTLE_ENDIAN).also { it.asFloatBuffer().put(this) }.array()
