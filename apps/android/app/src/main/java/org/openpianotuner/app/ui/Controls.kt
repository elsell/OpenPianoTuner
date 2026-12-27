package org.openpianotuner.app.ui

import androidx.compose.foundation.border
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.selection.selectable
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.gestures.ScrollableState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Badge
import androidx.compose.material3.BadgedBox
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilledIconButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.PlainTooltip
import androidx.compose.material3.RadioButton
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.material3.TooltipAnchorPosition
import androidx.compose.material3.TooltipBox
import androidx.compose.material3.TooltipDefaults
import androidx.compose.material3.rememberTooltipState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import org.openpianotuner.app.R
import org.openpianotuner.app.generated.AppText
import org.openpianotuner.app.generated.ButtonRole
import org.openpianotuner.app.generated.ChoiceStyle
import org.openpianotuner.app.generated.IconName
import org.openpianotuner.app.generated.LocalPalette
import org.openpianotuner.app.generated.Option
import org.openpianotuner.app.generated.Palette
import org.openpianotuner.app.generated.Radius
import org.openpianotuner.app.generated.Row
import org.openpianotuner.app.generated.ScreenNode
import org.openpianotuner.app.generated.Space
import org.openpianotuner.app.generated.Tone
import org.openpianotuner.app.generated.Touch
import org.openpianotuner.app.generated.TypeRole
import org.openpianotuner.app.generated.color
import org.openpianotuner.app.generated.dp

// ---- buttons ----

/** The ground and the ink of a button. One that is `active` is switched on, and stands out from the same button when it is off. */
private fun colors(role: ButtonRole, active: Boolean, p: Palette): Pair<Color, Color> = when (role) {
    // Listening, the main button is quieter: now the sound is what matters.
    ButtonRole.Primary -> if (active) p.accent.wash(p.surface) to p.accent else p.accent to p.onAccent
    ButtonRole.Secondary -> if (active) p.inverse to p.onInverse else p.surfaceSunken to p.text
    ButtonRole.Quiet -> if (active) p.accent.wash(p.surface) to p.accent else Color.Transparent to p.accent
    ButtonRole.Destructive -> p.off.wash(p.surface) to p.off
}

@Composable
fun ButtonView(node: ScreenNode.Button, modifier: Modifier) {
    val place = LocalPlace.current
    val icon = node.icon?.icon()
    val fill = node.fill.holds()
    when {
        icon != null && node.iconOnly.holds() -> IconOnly(node, icon, modifier)
        icon != null && place == Place.Side -> SideButton(node, icon, modifier)
        // In a form, an ordinary action is a row like any other setting.
        place == Place.Section && !fill && node.role != ButtonRole.Primary -> ButtonRow(node, icon, modifier)
        else -> Loose(modifier) { FullButton(node, icon, place == Place.Bar, if (fill) Modifier.fillMaxWidth() else Modifier) }
    }
}

@Composable
private fun FullButton(node: ScreenNode.Button, icon: IconName?, tall: Boolean, modifier: Modifier) {
    val act = LocalAct.current
    val p = LocalPalette.current
    val active = node.active.holds()
    val (ground, ink) = colors(node.role, active, p)
    // On the page itself a sunken button would disappear, so it takes the surface instead.
    val shown = if (tall && node.role == ButtonRole.Secondary && !active) p.surface else ground
    Button(
        onClick = { act(node.action) },
        modifier = modifier.heightIn(min = if (tall) 56.dp else Touch.least).semantics { if (active) selected = true },
        enabled = node.enabled.holds(),
        shape = ButtonDefaults.shape,
        colors = ButtonDefaults.buttonColors(containerColor = shown, contentColor = ink, disabledContainerColor = p.surfaceSunken, disabledContentColor = p.textMuted),
        contentPadding = PaddingValues(horizontal = if (tall) Space.S.dp else if (node.role == ButtonRole.Quiet) Space.M.dp else Space.L.dp, vertical = Space.S.dp),
    ) {
        val color = if (node.enabled.holds()) ink else p.textMuted
        if (icon != null) Symbol(icon, Modifier.padding(end = Space.S.dp).size(20.dp), tint = color)
        OneLine(node.title.words(), TypeRole.Headline, color)
    }
}

