package org.opentuner.app.ui

import android.graphics.Color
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
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsBottomHeight
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.ModalBottomSheetProperties
import androidx.compose.material3.Surface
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
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.CancellationException
import org.opentuner.app.AppModel
import org.opentuner.app.R
import org.opentuner.app.generated.ActionCall
import org.opentuner.app.generated.ActionName
import org.opentuner.app.generated.IconName
import org.opentuner.app.generated.LocalPalette
import org.opentuner.app.generated.Radius
import org.opentuner.app.generated.Screen
import org.opentuner.app.generated.ScreenId
import org.opentuner.app.generated.ScreenLayout
import org.opentuner.app.generated.ScreenNode
import org.opentuner.app.generated.Space
import org.opentuner.app.generated.TypeRole
import org.opentuner.app.generated.dp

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
        val clear = SystemBarStyle.auto(Color.TRANSPARENT, Color.TRANSPARENT) { dark }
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
    OpenTunerTheme(dark) {
        CompositionLocalProvider(LocalLive provides model.live, LocalAct provides model::act, LocalStage provides model.stage, LocalRoom provides windowRoom()) {
            if (model.ready) {
                Tabs(model)
                if (LocalRoom.current.wide) SideSheet(model) else BottomSheet(model)
            }
        }
    }
}

@Composable
private fun Tabs(model: AppModel) {
    val p = LocalPalette.current
    val room = LocalRoom.current
    val type = if (room.sideBySide) NavigationSuiteType.WideNavigationRailCollapsed else NavigationSuiteType.ShortNavigationBarCompact
    NavigationSuiteScaffold(
        navigationItems = {
            for (t in model.pack.tabs) NavigationSuiteItem(
                selected = t.screen == model.tab,
                onClick = { model.showTab(t.screen) },
                icon = { Symbol(t.icon) },
                label = { OneLine(t.title, TypeRole.Label, if (t.screen == model.tab) p.text else p.textSecondary) },
                navigationSuiteType = type,
            )
        },
        navigationSuiteType = type,
        navigationSuiteColors = NavigationSuiteDefaults.colors(shortNavigationBarContainerColor = p.surface),
        navigationItemVerticalArrangement = if (room.short) Arrangement.Center else Arrangement.Top,
        containerColor = p.background,
        contentColor = p.text,
    ) {
        key(model.tab) { Page(model.pack.screen(model.tab)) }
    }
}

// ---- a tab's screen ----

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun Page(screen: Screen) {
    val p = LocalPalette.current
    Column(Modifier.fillMaxSize().background(p.background).windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal + WindowInsetsSides.Bottom))) {
        TopAppBar(
            title = { Heading(screen) },
            actions = { Tools(screen) },
            expandedHeight = if (LocalRoom.current.short) 52.dp else TopAppBarDefaults.TopAppBarExpandedHeight,
            windowInsets = WindowInsets.safeDrawing.only(WindowInsetsSides.Top),
            colors = TopAppBarDefaults.topAppBarColors(containerColor = p.background, titleContentColor = p.text, actionIconContentColor = p.textSecondary),
        )
        Body(screen, Modifier.weight(1f))
        val bar = screen.bar.filter { it.isVisible() }
        if (bar.isNotEmpty()) ControlBar(bar)
    }
}

