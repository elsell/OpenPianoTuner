package org.opentuner.app.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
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

/** The room the window gives, in the two questions the layout rules ask (docs/architecture.md). */
data class Room(val wide: Boolean, val short: Boolean) {
    val sideBySide get() = wide || short
}
val LocalRoom = staticCompositionLocalOf { Room(wide = false, short = false) }

@Composable
@ReadOnlyComposable
fun windowRoom(): Room = LocalWindowInfo.current.containerDpSize.let { Room(wide = it.width >= 700.dp, short = it.width > it.height && it.height < 500.dp) }

/** A share of the height a [Stack] has to spare. */
fun Modifier.grow(share: Double?): Modifier = if (share == null || share <= 0.0) this else then(Grow(share.toFloat()))
private data class Grow(val share: Float) : ParentDataModifier {
    override fun Density.modifyParentData(parentData: Any?) = this@Grow
}

/**
 * One child under another. Each gets the height it needs; children that [grow] share what is left, and never get less than their
 * least height. Unlike a Column, it knows how tall it has to be at the very least, so a screen that can't fit can scroll instead
 * of cutting something off.
 */
@Composable
fun Stack(gap: Dp, modifier: Modifier = Modifier, content: @Composable () -> Unit) = Layout(content, modifier) { children, room ->
    val width = if (room.hasBoundedWidth) room.maxWidth else children.maxOfOrNull { it.maxIntrinsicWidth(Constraints.Infinity) } ?: 0
    val natural = Constraints(minWidth = width, maxWidth = width)
    val shares = children.map { (it.parentData as? Grow)?.share ?: 0f }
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
