import { type Design, type Prop, type StateType, camel, pascal } from './model.ts';

const HEAD = '// Generated from design/. Change it there, then run `npm run generate`.\n';
const scalar: Record<string, string> = { text: 'String', bool: 'Boolean', int: 'Int', number: 'Double', tone: 'Tone', icon: 'IconName' };
const stateType = (t: StateType) => (t === 'rows' ? 'List<Row>' : t === 'options' ? 'List<Option>' : scalar[t]);
const read: Record<string, string> = { text: 'text', bool: 'bool', int: 'int', number: 'number', tone: 'word(Tone.entries)', icon: 'word(IconName.entries)' };
const enumOf = (name: string, w: string[]) => `enum class ${name}(override val word: String) : Word { ${w.map(x => `${pascal(x)}("${x}")`).join(', ')} }`;

function propType(p: Prop): string {
  const base = (() => {
    switch (p.kind) {
      case 'words': return p.type!;
      case 'space': return 'Space';
      case 'action': return 'ActionCall';
      case 'screen': return 'ScreenId';
      case 'drawing': return 'DrawingName';
      case 'rows': return 'StateKey';
      case 'options': return 'Options';
      case 'text': return p.code ? 'String' : p.bound ? 'StateKey' : 'Wording';
      default: return p.bound ? 'StateKey' : `Bind<${scalar[p.kind]}>`;
    }
  })();
  return base + (p.optional ? '?' : '');
}
function decode(p: Prop): string {
  const fn = (() => {
    switch (p.kind) {
      case 'words': return `it.word(${p.type}.entries)`;
      case 'space': return 'it.word(Space.entries)';
      case 'action': return 'ActionCall.from(it)';
      case 'screen': return 'it.word(ScreenId.entries)';
      case 'drawing': return 'it.word(DrawingName.entries)';
      case 'rows': return 'it.key()';
      case 'options': return 'Options.from(it)';
      case 'text': return p.code ? 'it.text()' : p.bound ? 'it.key()' : 'Wording.from(it)';
      default: return p.bound ? 'it.key()' : `it.bind { v -> v.${read[p.kind].includes('(') ? read[p.kind] : read[p.kind] + '()'} }`;
    }
  })();
  if (!p.optional && p.fallback === undefined) return `o.need("${p.name}").let { ${fn} }`;
  const get = `o["${p.name}"]?.let { ${fn} }`;
  if (p.fallback === undefined) return get;
  if (p.kind === 'words') return `${get} ?: ${p.type}.${pascal(String(p.fallback))}`;
  if (p.kind === 'space') return `${get} ?: Space.${pascal(String(p.fallback))}`;
  if (p.kind === 'tone') return `${get} ?: Bind.Value(Tone.${pascal(String(p.fallback))})`;
  return `${get} ?: Bind.Value(${p.kind === 'number' ? Number(p.fallback).toFixed(3) : JSON.stringify(p.fallback)})`;
}

