package org.openpianotuner.app.ui

import android.os.Build
import android.view.HapticFeedbackConstants
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.PredictiveBackHandler
import androidx.activity.enableEdgeToEdge
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBars
import androidx.compose.foundation.layout.union
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsBottomHeight
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.BottomSheetDefaults
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.ModalBottomSheetProperties
import androidx.compose.material3.Surface
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.adaptive.navigationsuite.NavigationSuiteDefaults
import androidx.compose.material3.adaptive.navigationsuite.NavigationSuiteItem
import androidx.compose.material3.adaptive.navigationsuite.NavigationSuiteScaffold
import androidx.compose.material3.adaptive.navigationsuite.NavigationSuiteType
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt
import kotlinx.coroutines.CancellationException
import org.openpianotuner.app.AppModel
import uniffi.openpianotuner.Question
import org.openpianotuner.app.R
import org.openpianotuner.app.generated.ActionCall
import org.openpianotuner.app.generated.ActionName
import org.openpianotuner.app.generated.AppText
import org.openpianotuner.app.generated.IconName
import org.openpianotuner.app.generated.LocalPalette
import org.openpianotuner.app.generated.Radius
import org.openpianotuner.app.generated.Screen
import org.openpianotuner.app.generated.ScreenId
import org.openpianotuner.app.generated.ScreenLayout
import org.openpianotuner.app.generated.ScreenNode
import org.openpianotuner.app.generated.ScreenOpening
import org.openpianotuner.app.generated.Space
import org.openpianotuner.app.generated.Touch
import org.openpianotuner.app.generated.TypeRole
import org.openpianotuner.app.generated.dp

fun opening(screen: ScreenId) = ActionCall(ActionName.AppOpen).with("screen", screen.word)

/** Android's own frame around the screens: tabs, bars and sheets. Which there are comes from the pack. */
@Composable
fun Shell(model: AppModel) {
    val dark = when (model.live.settingsTheme) {
        "light" -> false
        "dark" -> true
        else -> isSystemInDarkTheme()
    }
    val activity = LocalActivity.current as? ComponentActivity
    DisposableEffect(dark) {
        val clear = SystemBarStyle.auto(android.graphics.Color.TRANSPARENT, android.graphics.Color.TRANSPARENT) { dark }
        activity?.enableEdgeToEdge(clear, clear)
        onDispose {}
    }
    val view = LocalView.current
    var felt by remember { mutableIntStateOf(model.knocks) } // so that turning the device doesn't knock again
    LaunchedEffect(model.knocks) {
        if (model.knocks != felt) view.performHapticFeedback(if (Build.VERSION.SDK_INT >= 30) HapticFeedbackConstants.CONFIRM else HapticFeedbackConstants.VIRTUAL_KEY)
        felt = model.knocks
    }
    DisposableEffect(model.stayAwake) {
        view.keepScreenOn = model.stayAwake
        onDispose { view.keepScreenOn = false }
    }
    OpenPianoTunerTheme(dark) {
        CompositionLocalProvider(LocalLive provides model.live, LocalAct provides model::act, LocalStage provides model.stage, LocalAlbum provides model.album,
            LocalLayoutDirection provides if (model.live.rightToLeft) LayoutDirection.Rtl else LayoutDirection.Ltr, LocalRoom provides windowRoom()) {
            if (model.ready) {
                Tabs(model)
                val beside = LocalRoom.current.sideBySide || model.sheets.lastOrNull()?.let(model::isHalf) == true
                BesideSheet(model, open = beside && model.sheets.isNotEmpty())
                BottomSheet(model, open = !beside && model.sheets.isNotEmpty())
                model.question?.let { AskDialog(it, model::answer) }
            }
        }
    }
}

/** Asks before something that can't be undone, over an open sheet too. */
@Composable
private fun AskDialog(question: Question, answer: (Boolean) -> Unit) {
    val p = LocalPalette.current
    AlertDialog(
        onDismissRequest = { answer(false) },
        title = { Words(question.title, TypeRole.Title, p.text) },
        text = if (question.text.isEmpty()) null else ({ Words(question.text, TypeRole.Body, p.textSecondary) }),
        confirmButton = { TextButton({ answer(true) }) { Words(question.yes, TypeRole.Headline, if (question.destroys) p.off else p.accent) } },
        dismissButton = { TextButton({ answer(false) }) { Words(question.no, TypeRole.Headline, p.accent) } },
        containerColor = p.surface,
    )
}

