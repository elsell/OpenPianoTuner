package org.opentuner.app.ui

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
import androidx.compose.ui.layout.MeasureResult
import androidx.compose.ui.layout.MeasureScope
import androidx.compose.ui.layout.ParentDataModifier
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import org.opentuner.app.generated.ScreenNode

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

/** What a [Stack] needs to know about a child: its share of the height to spare, and how soon it may leave. */
private data class Part(val id: String = "", val grow: Float = 0f)
private data class PartOf(val id: String, val grow: Float?) : ParentDataModifier {
    override fun Density.modifyParentData(parentData: Any?) = Part(id, grow ?: (parentData as? Part)?.grow ?: 0f)
}
fun Modifier.part(node: ScreenNode): Modifier = then(PartOf(node.id, node.grow?.toFloat()))
/** For something that takes whatever height is left, though the screen doesn't say so. */
fun Modifier.grow(): Modifier = then(PartOf("", 1f))

/**
 * One child under another. Each gets the height it needs; children that `grow` share what is left, and never get less than their
 * least height. Unlike a Column, it knows how tall it has to be at the very least, which is what [Fitted] goes by.
 */
@Composable
fun Stack(gap: Dp, modifier: Modifier = Modifier, content: @Composable () -> Unit) {
    val fit = LocalFit.current
    Layout(content, modifier) { all, room ->
        val children = all.filter { it.part.id !in fit.aside }
        val width = if (room.hasBoundedWidth) room.maxWidth else children.maxOfOrNull { it.maxIntrinsicWidth(Constraints.Infinity) } ?: 0
        val natural = Constraints(minWidth = width, maxWidth = width)
        val shares = children.map { it.part.grow }
        val gaps = gap.roundToPx() * (children.size - 1).coerceAtLeast(0)
        val fixed = children.mapIndexed { i, c -> if (shares[i] == 0f) c.measure(natural) else null }
        val least = children.mapIndexed { i, c -> if (shares[i] == 0f) 0 else c.minIntrinsicHeight(width) }
        val needed = gaps + fixed.sumOf { it?.height ?: 0 } + least.sum()
        var spare = if (room.hasBoundedHeight) (room.maxHeight - needed).coerceAtLeast(0) else 0
        var sharing = shares.sum()
        val placed = children.mapIndexed { i, c ->
            fixed[i] ?: run {
                val extra = (spare * shares[i] / sharing).toInt()
                spare -= extra
                sharing -= shares[i]
                c.measure(Constraints.fixed(width, least[i] + extra))
            }
        }
        val height = (gaps + placed.sumOf { it.height }).coerceIn(room.minHeight, room.maxHeight)
        layout(width.coerceAtLeast(room.minWidth), height) {
            var y = 0
            for (p in placed) {
                p.place(0, y)
                y += p.height + gap.roundToPx()
            }
        }
    }
}
private val IntrinsicMeasurable.part get() = parentData as? Part ?: Part()

// ---- fitting a window ----

/** The parts a small window leaves no room for. Settled for the whole screen at once; each [Stack] then leaves them out. */
private class Fit {
    private var settled by mutableStateOf(emptySet<String>())
    private var trying: Set<String>? = null
    val aside get() = trying ?: settled

    /** Lets parts leave in this order until the rest fits. False when not even that helps. */
    fun settle(leaving: List<String>, fits: () -> Boolean): Boolean {
        val out = LinkedHashSet<String>()
        trying = out
        var done = fits()
        for (id in leaving) {
            if (done) break
            out += id
            done = fits()
        }
        // The last to leave may have been big, so those before it may fit again.
        if (done) for (id in out.toList().asReversed().drop(1)) {
            out -= id
            if (!fits()) out += id
        }
        if (!done) out.clear() // it scrolls anyway, so nothing has to be missed
        trying = null
        settled = out
        return done
    }
}
private val LocalFit = staticCompositionLocalOf { Fit() }

/** Everything in these that may leave, the highest `yields` first. */
private fun List<ScreenNode>.leaving(): List<ScreenNode> = flatMap {
    val inside = when (it) {
        is ScreenNode.Split -> it.first + it.second
        is ScreenNode.Panel -> it.children
        else -> emptyList()
    }
    (if (it.yields > 0) listOf(it) else emptyList()) + inside.leaving()
}.sortedByDescending { it.yields }

/** The body of a `fixed` screen: as tall as the window. Only when what has to stay is taller, as with very large text, does it scroll. */
@Composable
fun Fitted(nodes: List<ScreenNode>, gap: Dp, edge: Dp, modifier: Modifier) {
    val fit = remember { Fit() }
    val leaving = remember(nodes) { nodes.leaving().map { it.id } }
    BoxWithConstraints(modifier.fillMaxWidth()) {
        CompositionLocalProvider(LocalFit provides fit) {
            Layout({ Stack(gap) { Nodes(nodes) } }, Modifier.verticalScroll(rememberScrollState()).heightIn(min = maxHeight).padding(horizontal = edge)) { (stack), room ->
                val width = room.maxWidth
                val window = room.minHeight
                val fits = fit.settle(leaving) { stack.minIntrinsicHeight(width) <= window }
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