export function kotlin(d: Design, appTexts: string[]): string {
  const words = d.components.flatMap(c => c.props.filter(p => p.kind === 'words'));
  const slots = (c: Design['components'][0]) => [...c.slots, ...(c.children ? ['children'] : [])];
  const zero = { text: '""', bool: 'false', int: '0', number: '0.0', tone: 'Tone.Plain', icon: 'IconName.Info', rows: 'emptyList<Row>()', options: 'emptyList<Option>()' };
  return `${HEAD}
@file:Suppress("EnumEntryName", "unused")
package org.openpianotuner.app.generated

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.double
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

interface Word { val word: String }
${enumOf('Tone', Object.keys(d.tokens.tones))}
${enumOf('Space', Object.keys(d.tokens.space))}
${enumOf('IconName', Object.keys(d.tokens.icons))}
${enumOf('ScreenId', d.screens.map(s => s.id))}
${enumOf('DrawingName', d.drawings)}
${words.map(p => enumOf(p.type!, p.words!)).join('\n')}
enum class ScreenLayout(override val word: String) : Word { Fixed("fixed"), Scroll("scroll"), Form("form") }
enum class ScreenOpening(override val word: String) : Word { Tab("tab"), Page("page"), Sheet("sheet"), HalfSheet("halfSheet") }

data class Row(${Object.entries(d.rowFields).map(([k, t]) => `val ${k}: ${scalar[t]}`).join(', ')})
data class Option(val id: String, val title: String, val detail: String?)
/** The name of a text. What it says in the person's language comes from the core. */
data class Named(val text: String)
/** The texts the app itself asks for. */
enum class AppText(override val word: String) : Word { ${appTexts.map(t => `${pascal(t)}("app-${t}")`).join(', ')} }

enum class StateKey(override val word: String) : Word {
${d.state.map(s => `    ${pascal(s.path)}("${s.path}"),`).join('\n')}
}

/** Everything the core can show. One observable for each value, so only what reads it is drawn again. */
@Stable
class LiveState {
${d.state.map(s => `    var ${camel(s.path)}: ${stateType(s.type)} by mutableStateOf(${zero[s.type]})`).join('\n')}

    /** The language everything is worded in, which way it runs, and the texts of screens and apps in it. */
    var language by mutableStateOf("en")
        private set
    /** Whose rules numbers and dates follow, like es-US. */
    var rules by mutableStateOf("en")
        private set
    var rightToLeft by mutableStateOf(false)
        private set
    private var texts by mutableStateOf(emptyMap<String, String>())

    fun speak(json: String) {
        val o = Json.parseToJsonElement(json).jsonObject
        language = o.need("language").text()
        rules = o.need("rules").text()
        rightToLeft = o.need("rightToLeft").bool()
        texts = o.need("texts").jsonObject.mapValues { it.value.text() }
    }
    fun words(named: Named): String = texts[named.text].orEmpty()
    /** One of the app's own, with what goes in the place of \`{graph}\`. */
    fun words(text: AppText, vararg given: Pair<String, String>): String = given.fold(texts[text.word].orEmpty()) { t, (name, value) -> t.replace("{$name}", value) }

    /** Takes the core's changes: a JSON object holding only the values that differ. */
    fun apply(json: String) {
        for ((k, v) in Json.parseToJsonElement(json).jsonObject) set(k, v)
    }
    private fun set(key: String, v: JsonElement) {
        when (key) {
${d.state.map(s => `            "${s.path}" -> ${camel(s.path)} = ${s.type === 'rows' ? 'v.jsonArray.map { it.row() }' : s.type === 'options' ? 'v.jsonArray.map { it.option() }' : `v.${read[s.type].includes('(') ? read[s.type] : read[s.type] + '()'}`}`).join('\n')}
            else -> error("no live state called $key")
        }
    }
${(['text', 'bool', 'number', 'tone', 'icon', 'rows', 'options'] as StateType[]).map(t => {
    const list = d.state.filter(s => s.type === t);
    return `    fun ${t}(key: StateKey): ${stateType(t)} = when (key) {
${list.map(s => `        StateKey.${pascal(s.path)} -> ${camel(s.path)}`).join('\n')}
        else -> error("\${key.word} isn't ${t}")
    }`;
  }).join('\n')}
}

enum class ActionName(override val word: String) : Word {
${d.actions.map(a => `    ${pascal(a.name)}("${a.name}"),`).join('\n')}
}
/** What a control asks for, with the values the screen wrote down for it. */
data class ActionCall(val name: ActionName, val arguments: Map<String, JsonPrimitive> = emptyMap()) {
    fun with(name: String, value: String) = add(name, JsonPrimitive(value))
    fun with(name: String, value: Double) = add(name, JsonPrimitive(value))
    fun with(name: String, value: Boolean) = add(name, JsonPrimitive(value))
    private fun add(name: String, value: JsonPrimitive) = if (name in arguments) this else copy(arguments = arguments + (name to value))
    /** How the core takes it. */
    val json: String get() = JsonObject(arguments + ("do" to JsonPrimitive(name.word))).toString()
    companion object {
        fun from(e: JsonElement) = ActionCall(e.jsonObject.need("do").word(ActionName.entries), e.jsonObject.filterKeys { it != "do" }.mapValues { it.value.jsonPrimitive })
    }
}

/** A value written in the screen, or one read from live state. */
sealed interface Bind<out T> {
    data class Value<T>(val value: T) : Bind<T>
    data class State(val key: StateKey) : Bind<Nothing>
}
/** Words: a fixed text of the screen, or live state. */
sealed interface Wording {
    data class Fixed(val named: Named) : Wording
    data class State(val key: StateKey) : Wording
    companion object { fun from(e: JsonElement): Wording = if ("state" in e.jsonObject) State(e.key()) else Fixed(e.named()) }
}
data class Condition(val key: StateKey, val not: Boolean) { fun holds(live: LiveState) = live.bool(key) != not }
sealed interface Options {
    data class One(val id: String, val title: Named, val detail: Named?)
    data class Fixed(val list: List<One>) : Options
    data class State(val key: StateKey) : Options
    companion object { fun from(e: JsonElement): Options = if (e is JsonArray) Fixed(e.map { it.jsonObject.let { o -> One(o.need("id").text(), o.need("title").named(), o["detail"]?.named()) } }) else State(e.key()) }
}

/** Anything a screen can hold. Draw it with a \`when\` that has no \`else\`, so a new component stops the build until it is drawn. */
sealed interface ScreenNode {
    val id: String
    val visible: Condition?
    val grow: Double?
    /** When a fixed screen can't fit, the highest leave first. */
    val yields: Int
${d.components.map(c => `
    /** ${c.about} */
    data class ${pascal(c.name)}(
        override val id: String, override val visible: Condition?, override val grow: Double?, override val yields: Int,
${[...c.props.map(p => `        val ${p.name}: ${propType(p)},`), ...slots(c).map(s => `        val ${s}: kotlin.collections.List<ScreenNode>,`)].join('\n')}
    ) : ScreenNode`).join('\n')}

    companion object {
        fun from(e: JsonElement): ScreenNode {
            val o = e.jsonObject
            val id = o.need("id").text()
            val visible = o["visible"]?.let { Condition(it.key(), it.jsonObject["not"]?.bool() ?: false) }
            val grow = o["grow"]?.number()
            val yields = o["yields"]?.int() ?: 0
            return when (val type = o.need("type").text()) {
${d.components.map(c => `                "${c.name}" -> ${pascal(c.name)}(
                    id, visible, grow, yields,
${[...c.props.map(p => `                    ${p.name} = ${decode(p)},`), ...slots(c).map(s => `                    ${s} = o.need("${s}").jsonArray.map(::from),`)].join('\n')}
                )`).join('\n')}
                else -> error("no component $type")
            }
        }
    }
}

data class Screen(
    val id: ScreenId, val title: Wording, val subtitle: Wording?, val titleOpens: ScreenId?, val layout: ScreenLayout, val live: Boolean,
    val opensAs: ScreenOpening, val toolbar: List<ScreenNode.Button>, val bar: List<ScreenNode>, val top: List<ScreenNode>, val body: List<ScreenNode>,
)
data class AppTab(val screen: ScreenId, val title: Named, val icon: IconName)
/** A part of the app with tabs of its own, and the button that leads out of it again. */
data class AppArea(val id: String, val leave: ScreenNode.Button?, val tabs: List<AppTab>)
/** Every screen, as the app came with them or with newer ones in place of some. */
class Pack private constructor(val start: ScreenId, private val areas: List<AppArea>, private val screens: Map<ScreenId, Screen>) {
    fun screen(id: ScreenId) = screens.getValue(id)
    fun area(tab: ScreenId) = areas.first { a -> a.tabs.any { it.screen == tab } }
    /** Takes the screens the core sends, a JSON list, in place of its own. Strict: anything this app doesn't know is an error. */
    fun with(newer: String) = Pack(start, areas, screens + screens(Json.parseToJsonElement(newer).jsonArray))
    companion object {
        fun from(json: String): Pack {
            val o = Json.parseToJsonElement(json).jsonObject
            val app = o.need("app").jsonObject
            return Pack(
                app.need("start").word(ScreenId.entries),
                app.need("areas").jsonArray.map { it.jsonObject }.map { a ->
                    val tabs = a.need("tabs").jsonArray.map { it.jsonObject }.map { AppTab(it.need("screen").word(ScreenId.entries), it.need("title").named(), it.need("icon").word(IconName.entries)) }
                    AppArea(a.need("id").text(), a["leave"]?.let { ScreenNode.from(it) as ScreenNode.Button }, tabs)
                },
                screens(o.need("screens").jsonArray),
            )
        }
        private fun screens(all: JsonArray) = all.map { it.jsonObject }.map { s ->
            Screen(
                s.need("id").word(ScreenId.entries), Wording.from(s.need("title")), s["subtitle"]?.let(Wording::from), s["titleOpens"]?.word(ScreenId.entries),
                s.need("layout").word(ScreenLayout.entries), s.need("live").bool(), s.need("opensAs").word(ScreenOpening.entries),
                s.need("toolbar").jsonArray.map { ScreenNode.from(it) as ScreenNode.Button }, s.need("bar").jsonArray.map(ScreenNode::from), s.need("top").jsonArray.map(ScreenNode::from), s.need("body").jsonArray.map(ScreenNode::from),
            )
        }.associateBy { it.id }
    }
}

private fun JsonObject.need(name: String): JsonElement = this[name] ?: error("missing $name")
private fun JsonElement.text() = jsonPrimitive.also { require(it.isString) }.content
private fun JsonElement.bool() = jsonPrimitive.boolean
private fun JsonElement.int() = jsonPrimitive.int
private fun JsonElement.number() = jsonPrimitive.double
private fun <T : Word> JsonElement.word(all: List<T>): T = text().let { w -> all.firstOrNull { it.word == w } ?: error("no word $w") }
private fun JsonElement.named() = Named(jsonObject.need("text").text())
private fun JsonElement.key(): StateKey = jsonObject.need("state").word(StateKey.entries)
private fun <T> JsonElement.bind(value: (JsonElement) -> T): Bind<T> = if (this is JsonObject) Bind.State(key()) else Bind.Value(value(this))
private fun JsonElement.option() = jsonObject.let { Option(it.need("id").text(), it.need("title").text(), it["detail"]?.text()) }
private fun JsonElement.row() = jsonObject.let { Row(${Object.entries(d.rowFields).map(([k, t]) => `it.need("${k}").${read[t].includes('(') ? read[t] : read[t] + '()'}`).join(', ')}) }
`;
}

