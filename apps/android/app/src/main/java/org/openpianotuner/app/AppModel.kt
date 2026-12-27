package org.openpianotuner.app

import android.app.Application
import android.content.Intent
import android.util.Log
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.receiveAsFlow
import org.openpianotuner.app.generated.ActionCall
import org.openpianotuner.app.generated.ActionName
import org.openpianotuner.app.generated.LiveState
import org.openpianotuner.app.generated.Pack
import org.openpianotuner.app.generated.ScreenId
import org.openpianotuner.app.generated.ScreenOpening
import org.openpianotuner.app.ui.Album
import org.openpianotuner.app.ui.Stage
import org.openpianotuner.app.ui.opening
import uniffi.openpianotuner.Contact
import uniffi.openpianotuner.Question

/** Something only the activity can ask Android for. */
sealed interface Ask {
    data object Microphone : Ask
    data object Camera : Ask
    /** Whether the app may show notifications. */
    data object Reminders : Ask
    /** Pick some of the photos on the device. */
    data object Photos : Ask
    data class Share(val intent: Intent) : Ask
    data object File : Ask
    data class SignIn(val page: String) : Ask
    data class Reach(val contact: Contact) : Ask
}

/** What is on screen, and the core behind it. Outlives rotation. */
class AppModel(app: Application) : AndroidViewModel(app) {
    /** The screens this app came with, and the ones that count now. */
    private val own = Pack.from(app.assets.open("screens.json").bufferedReader().use { it.readText() })
    var pack by mutableStateOf(own)
        private set
    val live = LiveState()
    var ready by mutableStateOf(false)
        private set
    var tab by mutableStateOf(pack.start)
        private set
    /** Screens opened from the tab that stand in its own place, the newest last. */
    val pages = mutableStateListOf<ScreenId>()
    /** Screens open over the tab, the newest last. */
    val sheets = mutableStateListOf<ScreenId>()
    var stayAwake by mutableStateOf(false)
        private set
    /** Goes up each time a key settles; the shell answers with a knock. */
    var knocks by mutableIntStateOf(0)
        private set

    /** What the core asks now, in a dialog. */
    var question by mutableStateOf<Question?>(null)
        private set

    /** Goes up each time photos were written to the disk. */
    private var kept by mutableIntStateOf(0)

    private val asking = Channel<Ask>(Channel.BUFFERED)
    val asks = asking.receiveAsFlow()

    val stage = Stage()
    val runner: CoreRunner = CoreRunner(app, object : CoreRunner.Screen {
        override fun words(json: String) = live.speak(json)
        override fun screens(json: String) {
            try {
                pack = own.with(json)
            } catch (e: RuntimeException) { // every way a screen can be written wrong
                Log.e("OpenPianoTuner", "The core sent screens this app can't show", e)
                refuseScreens()
            }
        }
        override fun state(json: String) {
            live.apply(json)
            ready = true
        }
        override fun picture(picture: Picture) = stage.show(picture)
        override fun open(screen: ScreenId) = this@AppModel.open(screen)
        override fun close() = sheets.clear()
        override fun back() { sheets.removeLastOrNull() ?: pages.removeLastOrNull() }
        override fun knock() { knocks++ }
        override fun stayAwake(on: Boolean) { stayAwake = on }
        override fun ask(ask: Ask) { asking.trySend(ask) }
        override fun question(question: Question) { this@AppModel.question = question }
        override fun photosKept() { kept++ }
    })
    /** The pictures of photos, which stay on the disk until one is looked at. */
    val album: Album = object : Album {
        override val kept get() = this@AppModel.kept
        override fun open(id: String, pixels: Int) = runner.openPhoto(id, pixels)
    }
    init {
        stage.placed = runner::place
    }

    fun act(action: ActionCall) = runner.act(action)
    /** Any way out of the dialog but its own button is a no. */
    fun answer(yes: Boolean) {
        if (question == null) return
        question = null
        act(ActionCall(ActionName.AppAnswer).with("yes", yes))
    }
    private fun refuseScreens() = runner.refuseScreens()

    /** The part of the app that the tab is in: its tabs, and the way out of it. */
    val area get() = pack.area(tab)

    fun showTab(screen: ScreenId) {
        pages.clear()
        if (screen == tab) return
        tab = screen
        act(ActionCall(ActionName.AppTab).with("tab", screen.word))
    }

    /** One step back out of the open screens. */
    fun back() {
        sheets.removeLastOrNull()
        if (sheets.isEmpty()) act(ActionCall(ActionName.AppClose))
    }

    fun closeSheets() {
        sheets.clear()
        act(ActionCall(ActionName.AppClose))
    }

    private fun open(screen: ScreenId) {
        when (pack.screen(screen).opensAs) {
            ScreenOpening.Tab -> {
                sheets.clear()
                pages.clear()
                tab = screen
            }
            ScreenOpening.Page, ScreenOpening.Sheet, ScreenOpening.HalfSheet -> {
                // Over an area that one leaves again, the tuning, a page is a sheet too, so that what it was opened from stays.
                if (pack.screen(screen).opensAs == ScreenOpening.Page && sheets.isEmpty() && area.leave == null) return push(pages, screen)
                // The screen behind a half sheet can be touched, and what is opened there takes the half sheet's place.
                if (sheets.lastOrNull()?.let { pack.screen(it).opensAs } == ScreenOpening.HalfSheet) sheets.clear()
                // One that is open further back comes to the front, and those over it go.
                push(sheets, screen)
            }
        }
    }
    private fun push(open: MutableList<ScreenId>, screen: ScreenId) {
        val at = open.indexOf(screen)
        if (at >= 0) open.subList(at + 1, open.size).clear() else open.add(screen)
    }

    /** What a tapped reminder is about. */
    fun openAbout(screen: String) = act(ActionCall(ActionName.AppOpen).with("screen", screen))

    fun review(language: String?, screen: String?, theme: String?, action: String?, pace: Long) {
        language?.let { runner.languages(listOf(it)) }
        runner.pace = pace
        theme?.let { act(ActionCall(ActionName.SettingsSetTheme).with("value", it)) }
        ScreenId.entries.firstOrNull { it.word == screen }?.let {
            sheets.clear()
            if (pack.screen(it).opensAs == ScreenOpening.Tab) showTab(it) else act(opening(it))
        }
        action?.let(runner::act)
    }

    override fun onCleared() = runner.end()
}