/** In the column of controls at the side of a phone on its side: the icon over the title. */
@Composable
private fun SideButton(node: ScreenNode.Button, icon: IconName, modifier: Modifier) {
    val act = LocalAct.current
    val p = LocalPalette.current
    val active = node.active.holds()
    val (ground, ink) = colors(node.role, active, p)
    Button(
        onClick = { act(node.action) },
        modifier = modifier.height(56.dp).semantics { if (active) selected = true },
        enabled = node.enabled.holds(),
        shape = RoundedCornerShape(Radius.panel),
        colors = ButtonDefaults.buttonColors(containerColor = if (node.role == ButtonRole.Secondary && !active) p.surface else ground, contentColor = ink, disabledContainerColor = p.surfaceSunken, disabledContentColor = p.textMuted),
        contentPadding = PaddingValues(Space.Xs.dp),
    ) {
        val color = if (node.enabled.holds()) ink else p.textMuted
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Symbol(icon, tint = color)
            OneLine(node.title.words(), TypeRole.Label, color)
        }
    }
}

@Composable
private fun IconOnly(node: ScreenNode.Button, icon: IconName, modifier: Modifier) {
    val act = LocalAct.current
    val p = LocalPalette.current
    val active = node.active.holds()
    val side = LocalPlace.current == Place.Side
    val bar = side || LocalPlace.current == Place.Bar
    val (ground, ink) = colors(node.role, active, p)
    Tip(node.title.words(), modifier) {
        FilledIconButton(
            onClick = { act(node.action) },
            modifier = (if (side) Modifier.fillMaxWidth().height(56.dp) else Modifier.size(if (bar) 56.dp else Touch.least)).semantics { if (active) selected = true },
            enabled = node.enabled.holds(),
            shape = if (side) RoundedCornerShape(Radius.panel) else IconButtonDefaults.filledShape,
            colors = IconButtonDefaults.filledIconButtonColors(containerColor = if (bar && !active) p.surface else ground, contentColor = ink),
        ) { Symbol(icon, Modifier.size(if (bar) 28.dp else 24.dp), says = node.title.words()) }
    }
}

/** An action in the top bar: its icon, or its title when it has none. */
@Composable
fun ToolButton(node: ScreenNode.Button) {
    val act = LocalAct.current
    val p = LocalPalette.current
    val active = node.active.holds()
    val icon = node.icon?.icon() ?: return FullButton(node, null, tall = false, Modifier)
    val waiting = if (node.dot.holds()) LocalLive.current.words(AppText.Waiting) else null
    Tip(node.title.words()) {
        IconButton(
            onClick = { act(node.action) },
            modifier = Modifier.semantics {
                if (active) selected = true
                if (waiting != null) stateDescription = waiting
            },
            enabled = node.enabled.holds(),
            colors = IconButtonDefaults.iconButtonColors(containerColor = if (active) p.accent.wash(p.surface) else Color.Transparent, contentColor = if (active) p.accent else p.textSecondary),
        ) { BadgedBox(badge = { if (waiting != null) Badge(containerColor = p.off) }) { Symbol(icon, says = node.title.words()) } }
    }
}