export function kotlinTokens(d: Design): string {
  const hex = (h: string) => `Color(0xFF${h.slice(1)})`;
  const names = Object.keys(d.tokens.colors);
  const compose: Record<number, string> = { 400: 'Normal', 500: 'Medium', 600: 'SemiBold', 700: 'Bold' };
  return `${HEAD}
package org.openpianotuner.app.generated

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** The only colours in the app. */
class Palette(${names.map(n => `val ${n}: Color`).join(', ')}) {
    /** Drawings from the core name colours by position. */
    val all: List<Color> = listOf(${names.join(', ')})
    companion object {
        val light = Palette(${names.map(n => hex(d.tokens.colors[n][0])).join(', ')})
        val dark = Palette(${names.map(n => hex(d.tokens.colors[n][1])).join(', ')})
    }
}
val LocalPalette = staticCompositionLocalOf { Palette.light }

fun Tone.color(p: Palette): Color = when (this) {
${Object.entries(d.tokens.tones).map(([k, v]) => `    Tone.${pascal(k)} -> p.${v}`).join('\n')}
}
val Space.dp: Dp get() = when (this) {
${Object.entries(d.tokens.space).map(([k, v]) => `    Space.${pascal(k)} -> ${v}.dp`).join('\n')}
}
object Radius { ${Object.entries(d.tokens.radius).map(([k, v]) => `val ${k} = ${v}.dp`).join('; ')} }
object Touch { val least = ${Math.max(48, d.tokens.touch)}.dp } // Android's own least size is 48

/** Text roles, on Material's own type scale. \`size\` is what drawings and shrink-to-fit text start from. */
enum class TypeRole(val size: Float, val weight: FontWeight, val digits: Boolean) {
${Object.entries(d.tokens.type).map(([k, v]) => `    ${pascal(k)}(${v.size}f, FontWeight.${compose[v.weight]}, ${!!v.digits}),`).join('\n')};
    val style: TextStyle @Composable @ReadOnlyComposable get() = MaterialTheme.typography.of(this).copy(fontWeight = weight, fontFeatureSettings = if (digits) "tnum" else null)
}
private fun Typography.of(role: TypeRole): TextStyle = when (role) {
${Object.entries(d.tokens.type).map(([k, v]) => `    TypeRole.${pascal(k)} -> ${v.android}`).join('\n')}
}
/** Material Symbols names. */
val IconName.symbol: String get() = when (this) {
${Object.entries(d.tokens.icons).map(([k, v]) => `    IconName.${pascal(k)} -> "${v[1]}"`).join('\n')}
}
`;
}