/** What the thumbs reach for: always at the bottom, and no wider than two hands. */
@Composable
private fun ControlBar(bar: List<ScreenNode>) {
    val short = LocalRoom.current.short
    CompositionLocalProvider(LocalPlace provides Place.Bar) {
        Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
            Row(
                Modifier.widthIn(max = 640.dp).padding(horizontal = Space.L.dp, vertical = if (short) Space.Xs.dp else Space.S.dp),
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
    Row(
        if (opens == null) Modifier.semantics { heading() }
        else Modifier.clip(RoundedCornerShape(Radius.control)).clickable(role = Role.Button) { act(opening(opens)) }.padding(vertical = Space.Xs.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f, fill = false)) {
            Words(screen.title.words(), TypeRole.Title, p.text, lines = 1)
            if (subtitle.isNotEmpty()) Words(subtitle, TypeRole.Detail, p.textSecondary, lines = 1)
        }
        if (opens != null) Icon(painterResource(R.drawable.symbol_arrow_drop_down), null, tint = p.textSecondary)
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
        val more = stringResource(R.string.more)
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
    val edge = Modifier.padding(horizontal = Space.L.dp)
    when (screen.layout) {
        // Fits the window. Only when the least it needs is more than there is, as with very large text, does it scroll.
        ScreenLayout.Fixed -> BoxWithConstraints(modifier.fillMaxWidth()) {
            Stack(screenGap(), Modifier.verticalScroll(rememberScrollState()).heightIn(min = maxHeight).height(IntrinsicSize.Min).then(edge)) { Nodes(screen.body) }
        }
        ScreenLayout.Scroll, ScreenLayout.Form -> Box(modifier.fillMaxWidth().imePadding().verticalScroll(rememberScrollState()), contentAlignment = Alignment.TopCenter) {
            Column(Modifier.widthIn(max = 640.dp)) {
                Stack(if (screen.layout == ScreenLayout.Form) Space.L.dp else Space.M.dp, edge.padding(bottom = Space.Xl.dp)) { Nodes(screen.body) }
                Spacer(Modifier.windowInsetsBottomHeight(WindowInsets.navigationBars))
            }
        }
    }
}

// ---- screens that open over a tab ----

/** On a phone: Android's bottom sheet. It opens half way, so the instrument stays in sight behind it. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun BottomSheet(model: AppModel) {
    val state = rememberModalBottomSheetState()
    var there by remember { mutableStateOf(false) }
    val wanted = model.sheets.isNotEmpty()
    LaunchedEffect(wanted) {
        if (wanted) there = true
        else {
            if (there) state.hide()
            there = false
        }
    }
    if (!there) return
    ModalBottomSheet(
        onDismissRequest = model::closeSheets,
        sheetState = state,
        containerColor = LocalPalette.current.background,
        contentColor = LocalPalette.current.text,
        properties = ModalBottomSheetProperties(shouldDismissOnBackPress = model.sheets.size < 2),
        contentWindowInsets = { WindowInsets(0) },
    ) {
        BackHandler(model.sheets.size > 1) { model.back() }
        SheetPages(model, WindowInsets(0))
    }
}

/** On a tablet: a panel down the side, with the instrument still in sight beside it. */
@Composable
private fun SideSheet(model: AppModel) {
    val wanted = model.sheets.isNotEmpty()
    var pulled by remember { mutableFloatStateOf(0f) }
    PredictiveBackHandler(wanted) { moves ->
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
        AnimatedVisibility(wanted, enter = fadeIn(), exit = fadeOut()) {
            Box(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.scrim.copy(alpha = 0.32f)).clickable(remember { MutableInteractionSource() }, null, onClickLabel = stringResource(R.string.close)) { model.closeSheets() })
        }
        AnimatedVisibility(wanted, Modifier.align(Alignment.CenterEnd), enter = slideInHorizontally { it }, exit = slideOutHorizontally { it }) {
            Surface(
                Modifier.fillMaxHeight().widthIn(max = 440.dp).graphicsLayer { translationX = size.width * 0.12f * pulled },
                shape = RoundedCornerShape(topStart = Radius.panel, bottomStart = Radius.panel), color = LocalPalette.current.background, shadowElevation = 8.dp,
            ) { SheetPages(model, WindowInsets.safeDrawing.only(WindowInsetsSides.Top + WindowInsetsSides.End)) }
        }
    }
}

/** The open screens, one sliding over another. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SheetPages(model: AppModel, insets: WindowInsets) {
    // While the sheet is on its way out there is nothing left in the list, so the last one stays until it is gone.
    var last by remember { mutableStateOf(1 to model.sheets.lastOrNull()) }
    model.sheets.lastOrNull()?.let { last = model.sheets.size to it }
    val p = LocalPalette.current
    AnimatedContent(
        last,
        transitionSpec = {
            val way = if (targetState.first >= initialState.first) 1 else -1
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
                    if (depth > 1) {
                        val back = stringResource(R.string.back)
                        Tip(back) { IconButton(model::back) { Icon(painterResource(R.drawable.symbol_arrow_back), back) } }
                    }
                },
                actions = {
                    Tools(screen)
                    val close = stringResource(R.string.close)
                    Tip(close) { IconButton(model::closeSheets) { Icon(painterResource(R.drawable.symbol_close), close) } }
                },
                windowInsets = insets,
                colors = TopAppBarDefaults.topAppBarColors(containerColor = p.background, titleContentColor = p.text, navigationIconContentColor = p.textSecondary, actionIconContentColor = p.textSecondary),
            )
            Body(screen, Modifier.weight(1f))
        }
    }
}