/** Says what an icon does when it is held or hovered over. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun Tip(text: String, modifier: Modifier = Modifier, content: @Composable () -> Unit) = TooltipBox(
    positionProvider = TooltipDefaults.rememberTooltipPositionProvider(TooltipAnchorPosition.Above),
    tooltip = { PlainTooltip { Text(text) } },
    state = rememberTooltipState(),
    modifier = modifier,
    content = content,
)

// ---- choices ----

@Composable
fun ChoiceView(node: ScreenNode.Choice, modifier: Modifier) {
    val live = LocalLive.current
    val act = LocalAct.current
    val place = LocalPlace.current
    val options = node.options.all()
    val value = live.text(node.value)
    val pick = { id: String -> act(node.action.with("value", id)) }
    val title = node.title?.words()
    when (node.style) {
        ChoiceStyle.Segmented -> Column(modifier, verticalArrangement = Arrangement.spacedBy(Space.S.dp)) {
            if (title != null) Words(title, TypeRole.Body, LocalPalette.current.text)
            Segments(options, value, pick, if (place == Place.Row && (node.grow ?: 0.0) == 0.0) Modifier else Modifier.fillMaxWidth())
        }
        ChoiceStyle.Menu -> if (place == Place.Section) MenuRow(title.orEmpty(), options, value, pick, modifier) else MenuButton(title, options, value, pick, modifier)
        ChoiceStyle.List -> {
            val room = LocalRoom.current
            when {
                place == Place.Section -> Column(modifier, verticalArrangement = Arrangement.spacedBy(SEGMENT_GAP)) { for (o in options) RadioRow(o, o.id == value) { pick(o.id) } }
                // On a screen that has to fit, a long list scrolls inside its panel, or folds into a menu where even that is too much.
                !room.short -> {
                    val at = rememberLazyListState((options.indexOfFirst { it.id == value } - 1).coerceAtLeast(0))
                    LazyColumn(modifier.grow().least(Touch.least * 3.5f).fillMaxSize().fading(at), at) { items(options, key = { it.id }) { o -> RadioRow(o, o.id == value) { pick(o.id) } } }
                }
                else -> MenuRow(null, options, value, pick, modifier)
            }
        }
        ChoiceStyle.Tiles -> Column(modifier, verticalArrangement = Arrangement.spacedBy(Space.S.dp)) {
            if (title != null) Words(title, TypeRole.Body, LocalPalette.current.text)
            Tiles(options, value, pick)
        }
    }
}

/** A few to hit without looking for them, as many beside each other as there is room for. */
@Composable
private fun Tiles(options: List<Option>, value: String, pick: (String) -> Unit) = BoxWithConstraints {
    val p = LocalPalette.current
    val shape = RoundedCornerShape(Radius.control)
    val across = (maxWidth / LEAST_TILE).toInt().coerceIn(1, options.size.coerceAtLeast(1))
    Column(verticalArrangement = Arrangement.spacedBy(Space.S.dp)) {
        for (line in options.chunked(across)) Row(Modifier.height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(Space.S.dp)) {
            for (o in line) {
                val on = o.id == value
                Column(
                    Modifier.weight(1f).fillMaxHeight().clip(shape).background(if (on) p.accent.wash(p.surface) else p.surfaceSunken)
                        .border(if (on) 2.dp else 1.dp, if (on) p.accent else p.line, shape)
                        .selectable(on, role = Role.RadioButton) { pick(o.id) }
                        .heightIn(min = Touch.least + Space.L.dp).padding(Space.S.dp),
                    Arrangement.Center, Alignment.CenterHorizontally,
                ) {
                    Text(o.title, color = if (on) p.accent else p.text, style = TypeRole.Headline.style, textAlign = TextAlign.Center, maxLines = 2, overflow = TextOverflow.Ellipsis)
                    o.detail?.takeIf { it.isNotEmpty() }?.let { OneLine(it, TypeRole.Detail, p.textSecondary) }
                }
            }
            repeat(across - line.size) { Spacer(Modifier.weight(1f)) }
        }
    }
}
private val LEAST_TILE = 104.dp

