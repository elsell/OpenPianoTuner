package org.openpianotuner.app.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.IntrinsicMeasurable
import androidx.compose.ui.layout.IntrinsicMeasureScope
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.LayoutModifier
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.layout.MeasurePolicy
import androidx.compose.ui.layout.MeasureResult
import androidx.compose.ui.layout.MeasureScope
import androidx.compose.ui.layout.ParentDataModifier
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import org.openpianotuner.app.generated.LiveState
import org.openpianotuner.app.generated.ScreenNode

/** The room the window gives, in the two questions the layout rules ask (docs/architecture.md). */
data class Room(val wide: Boolean, val short: Boolean) {
    val sideBySide get() = wide || short
    /** Room to spare in both directions. */
    val roomy get() = wide && !short
}
val LocalRoom = staticCompositionLocalOf { Room(wide = false, short = false) }

@Composable
@ReadOnlyComposable
fun windowRoom(): Room = LocalWindowInfo.current.containerDpSize.let { Room(wide = it.width >= 700.dp, short = it.width > it.height && it.height < 500.dp) }

/** What a [Stack] needs to know about a child: its share of the height to spare, how soon it may leave, and whether others may leave it. */
private data class Part(val id: String = "", val grow: Float = 0f, val growing: Set<String> = emptySet(), val holds: Boolean = true)
private data class PartOf(val id: String, val grow: Float?, val growing: Set<String> = emptySet(), val holds: Boolean = true) : ParentDataModifier {
    override fun Density.modifyParentData(parentData: Any?) = Part(id, grow ?: (parentData as? Part)?.grow ?: 0f, growing, holds)
}
@Composable
fun Modifier.part(node: ScreenNode): Modifier {
    // One above the other, a panel whose own drawing has stepped aside leaves the spare height to the others.
    val growing = if (node is ScreenNode.Panel && !LocalRoom.current.sideBySide) node.children.filter { (it.grow ?: 0.0) > 0 && it.isVisible() }.map { it.id }.toSet() else emptySet()
    return then(PartOf(node.id, node.grow?.toFloat(), growing, holds = node.inside.isNotEmpty()))
}
/** For something that takes whatever height is left, though the screen doesn't say so. */
fun Modifier.grow(): Modifier = then(PartOf("", 1f))

/**
 * One child under another. Each gets the height it needs; children that `grow` share what is left, and never get less than their
 * least height. Unlike a Column, it knows how tall it has to be at the very least, which is what [Fitted] goes by.
 */
@Composable
fun Stack(gap: Dp, modifier: Modifier = Modifier, content: @Composable () -> Unit) {
    val fit = LocalFit.current
    Layout(content, modifier, remember(fit, gap) { Stacked(fit, gap) })
}
private class Stacked(private val fit: Fit, private val gap: Dp) : MeasurePolicy {
    override fun MeasureScope.measure(measurables: List<Measurable>, constraints: Constraints): MeasureResult {
        val children = measurables.filter { it.part.id !in fit.aside }
        val width = if (constraints.hasBoundedWidth) constraints.maxWidth else children.maxOfOrNull { it.maxIntrinsicWidth(Constraints.Infinity) } ?: 0
        val natural = Constraints(minWidth = width, maxWidth = width)
        val shares = children.map { c -> c.part.let { if (it.growing.isNotEmpty() && fit.aside.containsAll(it.growing)) 0f else it.grow } }
        val gaps = gap.roundToPx() * (children.size - 1).coerceAtLeast(0)
        val fixed = children.mapIndexed { i, c -> if (shares[i] == 0f) c.measure(natural) else null }
        val least = children.mapIndexed { i, c -> if (shares[i] == 0f) 0 else c.minIntrinsicHeight(width) }
        val needed = gaps + fixed.sumOf { it?.height ?: 0 } + least.sum()
        var spare = if (constraints.hasBoundedHeight) (constraints.maxHeight - needed).coerceAtLeast(0) else 0
        var sharing = shares.sum()
        val placed = children.mapIndexed { i, c ->
            fixed[i] ?: run {
                val extra = (spare * shares[i] / sharing).toInt()
                spare -= extra
                sharing -= shares[i]
                c.measure(Constraints.fixed(width, least[i] + extra))
            }
        }
        val height = (gaps + placed.sumOf { it.height }).coerceIn(constraints.minHeight, constraints.maxHeight)
        return layout(width.coerceAtLeast(constraints.minWidth), height) {
            var y = 0
            for (p in placed) {
                p.place(0, y)
                y += p.height + gap.roundToPx()
            }
        }
    }
    /** The same height as measuring gives where there is none to spare, but each part is asked only once while a window is fitted. */
    override fun IntrinsicMeasureScope.minIntrinsicHeight(measurables: List<IntrinsicMeasurable>, width: Int): Int {
        val children = measurables.filter { it.part.id !in fit.aside }
        val room = if (width != Constraints.Infinity) width else children.maxOfOrNull { it.maxIntrinsicWidth(Constraints.Infinity) } ?: 0
        return gap.roundToPx() * (children.size - 1).coerceAtLeast(0) + children.sumOf { fit.height(it.part, room) { it.minIntrinsicHeight(room) } }
    }
}
private val IntrinsicMeasurable.part get() = parentData as? Part ?: Part()

