package org.opentuner.app.ui

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.TextAutoSize
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import org.opentuner.app.generated.IconName
import org.opentuner.app.generated.LocalPalette
import org.opentuner.app.generated.Palette
import org.opentuner.app.generated.Radius
import org.opentuner.app.generated.ScreenNode
import org.opentuner.app.generated.Space
import org.opentuner.app.generated.TextAlign
import org.opentuner.app.generated.TextStyle
import org.opentuner.app.generated.Tone
import org.opentuner.app.generated.Touch
import org.opentuner.app.generated.TypeRole
import org.opentuner.app.generated.color
import org.opentuner.app.generated.dp
import androidx.compose.ui.text.TextStyle as ComposeStyle
import androidx.compose.ui.text.style.TextAlign as ComposeAlign

@Composable
fun Words(text: String, role: TypeRole, color: Color, modifier: Modifier = Modifier, align: ComposeAlign = ComposeAlign.Start, lines: Int = Int.MAX_VALUE) =
    Text(text, modifier, color, textAlign = align, maxLines = lines, overflow = TextOverflow.Ellipsis, style = role.style)

/** One line that gets a little smaller before it gives up. */
@Composable
fun OneLine(text: String, role: TypeRole, color: Color, modifier: Modifier = Modifier) {
    val size = role.style.fontSize
    Text(
        text, modifier, color, maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis, style = role.style,
        autoSize = TextAutoSize.StepBased(minFontSize = size * 0.65f, maxFontSize = size, stepSize = 0.5.sp),
    )
}

@Composable
fun TextView(node: ScreenNode.Text, modifier: Modifier) {
    val role = when (node.style) {
        TextStyle.Title -> TypeRole.Title
        TextStyle.Headline -> TypeRole.Headline
        TextStyle.Body -> TypeRole.Body
        TextStyle.Detail -> TypeRole.Detail
        TextStyle.Label -> TypeRole.Label
    }
    val align = when (node.align) {
        TextAlign.Start -> ComposeAlign.Start
        TextAlign.Center -> ComposeAlign.Center
    }
    val color = node.tone.tone().color(LocalPalette.current)
    // Beside other things a small line stays a line.
    if (node.style == TextStyle.Label && LocalPlace.current == Place.Row) OneLine(node.text.words(), role, color, modifier)
    else Words(node.text.words(), role, color, modifier, align)
}

/** Stands where a value will be, before anything has been read. */
private const val NOTHING = "–"
private val Palette.nothing get() = textMuted.copy(alpha = 0.6f)

@Composable
fun StatView(node: ScreenNode.Stat, modifier: Modifier) {
    val p = LocalPalette.current
    if (node.large.holds()) {
        Column(modifier.fillMaxWidth().semantics(mergeDescendants = true) {}, Arrangement.spacedBy(Space.Xs.dp), Alignment.CenterHorizontally) {
            Words(node.label.words(), TypeRole.Label, p.textMuted)
            OneLine(node.value.words(), TypeRole.Amount, p.text)
            node.detail?.words()?.takeIf { it.isNotEmpty() }?.let { Text(it, color = node.tone.tone().color(p), style = TypeRole.Detail.style, textAlign = ComposeAlign.Center) }
        }
        return
    }
    Column(modifier.semantics(mergeDescendants = true) {}) {
        Words(node.label.words(), TypeRole.Label, p.textMuted)
        val value = node.value.words()
        if (value.isNotEmpty()) OneLine(value, TypeRole.Value, node.tone.tone().color(p))
        else Text(NOTHING, color = p.nothing, style = TypeRole.Value.style.copy(fontWeight = FontWeight.Light))
        node.detail?.words()?.takeIf { it.isNotEmpty() }?.let { Words(it, TypeRole.Detail, p.textSecondary) }
    }
}

@Composable
fun BadgeView(node: ScreenNode.Badge, modifier: Modifier) = Loose(modifier) { Pill(node.text.words(), node.tone.tone()) }

@Composable
fun Pill(text: String, tone: Tone) {
    val p = LocalPalette.current
    val color = tone.color(p)
    Words(text, TypeRole.Label, color, Modifier.background(color.wash(p.surface), CircleShape).padding(horizontal = 10.dp, vertical = 4.dp))
}

