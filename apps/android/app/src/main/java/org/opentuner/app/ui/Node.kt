package org.opentuner.app.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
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
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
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
import org.opentuner.app.generated.Touch
import org.opentuner.app.generated.TypeRole
import org.opentuner.app.generated.Wording
import org.opentuner.app.generated.dp

val LocalLive = staticCompositionLocalOf<LiveState> { error("no live state") }
val LocalAct = staticCompositionLocalOf<(ActionCall) -> Unit> { error("nobody to act") }

/** What a component stands in, where that changes its native shape: a button in a form is a row, one in a toolbar an icon. */
enum class Place { Page, Panel, Row, Section, Bar, Side }
val LocalPlace = compositionLocalOf { Place.Page }

@Composable fun Wording.words(): String = when (this) { is Wording.Fixed -> LocalLive.current.words(named); is Wording.State -> LocalLive.current.text(key) }
@Composable fun Bind<Boolean>.holds(): Boolean = when (this) { is Bind.Value -> value; is Bind.State -> LocalLive.current.bool(key) }
@Composable fun Bind<Double>.number(): Double = when (this) { is Bind.Value -> value; is Bind.State -> LocalLive.current.number(key) }
@Composable fun Bind<Tone>.tone(): Tone = when (this) { is Bind.Value -> value; is Bind.State -> LocalLive.current.tone(key) }
@Composable fun Bind<IconName>.icon(): IconName = when (this) { is Bind.Value -> value; is Bind.State -> LocalLive.current.icon(key) }
@Composable fun Options.all(): List<Option> = when (this) { is Options.Fixed -> LocalLive.current.let { live -> list.map { Option(it.id, live.words(it.title), it.detail?.let(live::words)) } }; is Options.State -> LocalLive.current.options(key) }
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
        is ScreenNode.DateField -> DateFieldView(node, modifier)
        is ScreenNode.Link -> LinkView(node, modifier)
        is ScreenNode.List -> ListView(node, modifier)
        is ScreenNode.Hero -> HeroView(node, modifier)
        is ScreenNode.Tiles -> TilesView(node, modifier)
        is ScreenNode.Tile -> TileView(node, modifier)
        is ScreenNode.GroupedList -> GroupedListView(node, modifier)
        is ScreenNode.Photos -> PhotosView(node, modifier)
        is ScreenNode.Status -> StatusView(node, modifier)
        is ScreenNode.Reading -> ReadingView(node, modifier)
        is ScreenNode.Graphs -> GraphsView(node, modifier)
        is ScreenNode.Graph -> Unit // [GraphsView] draws these itself
        is ScreenNode.Drawing -> DrawingView(node, modifier)
    }
}

/** Children for a [Stack]. */
@Composable
fun Nodes(nodes: List<ScreenNode>, each: Modifier = Modifier) {
    for (n in nodes) if (n.isVisible()) Node(n, Modifier.part(n).then(each))
}

@Composable
private fun RowView(node: ScreenNode.Row, modifier: Modifier) {
    val gap = Arrangement.spacedBy(node.gap.dp)
    val align = if (node.align == RowAlign.Center) Alignment.CenterVertically else Alignment.Top
    CompositionLocalProvider(LocalPlace provides Place.Row) {
        // With very large text, words side by side would become columns a word wide; they go on to a second line instead.
        val crowded = LocalDensity.current.fontScale >= 1.3f && !LocalRoom.current.wide && node.children.any { it is ScreenNode.Text || it is ScreenNode.Stat }
        // In the narrow columns of a split, words beside a choice go under it where they don't fit.
        val loose = LocalRoom.current.sideBySide && node.children.any { it is ScreenNode.Choice }
        if (node.wrap.holds() || crowded || loose) {
            FlowRow(modifier.fillMaxWidth(), horizontalArrangement = gap, verticalArrangement = gap, itemVerticalAlignment = align) {
                for (n in node.children) if (n.isVisible()) {
                    val share = n.grow?.takeIf { it > 0 }
                    Node(n, if (share == null) Modifier else Modifier.weight(share.toFloat()).widthIn(min = 120.dp))
                }
            }
        } else {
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

/** Two side by side on a phone, up to four elsewhere. Those of a line share it and are as tall as each other. */
@Composable
private fun TilesView(node: ScreenNode.Tiles, modifier: Modifier) {
    val shown = node.children.filter { it.isVisible() }
    val side = when {
        LocalDensity.current.fontScale >= 1.5f && !LocalRoom.current.wide -> 1
        !LocalRoom.current.wide -> 2
        shown.size == 4 -> 4
        else -> 3
    }
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(Space.M.dp)) {
        for (line in shown.chunked(side)) Row(Modifier.height(IntrinsicSize.Max), horizontalArrangement = Arrangement.spacedBy(Space.M.dp)) {
            for (n in line) Node(n, Modifier.weight(1f).fillMaxHeight())
        }
    }
}

@Composable
private fun TileView(node: ScreenNode.Tile, modifier: Modifier) {
    val p = LocalPalette.current
    val act = LocalAct.current
    val leads = node.leads.holds()
    Surface({ act(node.action) }, modifier.semantics { role = Role.Button }, shape = RoundedCornerShape(Radius.panel), color = if (leads) p.accent else p.surface) {
        Column(Modifier.heightIn(min = Touch.least * 2).padding(Space.L.dp)) {
            Symbol(node.icon.icon(), Modifier.padding(bottom = Space.S.dp).size(24.dp), tint = if (leads) p.onAccent else p.accent)
            Words(node.title.words(), TypeRole.Headline, if (leads) p.onAccent else p.text)
            node.detail?.words()?.let { Words(it, TypeRole.Detail, if (leads) p.onAccent else p.textSecondary) }
        }
    }
}

/** Between the panels of a screen. A phone has its height to save. */
@Composable
fun screenGap() = if (LocalRoom.current.roomy) Space.M.dp else Space.S.dp

@Composable
private fun SplitView(node: ScreenNode.Split, modifier: Modifier) {
    val gap = screenGap()
    if (LocalRoom.current.sideBySide) {
        val share = node.share.number().coerceIn(0.1, 0.9).toFloat()
        Row(modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(gap)) {
            Stack(gap, Modifier.weight(share).fillMaxHeight()) { Nodes(node.first) }
            Stack(gap, Modifier.weight(1 - share).fillMaxHeight()) { Nodes(node.second) }
        }
    } else {
        // One above the other, both parts share the same spare height.
        Stack(gap, modifier) {
            Nodes(node.first)
            Nodes(node.second)
        }
    }
}

@Composable
private fun PanelView(node: ScreenNode.Panel, modifier: Modifier) {
    val edge = Space.L.dp
    Surface(modifier.fillMaxWidth(), shape = RoundedCornerShape(Radius.panel), color = LocalPalette.current.surface) {
        CompositionLocalProvider(LocalPlace provides Place.Panel) {
            Stack(Space.S.dp, Modifier.padding(horizontal = edge, vertical = if (LocalRoom.current.short) Space.S.dp else Space.M.dp)) {
                PanelHeading(node)
                Nodes(node.children)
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
