package org.openpianotuner.app

import android.Manifest
import android.content.ActivityNotFoundException
import android.content.Intent
import android.content.pm.ApplicationInfo
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.compose.runtime.LaunchedEffect
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen
import org.openpianotuner.app.ui.Shell

class MainActivity : ComponentActivity() {
    private val model: AppModel by viewModels()
    private val askForMic = registerForActivityResult(ActivityResultContracts.RequestPermission()) { model.runner.micAnswered(it) }
    private val askToRemind = registerForActivityResult(ActivityResultContracts.RequestPermission()) { model.runner.mayRemind(it) }
    private val takePhoto = registerForActivityResult(ActivityResultContracts.TakePicture()) { if (it) model.runner.photos(listOf(shared(cameraFile()))) }
    private val pickPhotos = registerForActivityResult(ActivityResultContracts.PickMultipleVisualMedia()) { if (it.isNotEmpty()) model.runner.photos(it) }
    private val askForFile = registerForActivityResult(ActivityResultContracts.OpenDocument()) { model.runner.opened(it) }

    override fun onCreate(savedInstanceState: Bundle?) {
        // Before anything touches the model, which starts the core.
        if (savedInstanceState == null && reviewing && intent.getBooleanExtra("sample", false)) {
            val sample = assets.open("sample-piano.json").bufferedReader().use { it.readText() }
            val now = System.currentTimeMillis()
            val account = if (!intent.getBooleanExtra("signedIn", false)) emptyMap() else mapOf(
                "sync" to """{"v":1,"server":"tuning.example.com","library":"made-up","looked":$now,"inStep":$now}""",
                "sign-in" to """{"pass":"made-up"}""",
            )
            RecordStore(this).replace(sample, account)
        }
        // Android starts the activity anew when these change.
        if (savedInstanceState != null) model.runner.languages(resources.configuration.locales.tags())
        installSplashScreen().setKeepOnScreenCondition { !model.ready }
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            LaunchedEffect(Unit) { model.asks.collect(::answer) }
            if (intent.getBooleanExtra("blank", false)) androidx.compose.material3.Text("Blank") else Shell(model)
        }
        if (savedInstanceState == null) {
            cameBack(intent)
            openReminder(intent)
            review(intent)
        }
    }

    private var came = 0L
    private val all = HashMap<String, Int>()
    private fun tell() {
        synchronized(all) {
            val best = all.entries.sortedByDescending { it.value }
            for (e in best.filter { "openpianotuner" in it.key }.take(25) + best.filter { "openpianotuner" !in it.key }.take(70)) probe("stack ${e.value} ${e.key}")
            all.clear()
        }
    }
    private fun probe(text: String) { android.util.Log.i("probe", text) }
    override fun onStart() {
        if (came == 0L) {
            var from = 0L
            android.os.Looper.getMainLooper().setMessageLogging { line ->
                val now = System.nanoTime()
                if (line.startsWith(">")) from = now
                else if (now - from > 20_000_000 && now - came < 2_500_000_000) probe("busy ${(now - from) / 1_000_000} ms, ${(now - came) / 1_000_000} ms after coming: ${line.take(110)}")
            }
        }
        came = System.nanoTime()
        val main = android.os.Looper.getMainLooper().thread
        kotlin.concurrent.thread {
            val seen = HashMap<String, Int>()
            var looks = 0
            val until = System.nanoTime() + 1_500_000_000
            while (System.nanoTime() < until) {
                val stack = main.stackTrace
                if (stack.isNotEmpty() && stack[0].methodName != "nativePollOnce") {
                    looks++
                    stack.map { it.className.removePrefix("androidx.compose.") + "." + it.methodName }.toSet().forEach { seen[it] = (seen[it] ?: 0) + 1 }
                }
                Thread.sleep(4)
            }
            synchronized(all) { for ((k, v) in seen) all[k] = (all[k] ?: 0) + v; all["looks"] = (all["looks"] ?: 0) + looks }
        }
        super.onStart()
        val from = System.nanoTime()
        model.runner.start()
        probe("comes, the runner's start took ${(System.nanoTime() - from) / 1_000_000} ms")
    }

    override fun onStop() {
        if (!isChangingConfigurations) model.runner.stop()
        super.onStop()
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        cameBack(intent)
        openReminder(intent)
        review(intent)
    }
    private fun openReminder(intent: Intent) {
        intent.getStringExtra(OPENS)?.let(model::openAbout)
    }

    private fun answer(ask: Ask) = when (ask) {
        Ask.Microphone -> askForMic.launch(Manifest.permission.RECORD_AUDIO)
        Ask.Reminders -> if (Build.VERSION.SDK_INT >= 33) askToRemind.launch(Manifest.permission.POST_NOTIFICATIONS) else Unit
        Ask.Camera -> try {
            takePhoto.launch(shared(cameraFile()))
        } catch (_: ActivityNotFoundException) {
            // There is a camera, but no app for it.
            pickPhotos.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
        }
        Ask.Photos -> pickPhotos.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
        // Mail and chats call a JSON file many things, so any file can be picked. The core says when it is the wrong one.
        Ask.File -> try {
            askForFile.launch(arrayOf("*/*"))
        } catch (_: ActivityNotFoundException) {
            // no file browser
        }
        is Ask.Share -> startActivity(ask.intent)
        is Ask.Reach -> try {
            startActivity(ask.contact.intent())
        } catch (_: ActivityNotFoundException) {
            // A tablet may have no phone, and then there is nothing to open.
        }
        is Ask.SignIn -> try {
            startActivity(signInPage(ask.page))
            signingIn = true
        } catch (_: ActivityNotFoundException) {
            model.runner.cameBack("") // no browser
        }
    }

    /** The sign-in page is open. Coming back without an address from it means that the person closed it. */
    private var signingIn = false
    private fun cameBack(intent: Intent) {
        val address = intent.data ?: return
        signingIn = false
        model.runner.cameBack(address.toString())
    }

    override fun onResume() {
        super.onResume()
        if (signingIn) model.runner.cameBack("")
        signingIn = false
    }

    private val reviewing get() = applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE != 0

    /**
     * Debug builds can be told what to show, for looking at it: `--es screen settings --es theme dark --es language en-XA`. `--es act '{"do":"test.strike"}'` does
     * one thing, `--el pace 400` slows drawings, and `--ez sample true` on a fresh start puts a made-up piano in place of what was saved, with `--ez signedIn true` that of
     * someone who is signed in, without a connection.
     */
    private fun review(intent: Intent) {
        if (intent.hasExtra("tell")) return tell()
        if (reviewing) model.review(intent.getStringExtra("language"), intent.getStringExtra("screen"), intent.getStringExtra("theme"), intent.getStringExtra("act"), intent.getLongExtra("pace", 16))
    }

    companion object {
        /** A reminder was tapped: show the screen it is about. */
        const val OPENS = "opens"
    }
}
