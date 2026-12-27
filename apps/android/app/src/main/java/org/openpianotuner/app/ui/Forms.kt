package org.openpianotuner.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberDatePickerState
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
import androidx.compose.ui.platform.LocalDensity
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
import org.openpianotuner.app.generated.AppText
import org.openpianotuner.app.generated.Bind
import org.openpianotuner.app.generated.ButtonRole
import org.openpianotuner.app.generated.ChoiceStyle
import org.openpianotuner.app.generated.IconName
import org.openpianotuner.app.generated.LocalPalette
import org.openpianotuner.app.generated.Radius
import org.openpianotuner.app.generated.ScreenNode
import org.openpianotuner.app.generated.Space
import org.openpianotuner.app.generated.TextFieldKind
import org.openpianotuner.app.generated.Tone
import org.openpianotuner.app.generated.TypeRole
import org.openpianotuner.app.generated.color
import org.openpianotuner.app.generated.dp
import java.math.BigDecimal
import java.math.RoundingMode
import java.text.NumberFormat
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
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
    get() = this is ScreenNode.Link || this is ScreenNode.DateField || this is ScreenNode.Toggle || this is ScreenNode.Choice && style == ChoiceStyle.Menu ||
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
    val rules = LocalLive.current.rules
    val numbers = remember(rules) { NumberFormat.getInstance(Locale.forLanguageTag(rules)).apply { isGroupingUsed = false; maximumFractionDigits = 3 } }
    fun plain(v: Double) = numbers.format(tidy(v, step))
    var typing by remember { mutableStateOf<String?>(null) }
    fun finish() {
        val typed = typing?.let(::typedNumber)?.takeIf { it.isFinite() }
        typing = null
        if (typed != null && typed != value) act(node.action.with("value", tidy(typed.coerceIn(min, max), step)))
    }
    OutlinedTextField(
        value = typing ?: plain(value),
        onValueChange = {
            typing = it
            // What can be meant already counts while it is typed, so that a button pressed next goes by what is seen here.
            val typed = typedNumber(it)?.takeIf { n -> n.isFinite() && n in min..max }
            if (typed != null && typed != value) act(node.action.with("value", tidy(typed, step)))
        },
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
    val long = node.long.holds()
    val search = node.kind == TextFieldKind.Search
    var typing by remember { mutableStateOf(false) }
    val rows = node.rows?.takeIf { typing }?.let { LocalLive.current.rows(it) }.orEmpty()
    // The keyboard would cover what comes in under the field, and may come only after it.
    val below = remember { BringIntoViewRequester() }
    val keyboard = WindowInsets.ime.getBottom(LocalDensity.current)
    LaunchedEffect(rows.size, keyboard) { if (rows.isNotEmpty()) below.bringIntoView() }
    Column(modifier) {
        OutlinedTextField(
            value = text,
            onValueChange = {
                if (it != text) {
                    text = it
                    awaited.add(it)
                    act(node.action.with("value", it))
                }
            },
            modifier = Modifier.fillMaxWidth().onFocusChanged { typing = it.isFocused },
            label = { Text(node.title.words()) },
            placeholder = node.placeholder?.let { { Text(it.words()) } },
            keyboardOptions = KeyboardOptions(
                capitalization = when (node.kind) {
                    TextFieldKind.Plain -> KeyboardCapitalization.Sentences
                    TextFieldKind.Name, TextFieldKind.Address -> KeyboardCapitalization.Words
                    TextFieldKind.Code -> KeyboardCapitalization.Characters
                    TextFieldKind.Phone, TextFieldKind.Email, TextFieldKind.Search -> KeyboardCapitalization.None
                },
                keyboardType = when (node.kind) {
                    TextFieldKind.Phone -> KeyboardType.Phone
                    TextFieldKind.Email -> KeyboardType.Email
                    else -> KeyboardType.Text
                },
                imeAction = if (long) ImeAction.Default else if (search) ImeAction.Search else ImeAction.Done,
            ),
            keyboardActions = KeyboardActions(onDone = { focus.clearFocus() }, onSearch = { focus.clearFocus() }),
            singleLine = !long,
            minLines = if (long) 2 else 1,
            maxLines = if (long) 12 else 1,
            shape = RoundedCornerShape(Radius.control),
        )
        Column(Modifier.bringIntoViewRequester(below)) {
            for (r in rows) {
                Tile(onClick = { node.pick?.let { act(it.with("id", r.id)) }; focus.clearFocus() }, role = Role.Button, inset = false) {
                    Titles(r.title, r.detail, Modifier.weight(1f), if (r.tone == Tone.Plain) LocalPalette.current.text else r.tone.color(LocalPalette.current))
                }
            }
        }
    }
}

/** A day. Android's own calendar opens over the form, and has the button that takes the day away. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DateFieldView(node: ScreenNode.DateField, modifier: Modifier) {
    val act = LocalAct.current
    val live = LocalLive.current
    val value = live.text(node.value)
    // The calendar counts in milliseconds of UTC, so that a day is the same one everywhere.
    val day = remember(value) { runCatching { LocalDate.parse(value) }.getOrNull() }
    val written = remember(value, live.rules) { day?.format(DateTimeFormatter.ofLocalizedDate(FormatStyle.MEDIUM).withLocale(Locale.forLanguageTag(live.rules))) }
    var open by remember { mutableStateOf(false) }
    Tile(modifier, onClick = { open = true }, role = Role.Button, inset = LocalPlace.current == Place.Section) {
        Titles(node.title.words(), written ?: node.empty.words(), Modifier.weight(1f))
        Symbol(IconName.Calendar, tint = LocalPalette.current.textSecondary)
    }
    if (!open) return
    val state = rememberDatePickerState((day ?: LocalDate.now()).toEpochDay() * MILLIS_IN_A_DAY)
    fun pick(text: String) {
        open = false
        act(node.action.with("value", text))
    }
    DatePickerDialog(
        onDismissRequest = { open = false },
        confirmButton = { TextButton({ state.selectedDateMillis?.let { pick(LocalDate.ofEpochDay(it / MILLIS_IN_A_DAY).toString()) } }) { Text(live.words(AppText.Done)) } },
        dismissButton = { if (day != null) TextButton({ pick("") }) { Text(live.words(AppText.Clear)) } },
    ) { DatePicker(state) }
}
private const val MILLIS_IN_A_DAY = 86_400_000L
