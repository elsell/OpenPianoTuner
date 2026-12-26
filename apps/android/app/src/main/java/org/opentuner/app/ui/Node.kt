package org.opentuner.app.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import org.opentuner.app.generated.ActionCall
import org.opentuner.app.generated.Bind
import org.opentuner.app.generated.IconName
import org.opentuner.app.generated.LiveState
import org.opentuner.app.generated.LocalPalette
import org.opentuner.app.generated.Option
import org.opentuner.app.generated.Options
import org.opentuner.app.generated.Radius
import org.opentuner.app.generated.RowAlign
import org.opentuner.app.generated.ScreenNode
import org.opentuner.app.generated.Space
import org.opentuner.app.generated.Tone
import org.opentuner.app.generated.TypeRole
import org.opentuner.app.generated.dp

val LocalLive = staticCompositionLocalOf<LiveState> { error("no live state") }
val LocalAct = staticCompositionLocalOf<(ActionCall) -> Unit> { error("nobody to act") }

/** What a component stands in, where that changes its native shape: a button in a form is a row, one in a toolbar an icon. */
enum class Place { Page, Panel, Row, Section, Bar }
val LocalPlace = compositionLocalOf { Place.Page }

@Composable fun Bind<String>.words(): String = when (this) { is Bind.Value -> value; is Bind.State -> LocalLive.current.text(key) }
@Composable fun Bind<Boolean>.holds(): Boolean = when (this) { is Bind.Value -> value; is Bind.State -> LocalLive.current.bool(key) }
@Composable fun Bind<Double>.number(): Double = when (this) { is Bind.Value -> value; is Bind.State -> LocalLive.current.number(key) }
@Composable fun Bind<Tone>.tone(): Tone = when (this) { is Bind.Value -> value; is Bind.State -> LocalLive.current.tone(key) }
@Composable fun Bind<IconName>.icon(): IconName = when (this) { is Bind.Value -> value; is Bind.State -> LocalLive.current.icon(key) }
@Composable fun Options.all(): List<Option> = when (this) { is Options.Fixed -> list; is Options.State -> LocalLive.current.options(key) }
@Composable fun ScreenNode.isVisible(): Boolean = visible?.holds(LocalLive.current) ?: true

/** Everything a screen can hold, one case each. There is no `else`, so a new component stops the build until it is drawn here. */
@Composable
fun Node(node: ScreenNode, modifier: Modifier = Modifier) {
    when (node) {
        is ScreenNode.Row -> RowView(node, modifier)
        is ScreenNode.Split -> SplitView(node, modifier)
        is ScreenNode.Panel -> PanelView(node, modifier)
        is ScreenNode.Section -> SectionView(node, modifier)
        is ScreenNode.Text -> TextView(node, modifier)
        is ScreenNode.Stat -> StatView(node, modifier)
        is ScreenNode.Badge -> BadgeView(node, modifier)
        is ScreenNode.Banner -> BannerView(node, modifier)
        is ScreenNode.Empty -> EmptyView(node, modifier)
        is ScreenNode.Button -> ButtonView(node, modifier)
        is ScreenNode.Choice -> ChoiceView(node, modifier)
        is ScreenNode.Toggle -> ToggleView(node, modifier)
        is ScreenNode.Slider -> SliderView(node, modifier)
        is ScreenNode.NumberField -> NumberFieldView(node, modifier)
        is ScreenNode.TextField -> TextFieldView(node, modifier)
        is ScreenNode.Link -> LinkView(node, modifier)
        is ScreenNode.List -> ListView(node, modifier)
        is ScreenNode.Status -> StatusView(node, modifier)
        is ScreenNode.Reading -> ReadingView(node, modifier)
        is ScreenNode.Drawing -> DrawingView(node, modifier)
    }
}

/** Children for a [Stack]. */
@Composable
fun Nodes(nodes: List<ScreenNode>, each: Modifier = Modifier) {
    for (n in nodes) if (n.isVisible()) Node(n, Modifier.grow(n.grow).then(each))
}