@Composable
private fun Segments(options: List<Option>, value: String, pick: (String) -> Unit, modifier: Modifier) {
    val p = LocalPalette.current
    SingleChoiceSegmentedButtonRow(modifier) {
        options.forEachIndexed { i, o ->
            val on = o.id == value
            SegmentedButton(
                selected = on,
                onClick = { pick(o.id) },
                shape = SegmentedButtonDefaults.itemShape(i, options.size),
                colors = SegmentedButtonDefaults.colors(
                    activeContainerColor = p.accent.wash(p.surface), activeContentColor = p.accent, activeBorderColor = p.line,
                    inactiveContainerColor = p.surface, inactiveContentColor = p.textSecondary, inactiveBorderColor = p.line,
                ),
                contentPadding = PaddingValues(horizontal = Space.S.dp),
                icon = {},
            ) { OneLine(o.title, TypeRole.Detail, if (on) p.accent else p.textSecondary) }
        }
    }
}

@Composable
private fun RadioRow(option: Option, on: Boolean, pick: () -> Unit) {
    val section = LocalPlace.current == Place.Section
    Tile(Modifier.ground(section), onClick = pick, role = Role.RadioButton, on = on, inset = section) {
        RadioButton(on, null)
        Titles(option.title, option.detail.orEmpty(), Modifier.weight(1f))
    }
}

/** A setting that opens its choices where it stands. */
@Composable
private fun MenuRow(title: String?, options: List<Option>, value: String, pick: (String) -> Unit, modifier: Modifier) {
    val p = LocalPalette.current
    var open by remember { mutableStateOf(false) }
    val chosen = options.firstOrNull { it.id == value }
    Box(modifier) {
        Tile(onClick = { open = true }, role = Role.DropdownList, inset = title != null) {
            if (title == null) {
                Titles(chosen?.title.orEmpty(), chosen?.detail.orEmpty(), Modifier.weight(1f))
            } else {
                Titles(title, chosen?.title.orEmpty(), Modifier.weight(1f))
            }
            Icon(painterResource(R.drawable.symbol_arrow_drop_down), null, tint = p.textSecondary)
        }
        Box(Modifier.align(Alignment.BottomEnd)) { Menu(open, { open = false }, options, value, pick) }
    }
}

@Composable
private fun MenuButton(title: String?, options: List<Option>, value: String, pick: (String) -> Unit, modifier: Modifier) {
    val p = LocalPalette.current
    var open by remember { mutableStateOf(false) }
    val chosen = options.firstOrNull { it.id == value }?.title.orEmpty()
    Loose(modifier) {
        // There is no room for the title beside other things, so it is only read aloud.
        OutlinedButton({ open = true }, Modifier.semantics { if (title != null) contentDescription = "$title, $chosen" }, contentPadding = PaddingValues(start = Space.L.dp, end = Space.S.dp), border = ButtonDefaults.outlinedButtonBorder(true)) {
            OneLine(chosen, TypeRole.Detail, p.text, Modifier.weight(1f, fill = false))
            Icon(painterResource(R.drawable.symbol_arrow_drop_down), null, tint = p.textSecondary)
        }
        Menu(open, { open = false }, options, value, pick)
    }
}

@Composable
private fun Menu(open: Boolean, close: () -> Unit, options: List<Option>, value: String, pick: (String) -> Unit) {
    val p = LocalPalette.current
    // Eighty-eight keys don't fit on a phone, so the menu opens near the one that is chosen.
    val at = with(LocalDensity.current) { (Touch.least * (options.indexOfFirst { it.id == value } - 2).coerceAtLeast(0)).roundToPx() }
    DropdownMenu(open, close, scrollState = remember(open) { ScrollState(at) }, containerColor = p.surface) {
        for (o in options) DropdownMenuItem(
            text = { Titles(o.title, o.detail.orEmpty()) },
            onClick = {
                close()
                pick(o.id)
            },
            modifier = Modifier.semantics { selected = o.id == value },
            trailingIcon = if (o.id == value) ({ Symbol(IconName.CheckMark, tint = p.accent) }) else null,
        )
    }
}

// ---- rows ----

