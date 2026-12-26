package org.opentuner.app

import android.Manifest
import android.content.Intent
import android.content.pm.ApplicationInfo
import android.os.Bundle
import androidx.activity.ComponentActivity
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

    override fun onCreate(savedInstanceState: Bundle?) {
        // Before anything touches the model, which starts the core.
        if (savedInstanceState == null && reviewing && intent.getBooleanExtra("sample", false)) {
            RecordStore(this).replace(assets.open("sample-piano.json").bufferedReader().use { it.readText() })
        }
        installSplashScreen().setKeepOnScreenCondition { !model.ready }
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            LaunchedEffect(Unit) { model.asks.collect(::answer) }
            Shell(model)
        }
        if (savedInstanceState == null) review(intent)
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
        review(intent)
    }

    private fun answer(ask: Ask) = when (ask) {
        Ask.Microphone -> askForMic.launch(Manifest.permission.RECORD_AUDIO)
        is Ask.Share -> startActivity(ask.intent)
    }

    private val reviewing get() = applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE != 0

    /**
     * Debug builds can be told what to show, for looking at it: `--es screen settings --es theme dark`. `--es act '{"do":"test.strike"}'` does
     * one thing, `--el pace 400` slows drawings, and `--ez sample true` on a fresh start puts a made-up piano in place of what was saved.
     */
    private fun review(intent: Intent) {
        if (reviewing) model.review(intent.getStringExtra("screen"), intent.getStringExtra("theme"), intent.getStringExtra("act"), intent.getLongExtra("pace", 16))
    }
}