@Composable
private fun Tabs(model: AppModel) {
    val p = LocalPalette.current
    val room = LocalRoom.current
    val area = model.area
    // Back goes home before it leaves the app, as elsewhere on Android. Out of an area it goes the way its own button does.
    val leaves = area.leave?.isVisible() ?: false
    BackHandler(model.sheets.isEmpty() && (model.pages.isNotEmpty() || model.tab != model.pack.start)) {
        when {
            model.pages.isNotEmpty() -> model.pages.removeLastOrNull()
            leaves -> area.leave?.let { model.act(it.action) }
            area.leave == null -> model.showTab(model.pack.start)
        }
    }
    val holder = rememberSaveableStateHolder()
    // A page that was closed begins at its top when it is opened for something else.
    val open = model.pages.toList()
    var before by remember { mutableStateOf(open) }
    LaunchedEffect(open) {
        for (page in before - open.toSet()) holder.removeState(page.word)
        before = open
    }
    val type = if (room.sideBySide) NavigationSuiteType.WideNavigationRailCollapsed else NavigationSuiteType.ShortNavigationBarCompact
    NavigationSuiteScaffold(
        navigationItems = {
            for (t in area.tabs) NavigationSuiteItem(
                selected = t.screen == model.tab,
                onClick = { model.showTab(t.screen) },
                icon = { Symbol(t.icon) },
                label = { OneLine(model.live.words(t.title), TypeRole.Label, if (t.screen == model.tab) p.text else p.textSecondary) },
                navigationSuiteType = type,
            )
        },
        navigationSuiteType = type,
        navigationSuiteColors = NavigationSuiteDefaults.colors(shortNavigationBarContainerColor = p.surface),
        navigationItemVerticalArrangement = if (room.short) Arrangement.Center else Arrangement.Top,
        containerColor = p.background,
        contentColor = p.text,
    ) {
        // The page in front. Those behind it are where they were when it goes.
        val shown = model.pages.lastOrNull() ?: model.tab
        holder.SaveableStateProvider(shown.word) {
            Page(model.pack.screen(shown), typing = model.sheets.isEmpty()) {
                if (model.pages.isNotEmpty()) BackButton(model.live.words(AppText.Back)) { model.pages.removeLastOrNull() }
                else area.leave?.takeIf { it.isVisible() }?.let { ToolButton(it) }
            }
        }
    }
}

@Composable
private fun BackButton(says: String, back: () -> Unit) = Tip(says) { IconButton(back) { Icon(painterResource(R.drawable.symbol_arrow_back), says) } }

// ---- a tab's screen ----

/** What the system keeps for itself. The keyboard isn't in it: see `aboveKeyboard`. */
private val bars @Composable get() = WindowInsets.systemBars.union(WindowInsets.displayCutout)

/** Ends above the keyboard, and `least` above the end of the window. What stands below this, like the tabs, counts towards it. */
@Composable
private fun Modifier.aboveKeyboard(least: Int = 0): Modifier {
    val window = LocalView.current
    var below by remember { mutableIntStateOf(0) }
    val lift = with(LocalDensity.current) { (maxOf(WindowInsets.ime.getBottom(this), least) - below).coerceAtLeast(0).toDp() }
    return onGloballyPositioned { below = (window.rootView.height - it.positionInWindow().y - it.size.height).roundToInt().coerceAtLeast(0) }.padding(bottom = lift)
}