/** A list in a panel fades out where it goes on, so it is plain that there is more. */
@Composable
private fun Modifier.fading(list: ScrollableState): Modifier {
    val ground = LocalPalette.current.surface
    return drawWithContent {
        drawContent()
        val deep = Space.Xl.dp.toPx()
        if (list.canScrollBackward) drawRect(Brush.verticalGradient(listOf(ground, ground.copy(alpha = 0f)), endY = deep), size = Size(size.width, deep))
        if (list.canScrollForward) drawRect(Brush.verticalGradient(listOf(ground.copy(alpha = 0f), ground), startY = size.height - deep, endY = size.height), Offset(0f, size.height - deep))
    }
}

/** The space between the rows of a group. */
val SEGMENT_GAP = 2.dp

/** In a group, each row stands on its own ground, so that the space between them shows. */
@Composable
private fun Modifier.ground(section: Boolean) = if (section) background(LocalPalette.current.surface) else this

/** One row of a list or a form: at least as tall as a finger needs, and all of it can be touched. */
@Composable
fun Tile(
    modifier: Modifier = Modifier, onClick: (() -> Unit)? = null, role: Role? = null, enabled: Boolean = true, on: Boolean = false, inset: Boolean = true,
    content: @Composable RowScope.() -> Unit,
) {
    val shape = RoundedCornerShape(if (inset) 0.dp else Radius.control)
    Row(
        modifier.fillMaxWidth().clip(shape)
            .let { if (onClick != null) it.clickable(enabled, role = role, onClick = onClick).semantics { if (on) selected = true } else it }
            .heightIn(min = if (inset) 56.dp else Touch.least)
            .padding(horizontal = if (inset) Space.L.dp else 0.dp, vertical = if (inset) Space.S.dp else Space.Xs.dp),
        horizontalArrangement = Arrangement.spacedBy(Space.L.dp), verticalAlignment = Alignment.CenterVertically, content = content,
    )
}

@Composable
fun Titles(title: String, detail: String, modifier: Modifier = Modifier, color: Color = LocalPalette.current.text) {
    Column(modifier) {
        Words(title, TypeRole.Body, color)
        if (detail.isNotEmpty()) Words(detail, TypeRole.Detail, LocalPalette.current.textSecondary)
    }
}

@Composable
private fun ButtonRow(node: ScreenNode.Button, icon: IconName?, modifier: Modifier) {
    val act = LocalAct.current
    val p = LocalPalette.current
    val enabled = node.enabled.holds()
    val color = if (!enabled) p.textMuted else if (node.role == ButtonRole.Destructive) p.off else p.accent
    Tile(modifier, onClick = { act(node.action) }, role = Role.Button, enabled = enabled, on = node.active.holds()) {
        if (icon != null) Symbol(icon, tint = color)
        Words(node.title.words(), TypeRole.Body, color, Modifier.weight(1f))
    }
}

@Composable
fun ListView(node: ScreenNode.List, modifier: Modifier) {
    val rows = LocalLive.current.rows(node.items)
    val p = LocalPalette.current
    val section = LocalPlace.current == Place.Section
    val grows = (node.grow ?: 0.0) > 0 && !section
    when {
        rows.isEmpty() -> Box(modifier.fillMaxWidth().ground(section).padding(if (section) Space.L.dp else 0.dp)) { node.empty?.let { Words(it.words(), TypeRole.Detail, p.textSecondary) } }
        // On a screen that fits the window, only the list itself scrolls.
        grows -> {
            val at = rememberLazyListState()
            // Without keys, so that a list left at its top stays there when a new row comes in above the others.
            LazyColumn(modifier.least(96.dp).fillMaxSize().fading(at), at) { items(rows) { RowTile(it, node, section) } }
        }
        else -> Column(modifier, verticalArrangement = Arrangement.spacedBy(if (section) SEGMENT_GAP else 0.dp)) { for (r in rows) RowTile(r, node, section) }
    }
}

