package org.openpianotuner.app.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.calculateCentroid
import androidx.compose.foundation.gestures.calculatePan
import androidx.compose.foundation.gestures.calculateZoom
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.interaction.DragInteraction
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.PageSize
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChanged
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import org.openpianotuner.app.generated.AppText
import org.openpianotuner.app.generated.IconName
import org.openpianotuner.app.generated.LocalPalette
import org.openpianotuner.app.generated.ScreenNode
import org.openpianotuner.app.generated.Space
import org.openpianotuner.app.generated.TypeRole
import org.openpianotuner.app.generated.dp

/** The graph around a drawing is zoomed in, so a finger moves the picture. */
val LocalZoomed = compositionLocalOf { false }

/** Each graph needs about a phone's width, and a drawing two fingers tall. The pages are columns, filled from the top. */
private data class Grid(val columns: Int, val rows: Int, val graphs: Int) {
    val pages get() = (graphs + rows - 1) / rows
    val alone get() = columns * rows == 1
    fun shows(i: Int, first: Int) = i / rows in first until first + columns
    /** The least the pages have to move for graph `i` to be in view. */
    fun reach(i: Int, first: Int) = minOf(i / rows, maxOf(first, i / rows - columns + 1))
}
private val GAP = Space.Xl.dp

/** The graphs of a screen: a row of names, and under it pages to swipe through, with as many graphs in view as the room takes. */
@Composable
fun GraphsView(node: ScreenNode.Graphs, modifier: Modifier) {
    val live = LocalLive.current
    val act = LocalAct.current
    val short = LocalRoom.current.short
    val big = live.bool(node.big)
    val zoomed = live.text(node.zoomed)
    val graphs = node.children.filterIsInstance<ScreenNode.Graph>()
    val keys = graphs.map { it.name }
    val at = keys.indexOf(live.text(node.value)).coerceAtLeast(0)
    val names = if (short) 34.dp else 40.dp
    BoxWithConstraints(modifier.least(if (short) 130.dp else 180.dp).fillMaxSize()) {
        val room = maxHeight - names
        val grid = Grid(if (big) 1 else (maxWidth / 300.dp).toInt().coerceAtLeast(1), if (big) 1 else (room / 180.dp).toInt().coerceAtLeast(1), graphs.size)
        val width = (maxWidth - GAP * (grid.columns - 1)) / grid.columns
        // Another grid has other pages, so it starts over, at the graph in front.
        key(grid) {
            val pages = rememberPagerState(initialPage = grid.reach(at, 0)) { grid.pages }
            val front by rememberUpdatedState(at)
            LaunchedEffect(at) { if (!grid.shows(at, pages.targetPage)) pages.animateScrollToPage(grid.reach(at, pages.currentPage)) }
            LaunchedEffect(pages) {
                var swiped = false
                launch { pages.interactionSource.interactions.collect { if (it is DragInteraction.Start) swiped = true } }
                snapshotFlow { pages.isScrollInProgress to pages.settledPage }.collect { (moving, page) ->
                    if (moving || !swiped) return@collect
                    swiped = false
                    if (!grid.shows(front, page)) keys.getOrNull(page * grid.rows)?.let { act(node.show.with("value", it)) }
                }
            }
            Column {
                Names(graphs, { grid.shows(it, pages.currentPage) }, pages.currentPage * grid.rows, Modifier.height(names)) { act(node.show.with("value", keys[it])) }
                HorizontalPager(
                    pages, Modifier.weight(1f), pageSize = PageSize.Fixed(width), pageSpacing = GAP, beyondViewportPageCount = 1,
                    // While a graph is zoomed in, a finger moves the picture.
                    userScrollEnabled = zoomed.isEmpty(),
                ) { page ->
                    Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(Space.M.dp)) {
                        for (i in page * grid.rows until (page + 1) * grid.rows) Box(Modifier.weight(1f).fillMaxWidth()) {
                            if (i in graphs.indices) CompositionLocalProvider(LocalZoomed provides (zoomed == keys[i])) { GraphView(graphs[i], node, big, grid.alone) }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun Names(graphs: List<ScreenNode.Graph>, shows: (Int) -> Boolean, first: Int, modifier: Modifier, pick: (Int) -> Unit) {
    val p = LocalPalette.current
    val row = rememberLazyListState((first - 1).coerceAtLeast(0))
    // The names slide along with the graphs, and the one before stays in view.
    LaunchedEffect(first) { row.animateScrollToItem((first - 1).coerceAtLeast(0)) }
    LazyRow(
        // They fade out where there are more of them.
        modifier.fillMaxWidth().drawWithContent {
            drawContent()
            val edge = 32.dp.toPx()
            scale(if (layoutDirection == LayoutDirection.Rtl) -1f else 1f, 1f) {
                if (row.canScrollForward) drawRect(Brush.horizontalGradient(listOf(p.surface.copy(alpha = 0f), p.surface), size.width - edge, size.width), Offset(size.width - edge, 0f))
                if (row.canScrollBackward) drawRect(Brush.horizontalGradient(listOf(p.surface, p.surface.copy(alpha = 0f)), 0f, edge / 2), size = Size(edge / 2, size.height))
            }
        },
        row, PaddingValues(end = 32.dp),
    ) {
        itemsIndexed(graphs) { i, graph ->
            val here = shows(i)
            Box(
                Modifier.fillParentMaxHeight().clip(CircleShape).clickable(role = Role.Tab) { pick(i) }.semantics { selected = here }.padding(horizontal = Space.S.dp),
                Alignment.Center,
            ) { Words(graph.title.words(), TypeRole.Label, if (here) p.accent else p.textMuted, lines = 1) }
        }
    }
}

/** One of the graphs, with what it says now and the buttons that make it larger or show it whole. */
@Composable
private fun GraphView(graph: ScreenNode.Graph, all: ScreenNode.Graphs, big: Boolean, alone: Boolean) {
    val act = LocalAct.current
    val p = LocalPalette.current
    val name = graph.name
    val title = graph.title.words()
    val live = LocalLive.current
    val size = { act(all.size.with("value", name)) }
    // A drawing and a button take their own taps. One anywhere else makes the graph larger or smaller.
    Column(Modifier.fillMaxSize().pointerInput(name) { detectTapGestures { size() } }) {
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(Space.Xs.dp), Alignment.CenterVertically) {
            // Where only one shows, the row of names says which.
            if (!alone) Words(title, TypeRole.Label, p.text, Modifier.semantics { heading() }, lines = 1)
            Words(graph.detail?.words().orEmpty(), TypeRole.Label, p.textMuted, Modifier.weight(1f), lines = 2)
            if (LocalZoomed.current) Tool(IconName.Whole, live.words(AppText.Whole)) { act(all.whole) }
            Tool(if (big) IconName.Smaller else IconName.Larger, live.words(if (big) AppText.Smaller else AppText.Larger, "graph" to title), size)
        }
        Stack(Space.Xs.dp, Modifier.weight(1f)) { Nodes(graph.children) }
    }
}

@Composable
private fun Tool(icon: IconName, says: String, tap: () -> Unit) =
    Box(Modifier.size(40.dp, 34.dp).clip(CircleShape).clickable(role = Role.Button, onClick = tap), Alignment.Center) { Symbol(icon, Modifier.size(20.dp), says, LocalPalette.current.textSecondary) }

/**
 * Two fingers bring a drawing closer and move it, and once it is `close` one finger moves it. `zoom` hears by how much, around
 * where, and how far it moved, in pixels. What this takes, neither a tap nor the pages get.
 */
suspend fun PointerInputScope.zooming(close: () -> Boolean, zoom: (by: Float, at: Offset, moved: Offset) -> Unit) = awaitEachGesture {
    awaitFirstDown(requireUnconsumed = false)
    var moving = false
    var sofar = Offset.Zero
    do {
        val event = awaitPointerEvent()
        val fingers = event.changes.count { it.pressed && it.previousPressed }
        val moved = event.calculatePan()
        if (fingers > 1) moving = true
        else if (fingers == 1 && !moving && close()) {
            sofar += moved
            moving = sofar.getDistance() > viewConfiguration.touchSlop
        }
        if (moving && fingers > 0 && (fingers > 1 || close())) {
            val by = event.calculateZoom()
            if (by != 1f || moved != Offset.Zero) zoom(by, event.calculateCentroid(), moved)
            event.changes.forEach { if (it.positionChanged()) it.consume() }
        }
    } while (event.changes.any { it.pressed })
}