/** Tall enough for the title and any line under it, however large the reader's text. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun barHeight(screen: Screen, least: Dp = Touch.least): Dp {
    val under = screen.subtitle != null && !LocalRoom.current.short
    val lines = with(LocalDensity.current) { TypeRole.Title.style.lineHeight.toDp() + if (under) TypeRole.Detail.style.lineHeight.toDp() else 0.dp }
    return maxOf(lines + Space.Xs.dp, least)
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun Page(screen: Screen, typing: Boolean, wayOut: @Composable () -> Unit) {
    val p = LocalPalette.current
    val short = LocalRoom.current.short
    val bar = screen.bar.filter { it.isVisible() }
    Column(Modifier.fillMaxSize().background(p.background).windowInsetsPadding(bars.only(WindowInsetsSides.Horizontal + WindowInsetsSides.Bottom))) {
        TopAppBar(
            title = { Heading(screen) },
            navigationIcon = wayOut,
            actions = { Tools(screen) },
            expandedHeight = barHeight(screen, if (short) Touch.least else TopAppBarDefaults.TopAppBarExpandedHeight),
            windowInsets = bars.only(WindowInsetsSides.Top),
            colors = TopAppBarDefaults.topAppBarColors(containerColor = p.background, titleContentColor = p.text, actionIconContentColor = p.textSecondary),
        )
        // An instrument, and what lies behind a sheet, stay as they are when the keyboard comes.
        Column(if (typing && screen.layout != ScreenLayout.Fixed) Modifier.weight(1f).aboveKeyboard() else Modifier.weight(1f)) {
            Row(Modifier.weight(1f).padding(bottom = if (bar.isEmpty()) Space.S.dp else 0.dp)) {
                Body(screen, Modifier.weight(1f))
                if (short && bar.isNotEmpty()) SideBar(bar, screen.hasKeys)
            }
            if (!short && bar.isNotEmpty()) ControlBar(bar, screen.hasKeys)
        }
    }
}

/** The arrows among an instrument's controls go down and up the keyboard, which has its low end on the left in every language. */
@Composable
private fun Controls(place: Place, hasKeys: Boolean, content: @Composable () -> Unit) =
    CompositionLocalProvider(LocalPlace provides place, LocalLayoutDirection provides if (hasKeys) LayoutDirection.Ltr else LocalLayoutDirection.current, content = content)
private val Screen.hasKeys get() = layout != ScreenLayout.Form

/** On a phone on its side there is width to spare and no height, so the controls stand where the right thumb is. */
@Composable
private fun SideBar(bar: List<ScreenNode>, hasKeys: Boolean) = Box(Modifier.fillMaxHeight().width(80.dp + Space.L.dp).padding(end = Space.L.dp)) {
    Controls(Place.Side, hasKeys) {
        Column(Modifier.fillMaxHeight(), verticalArrangement = Arrangement.spacedBy(Space.S.dp, Alignment.CenterVertically)) {
            for (n in bar) Node(n, Modifier.fillMaxWidth())
        }
    }
}

/** What the thumbs reach for: always at the bottom, and no wider than two hands. */
@Composable
private fun ControlBar(bar: List<ScreenNode>, hasKeys: Boolean) {
    Controls(Place.Bar, hasKeys) {
        Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
            Row(
                Modifier.widthIn(max = 640.dp).padding(horizontal = Space.L.dp, vertical = Space.S.dp),
                horizontalArrangement = Arrangement.spacedBy(Space.S.dp), verticalAlignment = Alignment.CenterVertically,
            ) {
                for (n in bar) Node(n, if (n is ScreenNode.Button && n.fill.holds()) Modifier.weight(1f) else Modifier)
            }
        }
    }
}

@Composable
private fun Heading(screen: Screen) {
    val p = LocalPalette.current
    val act = LocalAct.current
    val subtitle = screen.subtitle?.words().orEmpty()
    val opens = screen.titleOpens
    val oneLine = LocalRoom.current.short
    Row(
        if (opens == null) Modifier.semantics { heading() }
        else Modifier.clip(RoundedCornerShape(Radius.control)).clickable(role = Role.Button) { act(opening(opens)) }.padding(vertical = Space.Xs.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f, fill = false)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Words(screen.title.words(), TypeRole.Title, p.text, Modifier.weight(1f, fill = false), lines = 1)
                if (opens != null) Icon(painterResource(R.drawable.symbol_arrow_drop_down), null, tint = p.textSecondary)
                if (oneLine && subtitle.isNotEmpty()) Words(subtitle, TypeRole.Detail, p.textSecondary, Modifier.padding(start = Space.S.dp, end = Space.S.dp), lines = 1)
            }
            if (!oneLine && subtitle.isNotEmpty()) Words(subtitle, TypeRole.Detail, p.textSecondary, lines = 1)
        }
    }
}

