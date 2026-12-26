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

    /** Debug builds open straight on a screen, for looking at it: `--es screen settings --es theme dark`. `--el pace 400` slows drawings. */
    private fun review(intent: Intent) {
        if (applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE == 0) return
        model.review(intent.getStringExtra("screen"), intent.getStringExtra("theme"), intent.getLongExtra("pace", 16))
    }
}
