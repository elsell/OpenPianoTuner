package org.opentuner.app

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
import org.opentuner.app.ui.Shell

class MainActivity : ComponentActivity() {
    private val model: AppModel by viewModels()
    private val askForMic = registerForActivityResult(ActivityResultContracts.RequestPermission()) { model.runner.micAnswered(it) }
    private val askToRemind = registerForActivityResult(ActivityResultContracts.RequestPermission()) { model.runner.mayRemind(it) }
    private val takePhoto = registerForActivityResult(ActivityResultContracts.TakePicture()) { if (it) model.runner.photos(listOf(shared(cameraFile()))) }
    private val pickPhotos = registerForActivityResult(ActivityResultContracts.PickMultipleVisualMedia()) { if (it.isNotEmpty()) model.runner.photos(it) }
    private val askForFile = registerForActivityResult(ActivityResultContracts.OpenDocument()) { model.runner.opened(it) }

    override fun onCreate(savedInstanceState: Bundle?) {
        // Before anything touches the model, which starts the core.
        val samples = if (savedInstanceState == null && reviewing) intent.getStringExtra("sample") else null
        if (samples != null) {
            val sample = samples.split(',').map { name -> assets.open("sample-$name.json").bufferedReader().use { it.readText() } }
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
            Shell(model)
        }
        if (savedInstanceState == null) {
            cameBack(intent)
            openReminder(intent)
            review(intent)
        }
    }

    override fun onStart() {
        super.onStart()
        model.runner.start()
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
     * one thing, `--el pace 400` slows drawings, and `--es sample piano` on a fresh start puts a made-up piano in place of what was saved (`owner`: what its owner has,
     * `piano,shared`: with what came back from them), and `--ez signedIn true` someone who is signed in, without a connection.
     */
    private fun review(intent: Intent) {
        if (reviewing) model.review(intent.getStringExtra("language"), intent.getStringExtra("screen"), intent.getStringExtra("theme"), intent.getStringExtra("act"), intent.getLongExtra("pace", 16))
    }

    companion object {
        /** A reminder was tapped: show the screen it is about. */
        const val OPENS = "opens"
    }
}