// ---- fitting a window ----

/** The parts a small window leaves no room for. Settled for the whole screen at once; each [Stack] then leaves them out. */
private class Fit {
    private var settled by mutableStateOf(emptySet<String>())
    private var trying: Set<String>? = null
    val aside get() = trying ?: settled
    private val heights = HashMap<Pair<String, Int>, Int>()

    /** How tall a part is at this width. That stays the same while ways to fit are tried, unless parts inside it may leave. */
    fun height(part: Part, width: Int, ask: () -> Int): Int = if (trying == null || part.holds) ask() else heights.getOrPut(part.id to width, ask)

    /** Leaves out what is `gone` anyway, and lets parts leave in this order until the rest fits. False when not even that helps. */
    fun settle(leaving: List<String>, gone: Set<String>, fits: () -> Boolean): Boolean {
        heights.clear()
        val out = LinkedHashSet(gone)
        trying = out
        var done = fits()
        for (id in leaving) {
            if (done) break
            if (!out.add(id)) continue
            done = fits()
        }
        // The last to leave may have been big, so those before it may fit again.
        if (done) for (id in (out - gone).reversed().drop(1)) {
            out -= id
            if (!fits()) out += id
        }
        if (!done) out.retainAll(gone) // it scrolls anyway, so nothing has to be missed
        trying = null
        settled = out
        return done
    }
}
private val LocalFit = staticCompositionLocalOf { Fit() }

/** The parts straight inside this one. */
private val ScreenNode.inside: List<ScreenNode>
    get() = when (this) {
        is ScreenNode.Split -> first + second
        is ScreenNode.Panel -> children
        else -> emptyList()
    }

/** Everything in these that may leave, the highest `yields` first. */
private fun List<ScreenNode>.leaving(): List<ScreenNode> = flatMap { (if (it.yields > 0) listOf(it) else emptyList()) + it.inside.leaving() }.sortedByDescending { it.yields }

/** There is a graph in it that fills its place. */
private fun ScreenNode.isBig(live: LiveState): Boolean = if (this is ScreenNode.Graphs) live.bool(big) else inside.any { it.isBig(live) }

/** What makes way for a large graph: all that `yields` in the same column. One above the other, the screen is one column. */
private fun List<ScreenNode>.gone(live: LiveState, sideBySide: Boolean): Set<String> {
    val holder = find { it.isBig(live) } ?: return emptySet()
    if (sideBySide && holder is ScreenNode.Split) return holder.first.gone(live, true) + holder.second.gone(live, true)
    return flatMap { if (it.isBig(live)) it.inside.gone(live, sideBySide) else listOf(it).leaving().map { part -> part.id } }.toSet()
}

/** The body of a `fixed` screen: as tall as the window. Only when what has to stay is taller, as with very large text, does it scroll. */
@Composable
fun Fitted(nodes: List<ScreenNode>, gap: Dp, edge: Dp, modifier: Modifier) {
    val fit = remember { Fit() }
    val leaving = remember(nodes) { nodes.leaving().map { it.id } }
    val gone = nodes.gone(LocalLive.current, LocalRoom.current.sideBySide)
    BoxWithConstraints(modifier.fillMaxWidth()) {
        CompositionLocalProvider(LocalFit provides fit) {
            Layout({ Stack(gap) { Nodes(nodes) } }, Modifier.verticalScroll(rememberScrollState()).heightIn(min = maxHeight).padding(horizontal = edge)) { (stack), room ->
                val width = room.maxWidth
                val window = room.minHeight
                val fits = fit.settle(leaving, gone) { stack.minIntrinsicHeight(width) <= window }
                val placed = stack.measure(Constraints.fixed(width, if (fits) window else stack.minIntrinsicHeight(width)))
                layout(width, placed.height) { placed.place(0, 0) }
            }
        }
    }
}

/** For something that takes any height it is given: the least it is still useful at. */
fun Modifier.least(height: Dp): Modifier = then(Least(height))
private data class Least(val height: Dp) : LayoutModifier {
    override fun MeasureScope.measure(measurable: Measurable, constraints: Constraints): MeasureResult {
        val p = measurable.measure(constraints)
        return layout(p.width, p.height) { p.place(0, 0) }
    }
    override fun IntrinsicMeasureScope.minIntrinsicHeight(measurable: IntrinsicMeasurable, width: Int) = height.roundToPx()
    override fun IntrinsicMeasureScope.maxIntrinsicHeight(measurable: IntrinsicMeasurable, width: Int) = height.roundToPx()
    override fun IntrinsicMeasureScope.minIntrinsicWidth(measurable: IntrinsicMeasurable, height: Int) = 0
    override fun IntrinsicMeasureScope.maxIntrinsicWidth(measurable: IntrinsicMeasurable, height: Int) = 0
}

/** Keeps a child at its own size inside a [Stack], which would stretch it. */
@Composable
fun Loose(modifier: Modifier = Modifier, content: @Composable () -> Unit) = Box(modifier, propagateMinConstraints = false) { content() }
