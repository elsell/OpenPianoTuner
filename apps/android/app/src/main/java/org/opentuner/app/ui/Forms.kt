package org.opentuner.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import org.opentuner.app.generated.Bind
import org.opentuner.app.generated.ButtonRole
import org.opentuner.app.generated.ChoiceStyle
import org.opentuner.app.generated.LocalPalette
import org.opentuner.app.generated.Radius
import org.opentuner.app.generated.ScreenNode
import org.opentuner.app.generated.Space
import org.opentuner.app.generated.TypeRole
import org.opentuner.app.generated.dp
import java.math.BigDecimal
import java.math.RoundingMode
import java.text.NumberFormat
import java.util.Locale
import kotlin.math.roundToInt

/** A group of settings: a card of rows with a hair of space between them, a heading above and an explanation below. */
@Composable
fun SectionView(node: ScreenNode.Section, modifier: Modifier) {
    val p = LocalPalette.current
    val title = node.title?.words().orEmpty()
    val footer = node.footer?.words().orEmpty()
    val shown = node.children.filter { it.isVisible() }
    Column(modifier.fillMaxWidth()) {
        if (title.isNotEmpty()) Words(title, TypeRole.Headline, p.text, Modifier.padding(horizontal = Space.L.dp, vertical = Space.S.dp).semantics { heading() })
        CompositionLocalProvider(LocalPlace provides Place.Section) {
            Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(Radius.panel)).background(p.background), verticalArrangement = Arrangement.spacedBy(SEGMENT_GAP)) {
                for (n in shown) {
                    val ground = Modifier.fillMaxWidth().background(p.surface)
                    when {
                        n.hasOwnRows -> Node(n, Modifier.fillMaxWidth())
                        n.isRow -> Node(n, ground)
                        else -> Box(ground.padding(horizontal = Space.L.dp, vertical = Space.M.dp), propagateMinConstraints = false) { Node(n, Modifier.fillMaxWidth()) }
                    }
                }
            }
        }
        if (footer.isNotEmpty()) Words(footer, TypeRole.Detail, p.textSecondary, Modifier.padding(horizontal = Space.L.dp, vertical = Space.S.dp))
    }
}

/** Draws several rows of its own, so each needs its own ground. */
private val ScreenNode.hasOwnRows get() = this is ScreenNode.List || this is ScreenNode.Choice && style == ChoiceStyle.List
/** Comes with a row's own margins. */
private val ScreenNode.isRow
    get() = this is ScreenNode.Link || this is ScreenNode.Toggle || this is ScreenNode.Choice && style == ChoiceStyle.Menu ||
        this is ScreenNode.Button && role != ButtonRole.Primary && fill != Bind.Value(true)

@Composable
fun ToggleView(node: ScreenNode.Toggle, modifier: Modifier) {
    val act = LocalAct.current
    val on = LocalLive.current.bool(node.value)
    val feel = LocalHapticFeedback.current
    val turn = { to: Boolean ->
        feel.performHapticFeedback(if (to) HapticFeedbackType.ToggleOn else HapticFeedbackType.ToggleOff)
        act(node.action.with("value", to))
    }
    Tile(modifier.toggleable(on, role = Role.Switch, onValueChange = turn), inset = LocalPlace.current == Place.Section) {
        Titles(node.title.words(), node.detail?.words().orEmpty(), Modifier.weight(1f))
        Switch(on, null)
    }
}