/** The screen's own actions. On a narrow window the ones that don't fit go under one button. */
@Composable
private fun Tools(screen: Screen) {
    val shown = screen.toolbar.filter { it.isVisible() }
    val fit = if (LocalRoom.current.sideBySide || shown.size <= 3) shown.size else 2
    for (b in shown.take(fit)) ToolButton(b)
    if (fit == shown.size) return
    val act = LocalAct.current
    var open by remember { mutableStateOf(false) }
    Box {
        val more = LocalLive.current.words(AppText.More)
        Tip(more) { IconButton({ open = true }) { Symbol(IconName.More, says = more) } }
        DropdownMenu(open, { open = false }, containerColor = LocalPalette.current.surface) {
            for (b in shown.drop(fit)) DropdownMenuItem(
                text = { Words(b.title.words(), TypeRole.Body, LocalPalette.current.text) },
                onClick = {
                    open = false
                    act(b.action)
                },
                leadingIcon = b.icon?.let { { Symbol(it.icon()) } },
                enabled = b.enabled.holds(),
            )
        }
    }
}

@Composable
private fun Body(screen: Screen, modifier: Modifier) {
    when (screen.layout) {
        ScreenLayout.Fixed -> Fitted(screen.body, screenGap(), edge = Space.L.dp, modifier)
        ScreenLayout.Scroll, ScreenLayout.Form -> Column(modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) {
            if (screen.top.isNotEmpty()) Pinned(screen.top)
            Box(Modifier.weight(1f).fillMaxWidth().verticalScroll(rememberScrollState()), contentAlignment = Alignment.TopCenter) {
                Column(Modifier.widthIn(max = 640.dp)) {
                    if (screen.top.isNotEmpty()) Spacer(Modifier.height(Space.M.dp))
                    Stack(if (screen.layout == ScreenLayout.Form) Space.L.dp else Space.M.dp, Modifier.padding(start = Space.L.dp, end = Space.L.dp, bottom = Space.Xl.dp)) { Nodes(screen.body) }
                    Spacer(Modifier.windowInsetsBottomHeight(WindowInsets.navigationBars))
                }
            }
        }
    }
}

/** What stays in sight while the page scrolls under it. */
@Composable
private fun Pinned(nodes: List<ScreenNode>) {
    CompositionLocalProvider(LocalPlace provides Place.Panel) {
        Surface(Modifier.widthIn(max = 640.dp).padding(start = Space.L.dp, end = Space.L.dp, bottom = Space.S.dp), shape = RoundedCornerShape(Radius.panel), color = LocalPalette.current.surface) {
            Stack(Space.S.dp, Modifier.padding(Space.M.dp)) { Nodes(nodes) }
        }
    }
    HorizontalDivider(color = LocalPalette.current.line)
}

// ---- screens that open over a tab ----

private fun AppModel.isHalf(sheet: ScreenId) = pack.screen(sheet).opensAs == ScreenOpening.HalfSheet

/** On a phone: Android's bottom sheet. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun BottomSheet(model: AppModel, open: Boolean) {
    val p = LocalPalette.current
    val state = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    // there from the start when the window is made anew, so that a dialog stays over it
    var there by remember { mutableStateOf(open) }
    LaunchedEffect(open) {
        // One that was on its way out, and is needed again, comes back.
        if (open) { if (there) state.show() else there = true }
        else {
            if (there) state.hide()
            there = false
        }
    }
    if (!there) return
    ModalBottomSheet(
        onDismissRequest = model::closeSheets,
        sheetState = state,
        containerColor = p.background,
        contentColor = p.text,
        dragHandle = { Box(Modifier.padding(vertical = Space.M.dp).size(32.dp, 4.dp).background(p.textMuted, CircleShape)) },
        properties = ModalBottomSheetProperties(shouldDismissOnBackPress = model.sheets.size < 2),
        contentWindowInsets = { BottomSheetDefaults.modalWindowInsets.only(WindowInsetsSides.Top) },
    ) {
        BackHandler(model.sheets.size > 1) { model.back() }
        Box(Modifier.fillMaxHeight(0.94f)) { SheetPages(model, open, WindowInsets(0)) }
    }
}

/**
 * Beside the instrument, which stays in sight: any sheet down the side of a wide or short window, and a half sheet over the lower
 * half of a phone held upright. Next to a half sheet the instrument can even be used.
 */