@Composable
private fun RowView(node: ScreenNode.Row, modifier: Modifier) {
    val gap = Arrangement.spacedBy(node.gap.dp)
    CompositionLocalProvider(LocalPlace provides Place.Row) {
        // With very large text, words side by side would become columns a word wide; they go on to a second line instead.
        val crowded = LocalDensity.current.fontScale >= 1.3f && !LocalRoom.current.wide && node.children.any { it is ScreenNode.Text || it is ScreenNode.Stat }
        if (node.wrap.holds() || crowded) {
            FlowRow(modifier.fillMaxWidth(), horizontalArrangement = gap, verticalArrangement = gap) {
                for (n in node.children) if (n.isVisible()) {
                    val share = n.grow?.takeIf { it > 0 }
                    Node(n, if (share == null) Modifier else Modifier.weight(share.toFloat()).widthIn(min = 120.dp))
                }
            }
        } else {
            val align = if (node.align == RowAlign.Center) Alignment.CenterVertically else Alignment.Top
            Row(modifier.fillMaxWidth(), horizontalArrangement = gap, verticalAlignment = align) {
                for (n in node.children) if (n.isVisible()) {
                    var m: Modifier = Modifier
                    n.grow?.takeIf { it > 0 }?.let { m = m.weight(it.toFloat()) }
                    if (node.align == RowAlign.Baseline) m = m.alignByBaseline()
                    Node(n, m)
                }
            }
        }
    }
}

/** Between the panels of a screen. A narrow window has its height to save. */
@Composable
fun screenGap() = if (LocalRoom.current.sideBySide) Space.M.dp else Space.S.dp

@Composable
private fun SplitView(node: ScreenNode.Split, modifier: Modifier) {
    val share = node.share.number().coerceIn(0.1, 0.9)
    val gap = screenGap()
    if (LocalRoom.current.sideBySide) {
        Row(modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(gap)) {
            Stack(gap, Modifier.weight(share.toFloat()).fillMaxHeight()) { Nodes(node.first) }
            Stack(gap, Modifier.weight(1 - share.toFloat()).fillMaxHeight()) { Nodes(node.second) }
        }
    } else {
        // One above the other, a part with nothing in it that can grow keeps to the height it needs.
        val first = node.first.any { (it.grow ?: 0.0) > 0 && it.isVisible() }
        val second = node.second.any { (it.grow ?: 0.0) > 0 && it.isVisible() }
        Stack(gap, modifier) {
            Stack(gap, Modifier.grow(if (first) share else null)) { Nodes(node.first) }
            Stack(gap, Modifier.grow(if (second) 1 - share else null)) { Nodes(node.second) }
        }
    }
}

@Composable
private fun PanelView(node: ScreenNode.Panel, modifier: Modifier) {
    val edge = Space.L.dp
    Surface(modifier.fillMaxWidth(), shape = RoundedCornerShape(Radius.panel), color = LocalPalette.current.surface) {
        CompositionLocalProvider(LocalPlace provides Place.Panel) {
            if (node.padded.holds()) {
                Stack(Space.S.dp, Modifier.padding(horizontal = edge, vertical = Space.M.dp)) {
                    PanelHeading(node)
                    Nodes(node.children)
                }
            } else {
                // Drawings run from edge to edge; everything that is read or touched keeps its margin.
                Stack(Space.S.dp, Modifier.padding(vertical = Space.M.dp)) {
                    PanelHeading(node, Modifier.padding(horizontal = edge))
                    for (n in node.children) if (n.isVisible()) {
                        Node(n, Modifier.grow(n.grow).then(if (n is ScreenNode.Drawing) Modifier else Modifier.padding(horizontal = edge)))
                    }
                }
            }
        }
    }
}

@Composable
private fun PanelHeading(node: ScreenNode.Panel, modifier: Modifier = Modifier) {
    val title = node.title?.words().orEmpty()
    val detail = node.detail?.words().orEmpty()
    if (title.isEmpty() && detail.isEmpty()) return
    val p = LocalPalette.current
    FlowRow(modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, itemVerticalAlignment = Alignment.CenterVertically) {
        Words(title, TypeRole.Headline, p.text, Modifier.padding(end = Space.S.dp).semantics { heading() })
        if (detail.isNotEmpty()) Words(detail, TypeRole.Detail, p.textSecondary)
    }
}