@Composable
private fun RowTile(row: Row, node: ScreenNode.List, section: Boolean) {
    val act = LocalAct.current
    val p = LocalPalette.current
    val tap = node.action?.let { action -> { act(action.with("id", row.id)) } }
    Tile(Modifier.ground(section), onClick = tap, role = Role.Button, on = row.selected, inset = section) {
        // The tone belongs to what the row says at its end, or to its title when that says it all.
        Titles(row.title, row.detail, Modifier.weight(1f), if (row.trailing.isEmpty()) row.tone.color(p) else p.text)
        if (row.trailing.isNotEmpty()) Words(row.trailing, TypeRole.Value, if (row.tone == Tone.Plain) p.textSecondary else row.tone.color(p))
        if (row.badge.isNotEmpty()) Pill(row.badge, Tone.Accent)
        else if (row.selected && tap != null) Symbol(IconName.CheckMark, tint = p.accent)
    }
}

/** Rows in groups that open and close, each a card with its heading at the top. */
@Composable
fun GroupedListView(node: ScreenNode.GroupedList, modifier: Modifier) {
    val rows = LocalLive.current.rows(node.items)
    val p = LocalPalette.current
    val card = Modifier.fillMaxWidth().clip(RoundedCornerShape(Radius.panel))
    if (rows.isEmpty()) {
        Box(modifier.then(card).background(p.surface).padding(Space.L.dp)) { node.empty?.let { Words(it.words(), TypeRole.Detail, p.textSecondary) } }
        return
    }
    val groups = ArrayList<MutableList<Row>>()
    for (r in rows) if (r.heading) groups.add(mutableListOf(r)) else groups.lastOrNull()?.add(r)
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(Space.M.dp)) {
        for (group in groups) key(group[0].id) {
            Column(card, verticalArrangement = Arrangement.spacedBy(SEGMENT_GAP)) {
                GroupHeading(group[0], node)
                for (r in group.drop(1)) {
                    Column(Modifier.fillMaxWidth().background(p.surface).padding(horizontal = Space.L.dp, vertical = Space.M.dp), verticalArrangement = Arrangement.spacedBy(Space.Xs.dp)) {
                        if (r.badge.isNotEmpty()) Words(r.badge, TypeRole.Label, p.accent)
                        Titles(r.title, r.detail)
                    }
                }
            }
        }
    }
}

@Composable
private fun GroupHeading(row: Row, node: ScreenNode.GroupedList) {
    val act = LocalAct.current
    val p = LocalPalette.current
    val state = LocalLive.current.words(if (row.selected) AppText.Open else AppText.Folded)
    Tile(Modifier.background(p.surface).semantics { heading(); stateDescription = state }, onClick = { act(node.action.with("id", row.id)) }, role = Role.Button) {
        Column(Modifier.weight(1f).padding(vertical = Space.Xs.dp), verticalArrangement = Arrangement.spacedBy(Space.Xs.dp)) {
            Row(horizontalArrangement = Arrangement.spacedBy(Space.S.dp), verticalAlignment = Alignment.CenterVertically) {
                Words(row.title, TypeRole.Headline, p.text, Modifier.weight(1f, fill = false))
                if (row.badge.isNotEmpty()) Pill(row.badge, Tone.Accent)
            }
            // While it is closed, it only hints at what is in it.
            Words(row.detail, TypeRole.Detail, p.textSecondary, lines = if (row.selected) Int.MAX_VALUE else 3)
        }
        Symbol(IconName.Down, Modifier.rotate(if (row.selected) 180f else 0f), tint = p.textMuted)
    }
}

@Composable
fun LinkView(node: ScreenNode.Link, modifier: Modifier) {
    val act = LocalAct.current
    val p = LocalPalette.current
    Tile(modifier, onClick = { act(opening(node.opens)) }, role = Role.Button, inset = LocalPlace.current == Place.Section) {
        node.icon?.let { Symbol(it.icon(), tint = p.textSecondary) }
        Titles(node.title.words(), node.detail?.words().orEmpty(), Modifier.weight(1f))
        Symbol(IconName.Next, Modifier.width(24.dp), tint = p.textMuted)
    }
}