@Composable
fun BannerView(node: ScreenNode.Banner, modifier: Modifier) {
    val p = LocalPalette.current
    val act = LocalAct.current
    val tone = node.tone.tone()
    val color = tone.color(p)
    Surface(modifier.fillMaxWidth(), shape = RoundedCornerShape(Radius.panel), color = color.wash(p.surface)) {
        FlowRow(
            Modifier.padding(start = Space.L.dp, end = Space.S.dp),
            horizontalArrangement = Arrangement.End, itemVerticalAlignment = Alignment.CenterVertically,
        ) {
            Row(
                Modifier.weight(1f).widthIn(min = 200.dp).heightIn(min = Touch.least).padding(top = Space.S.dp, bottom = Space.S.dp, end = Space.S.dp),
                horizontalArrangement = Arrangement.spacedBy(Space.M.dp), verticalAlignment = Alignment.CenterVertically,
            ) {
                Symbol(if (tone == Tone.Near || tone == Tone.Off) IconName.Warning else IconName.Info, Modifier.size(20.dp), tint = color)
                Words(node.text.words(), TypeRole.Detail, p.text)
            }
            val title = node.button?.words().orEmpty()
            val action = node.action
            if (title.isNotEmpty() && action != null) TextButton({ act(action) }) { Words(title, TypeRole.Headline, color) }
        }
    }
}