@Composable
private fun BesideSheet(model: AppModel, open: Boolean) {
    val out = outward()
    val side = LocalRoom.current.sideBySide
    var pulled by remember { mutableFloatStateOf(0f) }
    PredictiveBackHandler(open) { moves ->
        try {
            moves.collect { pulled = if (model.sheets.size == 1) it.progress else 0f }
            model.back()
        } catch (e: CancellationException) {
            throw e
        } finally {
            pulled = 0f
        }
    }
    Box(Modifier.fillMaxSize()) {
        AnimatedVisibility(open && model.sheets.any { !model.isHalf(it) }, enter = fadeIn(), exit = fadeOut()) {
            Box(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.scrim.copy(alpha = 0.32f)).clickable(remember { MutableInteractionSource() }, null, onClickLabel = model.live.words(AppText.Close)) { model.closeSheets() })
        }
        AnimatedVisibility(
            open, Modifier.align(if (side) Alignment.CenterEnd else Alignment.BottomCenter),
            enter = if (side) slideInHorizontally { it * out } else slideInVertically { it },
            exit = if (side) slideOutHorizontally { it * out } else slideOutVertically { it },
        ) {
            Surface(
                (if (side) Modifier.fillMaxHeight().widthIn(max = 360.dp) else Modifier.fillMaxHeight(0.5f))
                    .graphicsLayer { if (side) translationX = size.width * 0.12f * pulled * out else translationY = size.height * 0.12f * pulled },
                shape = RoundedCornerShape(topStart = Radius.panel, topEnd = if (side) 0.dp else Radius.panel, bottomStart = if (side) Radius.panel else 0.dp),
                color = LocalPalette.current.background, shadowElevation = 8.dp, border = BorderStroke(1.dp, LocalPalette.current.line),
            ) {
                Box(Modifier.windowInsetsPadding(bars.only(WindowInsetsSides.End)).padding(top = if (side) 0.dp else Space.S.dp)) {
                    SheetPages(model, open, if (side) bars.only(WindowInsetsSides.Top) else WindowInsets(0))
                }
            }
        }
    }
}

/** Which way the end of a line is: 1 to the right, -1 to the left. */
@Composable
private fun outward() = if (LocalLayoutDirection.current == LayoutDirection.Rtl) -1 else 1

/** The open screens, one sliding over another. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SheetPages(model: AppModel, open: Boolean, insets: WindowInsets) {
    // While the sheet is on its way out its last screen stays, though the list is empty or already holds another sheet's.
    var last by remember { mutableStateOf(1 to model.sheets.lastOrNull()) }
    if (open) model.sheets.lastOrNull()?.let { last = model.sheets.size to it }
    val p = LocalPalette.current
    val out = outward()
    AnimatedContent(
        last,
        transitionSpec = {
            val way = if (targetState.first >= initialState.first) out else -out
            (slideInHorizontally { it / 4 * way } + fadeIn()) togetherWith (slideOutHorizontally { -it / 4 * way } + fadeOut())
        },
        label = "sheet",
    ) { (depth, id) ->
        if (id == null) return@AnimatedContent
        val screen = model.pack.screen(id)
        Column(Modifier.fillMaxSize()) {
            TopAppBar(
                title = { Heading(screen) },
                navigationIcon = {
                    if (depth > 1) BackButton(model.live.words(AppText.Back), model::back)
                },
                actions = {
                    Tools(screen)
                    val close = model.live.words(AppText.Close)
                    Tip(close) { IconButton(model::closeSheets) { Icon(painterResource(R.drawable.symbol_close), close) } }
                },
                expandedHeight = barHeight(screen),
                windowInsets = insets,
                colors = TopAppBarDefaults.topAppBarColors(containerColor = p.background, titleContentColor = p.text, navigationIconContentColor = p.textSecondary, actionIconContentColor = p.textSecondary),
            )
            val bar = screen.bar.filter { it.isVisible() }
            val rest = if (bar.isEmpty()) 0 else WindowInsets.navigationBars.getBottom(LocalDensity.current)
            Column(Modifier.weight(1f).aboveKeyboard(rest)) {
                Body(screen, Modifier.weight(1f))
                if (bar.isNotEmpty()) ControlBar(bar, screen.hasKeys)
            }
        }
    }
}