@Suppress("DEPRECATION") // the one that takes its value from outside
@Composable
fun SliderView(node: ScreenNode.Slider, modifier: Modifier) {
    val act = LocalAct.current
    val p = LocalPalette.current
    val value = LocalLive.current.number(node.value)
    val min = node.min.number()
    val max = node.max.number()
    val step = node.step.number()
    val title = node.title.words()
    val shown = node.shown.words()
    val feel = LocalHapticFeedback.current
    // The thumb follows the finger; the core's answer comes a moment later.
    var held by remember { mutableStateOf<Double?>(null) }
    var sent by remember { mutableStateOf(value) }
    LaunchedEffect(value) { sent = value }
    Column(modifier) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(Space.M.dp)) {
            Words(title, TypeRole.Body, p.text, Modifier.weight(1f))
            Words(shown, TypeRole.Value, p.textSecondary)
        }
        Slider(
            value = (held ?: value).toFloat(),
            onValueChange = {
                val v = tidy((min + ((it - min) / step).roundToInt() * step).coerceIn(min, max), step)
                held = v
                if (v != sent) {
                    sent = v
                    feel.performHapticFeedback(HapticFeedbackType.SegmentFrequentTick)
                    act(node.action.with("value", v))
                }
            },
            onValueChangeFinished = { held = null },
            valueRange = min.toFloat()..max.toFloat(),
            modifier = Modifier.semantics {
                contentDescription = title
                stateDescription = shown
            },
        )
    }
}

/** A tenth is a tenth, not 0.30000000000000004. */
private fun tidy(value: Double, step: Double): Double = BigDecimal(value).setScale(BigDecimal(step.toString()).scale(), RoundingMode.HALF_UP).toDouble()

@Composable
fun NumberFieldView(node: ScreenNode.NumberField, modifier: Modifier) {
    val act = LocalAct.current
    val focus = LocalFocusManager.current
    val value = LocalLive.current.number(node.value)
    val min = node.min.number()
    val max = node.max.number()
    val step = node.step.number()
    val language = LocalLive.current.language
    val numbers = remember(language) { NumberFormat.getInstance(Locale.forLanguageTag(language)).apply { isGroupingUsed = false; maximumFractionDigits = 3 } }
    fun plain(v: Double) = numbers.format(tidy(v, step))
    var typing by remember { mutableStateOf<String?>(null) }
    fun finish() {
        val typed = typing?.let(::typedNumber)?.takeIf { it.isFinite() }
        typing = null
        if (typed != null && typed != value) act(node.action.with("value", tidy(typed.coerceIn(min, max), step)))
    }
    OutlinedTextField(
        value = typing ?: plain(value),
        onValueChange = { typing = it },
        modifier = modifier.fillMaxWidth().onFocusChanged { if (!it.isFocused) finish() },
        label = { Text(node.title.words()) },
        suffix = node.unit?.let { { Text(it.words()) } },
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal, imeAction = ImeAction.Done),
        keyboardActions = KeyboardActions(onDone = { focus.clearFocus() }),
        singleLine = true,
        shape = RoundedCornerShape(Radius.control),
    )
}

/** The keyboard's point or comma is that of the device, which needn't be this language's. */
private fun typedNumber(typed: String): Double? = typed.mapNotNull {
    when (it) {
        ',', '.', '\u066B' -> '.'
        '-', '\u2212' -> '-'
        else -> it.digitToIntOrNull()?.digitToChar()
    }
}.joinToString("").toDoubleOrNull()

@Composable
fun TextFieldView(node: ScreenNode.TextField, modifier: Modifier) {
    val act = LocalAct.current
    val focus = LocalFocusManager.current
    val value = LocalLive.current.text(node.value)
    var text by remember { mutableStateOf(value) }
    // The core answers every letter. While answers to earlier letters are still coming, they must not undo later ones.
    val awaited = remember { ArrayList<String>() }
    LaunchedEffect(value) {
        val i = awaited.indexOf(value)
        if (i >= 0) awaited.subList(0, i + 1).clear()
        else {
            awaited.clear()
            text = value
        }
    }
    OutlinedTextField(
        value = text,
        onValueChange = {
            if (it != text) {
                text = it
                awaited.add(it)
                act(node.action.with("value", it))
            }
        },
        modifier = modifier.fillMaxWidth(),
        label = { Text(node.title.words()) },
        placeholder = node.placeholder?.let { { Text(it.words()) } },
        keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences, imeAction = ImeAction.Done),
        keyboardActions = KeyboardActions(onDone = { focus.clearFocus() }),
        singleLine = true,
        shape = RoundedCornerShape(Radius.control),
    )
}