/** A page's own first words: a picture in a circle, what there is to say, and a line under it. */
@Composable
fun HeroView(node: ScreenNode.Hero, modifier: Modifier) {
    val p = LocalPalette.current
    val color = node.tone.tone().color(p)
    Column(modifier.fillMaxWidth().padding(horizontal = Space.L.dp).padding(top = Space.L.dp, bottom = Space.S.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(Space.Xs.dp)) {
        Box(Modifier.padding(bottom = Space.S.dp).size(72.dp).background(color.wash(p.background), CircleShape), contentAlignment = Alignment.Center) {
            Symbol(node.icon.icon(), Modifier.size(36.dp), tint = color)
        }
        Words(node.title.words(), TypeRole.Title, p.text, Modifier.semantics { heading() }, align = ComposeAlign.Center)
        node.text?.words()?.let { Words(it, TypeRole.Body, p.textSecondary, Modifier.widthIn(max = 420.dp), align = ComposeAlign.Center) }
    }
}

@Composable
fun EmptyView(node: ScreenNode.Empty, modifier: Modifier) {
    val p = LocalPalette.current
    Box(modifier.fillMaxWidth().padding(Space.Xl.dp), contentAlignment = Alignment.Center) {
        Column(Modifier.widthIn(max = 360.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(Space.S.dp)) {
            Box(Modifier.padding(bottom = Space.S.dp).size(72.dp).background(p.accent.wash(p.background), CircleShape), contentAlignment = Alignment.Center) {
                Symbol(node.icon.icon(), Modifier.size(32.dp), tint = p.accent)
            }
            Words(node.title.words(), TypeRole.Title, p.text, align = ComposeAlign.Center)
            node.text?.words()?.let { Words(it, TypeRole.Body, p.textSecondary, align = ComposeAlign.Center) }
        }
    }
}

// ---- the instrument ----

@Composable
fun StatusView(node: ScreenNode.Status, modifier: Modifier) {
    val live = LocalLive.current
    val p = LocalPalette.current
    val strong = live.bool(node.strong)
    val color = live.tone(node.tone).color(p)
    val progress by animateFloatAsState(live.number(node.progress).toFloat().coerceIn(0f, 1f), label = "measured")
    // As tall as the button that may stand beside it, so that nothing below moves when that comes and goes.
    Row(modifier.heightIn(min = Touch.least).semantics(mergeDescendants = true) {}, horizontalArrangement = Arrangement.spacedBy(Space.M.dp), verticalAlignment = Alignment.CenterVertically) {
        CircularProgressIndicator({ progress }, Modifier.size(28.dp).clearAndSetSemantics {}, color = if (strong) color else p.accent, strokeWidth = 4.dp, trackColor = p.line, gapSize = 0.dp)
        Column(Modifier.weight(1f)) {
            Words(live.text(node.word), TypeRole.Headline, if (strong) color else p.textSecondary)
            Words(live.text(node.detail), TypeRole.Detail, p.textSecondary, lines = 2)
        }
    }
}

/** The note where a line starts, how far off it is where the line ends, both as large as the width allows, but no larger than usual where height is short. */
@Composable
fun ReadingView(node: ScreenNode.Reading, modifier: Modifier) {
    val live = LocalLive.current
    val p = LocalPalette.current
    val measurer = rememberTextMeasurer()
    val note = big(TypeRole.Note)
    val cents = big(TypeRole.Reading)
    val small = note.copy(fontSize = note.fontSize * 0.42f)
    val letter = live.text(node.letter)
    val accidental = live.text(node.accidental)
    val octave = live.text(node.octave)
    val off = live.text(node.cents)
    val detail = live.text(node.detail)
    val noteColor = if (letter.isEmpty()) p.nothing else live.tone(node.noteTone).color(p)
    val centsColor = if (off.isEmpty()) p.nothing else live.tone(node.centsTone).color(p)
    // Laid out at the size the tokens give, then drawn larger or smaller as a whole. The reader's text size is left out: this
    // already fills the width.
    val even = Density(1f, 1f)
    val most = if (LocalRoom.current.short) 1f else 1.7f
    val parts = remember(letter, accidental, octave, off) {
        fun line(text: String, style: ComposeStyle) = measurer.measure(text, style, softWrap = false, maxLines = 1, density = even)
        // Both dashes are of one size, so that they read as a pair.
        fun read(text: String, style: ComposeStyle) = if (text.isEmpty()) line(NOTHING, cents.copy(fontWeight = FontWeight.Light)) else line(text, style)
        fun wide(vararg texts: TextLayoutResult) = texts.maxOf { it.size.width }.toFloat()
        val away = read(off, cents)
        // One size for every note, and for none, so nothing below moves when a key is read.
        val rest = wide(line("♯", small), line("8", small)) + 3 * ReadingParts.GAP + wide(away, line("+88.8", cents))
        val name = read(letter, note)
        ReadingParts(name, line(accidental, small), line(octave, small), away, wide(line("G", note)) + rest, (if (letter.length > 1) wide(line("G", note), name) else wide(line("G", note))) + rest)
    }
    Column(modifier.fillMaxWidth().clearAndSetSemantics { contentDescription = listOf("$letter$accidental$octave", off, detail).filter { it.isNotEmpty() }.joinToString() }) {
        Layout(Modifier.fillMaxWidth().drawBehind { draw(parts, most, noteColor, p.textSecondary, centsColor) }) { _, room ->
            val width = if (room.hasBoundedWidth) room.maxWidth else (parts.width * density).toInt()
            layout(width, (parts.height * parts.scale(width / density, most) * density).toInt()) {}
        }
        Words(detail, TypeRole.Detail, p.textSecondary, Modifier.fillMaxWidth(), align = ComposeAlign.End, lines = 1)
    }
}

@Composable
private fun big(role: TypeRole) = role.style.copy(fontSize = role.size.sp, lineHeight = 1.em, letterSpacing = 0.sp)

private class ReadingParts(val letter: TextLayoutResult, val accidental: TextLayoutResult, val octave: TextLayoutResult, val cents: TextLayoutResult, val width: Float, val needs: Float) {
    /** From the top of a capital to the line it stands on. */
    val capital = TypeRole.Note.size * CAPITAL
    val height = capital + 14f
    fun scale(room: Float, most: Float) = (room / width).coerceIn(0.4f, most)
    /** The same, but smaller for a name of several letters, such as Sol. The height stays that of one. */
    fun drawn(room: Float, most: Float) = minOf(scale(room, most), room / needs)
    companion object {
        const val CAPITAL = 0.711f
        const val GAP = 6f
    }
}

private fun DrawScope.draw(r: ReadingParts, most: Float, note: Color, octave: Color, cents: Color) {
    val scale = r.drawn(size.width / density, most)
    val room = size.width / density / scale
    val line = r.capital + 7f
    val spare = r.height * (r.scale(size.width / density, most) / scale - 1)
    scale(scale * density, Offset.Zero) {
        fun put(t: TextLayoutResult, color: Color, x: Float, base: Float) = drawText(t, color, Offset(x, base + spare / 2 - t.firstBaseline))
        val mirrored = layoutDirection == LayoutDirection.Rtl
        val start = if (mirrored) room - r.letter.size.width - ReadingParts.GAP - maxOf(r.accidental.size.width, r.octave.size.width) else 0f
        put(r.letter, note, start, line)
        val x = start + r.letter.size.width + ReadingParts.GAP
        val small = r.capital * 0.42f
        put(r.accidental, note, x, line - r.capital + small)
        put(r.octave, octave, x, line)
        put(r.cents, cents, if (mirrored) 0f else room - r.cents.size.width, line)
    }
}
