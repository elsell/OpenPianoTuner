import { type Design, type Prop, type StateType, camel, pascal } from './model.ts';

const HEAD = '// Generated from design/. Change it there, then run `npm run generate`.\n';
const scalar: Record<string, string> = { text: 'String', bool: 'Bool', int: 'Int', number: 'Double', tone: 'Tone', icon: 'IconName' };
const stateType = (t: StateType) => (t === 'rows' ? '[Row]' : t === 'options' ? '[Option]' : scalar[t]);
const reserved = new Set(['none', 'repeat', 'switch', 'default', 'open', 'self', 'in', 'is', 'as', 'case', 'left', 'right', 'extension', 'operator', 'return', 'where', 'while', 'for', 'if', 'else', 'do', 'try', 'static', 'public', 'private', 'internal']);
const id = (s: string) => (reserved.has(s) ? '`' + s + '`' : s);
const cases = (w: string[]) => w.map(x => `    case ${id(camel(x))} = "${x}"`).join('\n');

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
  const key = `"${p.name}"`;
  const opt = p.optional || p.fallback !== undefined;
  const get = p.kind === 'rows' || (p.bound && p.kind !== 'words') ? `try c.${opt ? 'stateIfPresent' : 'state'}(${key})` : `try c.${opt ? 'decodeIfPresent' : 'decode'}(${propType(p).replace(/\?$/, '')}.self, forKey: .init(${key}))`;
  if (p.fallback === undefined) return get;
  if (p.kind === 'words' || p.kind === 'space') return `${get} ?? .${id(camel(String(p.fallback)))}`;
  if (p.kind === 'tone') return `${get} ?? .value(.${p.fallback})`;
  return `${get} ?? .value(${JSON.stringify(p.fallback)})`;
}

export function swift(d: Design, appTexts: string[]): string {
  const words = d.components.flatMap(c => c.props.filter(p => p.kind === 'words'));
  const prop = (path: string) => camel(path);
  return `${HEAD}
import Foundation
import Observation

enum Tone: String, Decodable { ${Object.keys(d.tokens.tones).map(t => `case ${t}`).join('; ')} }
enum Space: String, Decodable { ${Object.keys(d.tokens.space).map(t => `case ${id(t)}`).join('; ')} }
enum IconName: String, Decodable {
${cases(Object.keys(d.tokens.icons))}
}
enum ScreenId: String, Decodable, Identifiable {
${cases(d.screens.map(s => s.id))}
    var id: String { rawValue }
}
enum DrawingName: String, Decodable, CaseIterable {
${cases(d.drawings)}
}
${words.map(p => `enum ${p.type}: String, Decodable { ${p.words!.map(w => `case ${id(camel(w))}`).join('; ')} }`).join('\n')}

struct Row: Decodable, Identifiable, Equatable {
${Object.entries(d.rowFields).map(([k, t]) => `    let ${k}: ${scalar[t]}`).join('\n')}
}
struct Option: Decodable, Identifiable, Equatable {
    let id: String
    let title: String
    let detail: String?
}
/// The name of a text. What it says in the person's language comes from the core.
struct Named: Decodable { let text: String }
/// The texts the app itself asks for.
enum AppText: String {
${appTexts.map(t => `    case ${id(camel(t))} = "app-${t}"`).join('\n')}
}

enum StateKey: String, Decodable {
${d.state.map(s => `    case ${prop(s.path)} = "${s.path}"`).join('\n')}
}

/// Everything the core can show. One property for each value, so a view redraws only for what it reads.
@MainActor @Observable final class LiveState {
${d.state.map(s => `    var ${prop(s.path)}: ${stateType(s.type)} = ${{ text: '""', bool: 'false', int: '0', number: '0', tone: '.plain', icon: '.info', rows: '[]', options: '[]' }[s.type]}`).join('\n')}

    /// The language everything is worded in, which way it runs, and the texts of screens and apps in it.
    private(set) var language = "en"
    /// Whose rules numbers and dates follow, like es-US.
    private(set) var rules = "en"
    private(set) var rightToLeft = false
    private var texts: [String: String] = [:]

    func speak(_ json: Data) throws {
        let c = try JSONDecoder().decode(Texts.self, from: json)
        (language, rules, rightToLeft, texts) = (c.language, c.rules, c.rightToLeft, c.texts)
    }
    subscript(_ named: Named) -> String { texts[named.text] ?? "" }
    subscript(_ wording: Wording) -> String { switch wording { case .named(let n): self[n]; case .state(let key): text(key) } }
    /// One of the app's own, with what goes in the place of \`{graph}\`.
    func words(_ text: AppText, _ given: [String: String] = [:]) -> String {
        given.reduce(texts[text.rawValue] ?? "") { $0.replacingOccurrences(of: "{\\($1.key)}", with: $1.value) }
    }

    /// Takes the core's changes: a JSON object holding only the values that differ.
    func apply(_ json: Data) throws {
        let c = try JSONDecoder().decode(StateChanges.self, from: json)
${d.state.map(s => `        if let v = c.${prop(s.path)} { ${prop(s.path)} = v }`).join('\n')}
    }
${(['text', 'bool', 'number', 'tone', 'icon', 'rows', 'options'] as StateType[]).map(t => {
    const list = d.state.filter(s => s.type === t || (t === 'number' && s.type === 'int'));
    return `    func ${t}(_ key: StateKey) -> ${stateType(t)} {
        switch key {
${list.map(s => `        case .${prop(s.path)}: ${prop(s.path)}`).join('\n')}
        default: preconditionFailure("\\(key.rawValue) isn't ${t}")
        }
    }`;
  }).join('\n')}
}
private struct Texts: Decodable { let language: String; let rules: String; let rightToLeft: Bool; let texts: [String: String] }
private struct StateChanges: Decodable {
${d.state.map(s => `    let ${prop(s.path)}: ${stateType(s.type)}?`).join('\n')}
    enum CodingKeys: String, CodingKey {
${d.state.map(s => `        case ${prop(s.path)} = "${s.path}"`).join('\n')}
    }
}

enum ActionName: String, Codable {
${d.actions.map(a => `    case ${camel(a.name)} = "${a.name}"`).join('\n')}
}
enum Argument: Codable, Equatable {
    case text(String), number(Double), bool(Bool)
    init(from decoder: Decoder) throws {
        let c = try decoder.singleValueContainer()
        if let v = try? c.decode(Bool.self) { self = .bool(v) } else if let v = try? c.decode(Double.self) { self = .number(v) } else { self = .text(try c.decode(String.self)) }
    }
    func encode(to encoder: Encoder) throws {
        var c = encoder.singleValueContainer()
        switch self { case .text(let v): try c.encode(v); case .number(let v): try c.encode(v); case .bool(let v): try c.encode(v) }
    }
}
/// What a control asks for, with the values the screen wrote down for it.
struct ActionCall: Decodable, Equatable {
    let name: ActionName
    var arguments: [String: Argument]
    init(_ name: ActionName, _ arguments: [String: Argument] = [:]) { self.name = name; self.arguments = arguments }
    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: AnyKey.self)
        name = try c.decode(ActionName.self, forKey: .init("do"))
        arguments = try Dictionary(uniqueKeysWithValues: c.allKeys.filter { $0.stringValue != "do" }.map { ($0.stringValue, try c.decode(Argument.self, forKey: $0)) })
    }
    func with(_ name: String, _ value: Argument) -> ActionCall { var a = self; if a.arguments[name] == nil { a.arguments[name] = value }; return a }
    /// How the core takes it.
    var json: String {
        var all = arguments; all["do"] = .text(name.rawValue)
        return String(decoding: try! JSONEncoder().encode(all), as: UTF8.self)
    }
}

/// A value written in the screen, or one read from live state.
enum Bind<Value: Decodable>: Decodable {
    case value(Value), state(StateKey)
    init(from decoder: Decoder) throws {
        if let c = try? decoder.container(keyedBy: AnyKey.self), c.contains(.init("state")) { self = .state(try c.decode(StateKey.self, forKey: .init("state"))) }
        else { self = .value(try decoder.singleValueContainer().decode(Value.self)) }
    }
}
/// Words: a fixed text of the screen, or live state.
enum Wording: Decodable {
    case named(Named), state(StateKey)
    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: AnyKey.self)
        self = c.contains(.init("state")) ? .state(try c.decode(StateKey.self, forKey: .init("state"))) : .named(try Named(from: decoder))
    }
}
struct Condition: Decodable { let state: StateKey; let not: Bool?
    @MainActor func holds(_ live: LiveState) -> Bool { live.bool(state) != (not ?? false) }
}
enum Options: Decodable {
    struct Fixed: Decodable { let id: String; let title: Named; let detail: Named? }
    case fixed([Fixed]), state(StateKey)
    init(from decoder: Decoder) throws {
        if let c = try? decoder.container(keyedBy: AnyKey.self) { self = .state(try c.decode(StateKey.self, forKey: .init("state"))) }
        else { self = .fixed(try decoder.singleValueContainer().decode([Fixed].self)) }
    }
}
struct AnyKey: CodingKey {
    let stringValue: String; var intValue: Int? { nil }
    init(_ s: String) { stringValue = s }
    init?(stringValue: String) { self.stringValue = stringValue }
    init?(intValue: Int) { nil }
}
private extension KeyedDecodingContainer where Key == AnyKey {
    func state(_ name: String) throws -> StateKey { try nestedContainer(keyedBy: AnyKey.self, forKey: .init(name)).decode(StateKey.self, forKey: .init("state")) }
    func stateIfPresent(_ name: String) throws -> StateKey? { contains(.init(name)) ? try state(name) : nil }
}

/// What every component has.
struct NodeBase: Decodable { let id: String; let visible: Condition?; let grow: Double?; let yields: Int? }

${d.components.map(c => `/// ${c.about}
struct ${pascal(c.name)}Node: Decodable {
    let base: NodeBase
${c.props.map(p => `    let ${id(p.name)}: ${propType(p)}`).join('\n')}${[...c.slots, ...(c.children ? ['children'] : [])].map(s => `\n    let ${s}: [ScreenNode]`).join('')}
    init(from decoder: Decoder) throws {
        base = try NodeBase(from: decoder)
        let c = try decoder.container(keyedBy: AnyKey.self)
${[...c.props.map(p => `        ${id(p.name)} = ${decode(p)}`), ...[...c.slots, ...(c.children ? ['children'] : [])].map(s => `        ${s} = try c.decode([ScreenNode].self, forKey: .init("${s}"))`)].join('\n')}
    }
}`).join('\n')}

/// Anything a screen can hold. Draw it with a switch that has no default, so a new component stops the build until it is drawn.
indirect enum ScreenNode: Decodable, Identifiable {
${d.components.map(c => `    case ${c.name}(${pascal(c.name)}Node)`).join('\n')}
    init(from decoder: Decoder) throws {
        let type = try decoder.container(keyedBy: AnyKey.self).decode(String.self, forKey: .init("type"))
        switch type {
${d.components.map(c => `        case "${c.name}": self = .${c.name}(try ${pascal(c.name)}Node(from: decoder))`).join('\n')}
        default: throw DecodingError.dataCorrupted(.init(codingPath: decoder.codingPath, debugDescription: "no component \\(type)"))
        }
    }
    var base: NodeBase {
        switch self {
${d.components.map(c => `        case .${c.name}(let n): n.base`).join('\n')}
        }
    }
    nonisolated var id: String { base.id }
}

enum ScreenLayout: String, Decodable { case fixed, scroll, form }
enum ScreenOpening: String, Decodable { case tab, page, sheet, halfSheet }
struct Screen: Decodable, Identifiable {
    let id: ScreenId
    let title: Wording
    let subtitle: Wording?
    let titleOpens: ScreenId?
    let layout: ScreenLayout
    let live: Bool
    let opensAs: ScreenOpening
    let toolbar: [ScreenNode]
    let bar: [ScreenNode]
    /// Stays in sight while the body scrolls under it.
    let top: [ScreenNode]
    let body: [ScreenNode]
}
struct AppTab: Decodable, Identifiable { let screen: ScreenId; let title: Named; let icon: IconName; var id: String { screen.rawValue } }
/// A part of the app with tabs of its own, and the button that leads out of it again.
struct AppArea: Decodable, Identifiable { let id: String; let leave: ScreenNode?; let tabs: [AppTab] }
struct AppMap: Decodable {
    let start: ScreenId
    let areas: [AppArea]
    func area(of tab: ScreenId) -> AppArea { areas.first { $0.tabs.contains { $0.screen == tab } }! }
}
/// Every screen, as the app came with them or with newer ones in place of some.
struct Pack: Decodable {
    let app: AppMap
    private(set) var screens: [Screen]
    func screen(_ id: ScreenId) -> Screen { screens.first { $0.id == id }! }
    /// Takes the screens the core sends, a JSON list, in place of its own. Strict: anything this app doesn't know is an error.
    func with(_ newer: String) throws -> Pack {
        let newer = try JSONDecoder().decode([Screen].self, from: Data(newer.utf8))
        var all = self
        all.screens = screens.map { own in newer.first { $0.id == own.id } ?? own }
        return all
    }
}
`;
}

export function swiftTokens(d: Design): string {
  const hex = (h: string) => `0x${h.slice(1)}`;
  const weight: Record<number, string> = { 400: 'regular', 500: 'medium', 600: 'semibold', 700: 'bold' };
  const names = Object.keys(d.tokens.colors);
  return `${HEAD}
import SwiftUI
import UIKit

/// The only colours in the app.
enum Palette {
${Object.entries(d.tokens.colors).map(([k, [l, dk]]) => `    static let ${k} = dynamic(${hex(l)}, ${hex(dk)})`).join('\n')}
    /// Drawings from the core name colours by position.
    static let all: [Color] = [${names.join(', ')}]
    private static func dynamic(_ light: UInt32, _ dark: UInt32) -> Color {
        Color(uiColor: UIColor { $0.userInterfaceStyle == .dark ? UIColor(hex: dark) : UIColor(hex: light) })
    }
}
private extension UIColor {
    convenience init(hex: UInt32) { self.init(red: CGFloat(hex >> 16 & 255) / 255, green: CGFloat(hex >> 8 & 255) / 255, blue: CGFloat(hex & 255) / 255, alpha: 1) }
}
extension Tone {
    var color: Color {
        switch self {
${Object.entries(d.tokens.tones).map(([k, v]) => `        case .${k}: Palette.${v}`).join('\n')}
        }
    }
}
extension Space {
    var points: CGFloat {
        switch self {
${Object.entries(d.tokens.space).map(([k, v]) => `        case .${id(k)}: ${v}`).join('\n')}
        }
    }
}
enum Radius { ${Object.entries(d.tokens.radius).map(([k, v]) => `static let ${k}: CGFloat = ${v}`).join('; ')} }
enum Touch { static let least: CGFloat = ${d.tokens.touch} }

/// Text roles, on the system's own text styles so the reader's size setting works.
enum TypeRole: Int, CaseIterable {
    case ${Object.keys(d.tokens.type).join(', ')}
    var font: Font {
        switch self {
${Object.entries(d.tokens.type).map(([k, v]) => `        case .${k}: ${v.fits ? `.system(size: ${v.size}, weight: .${weight[v.weight]})` : `.system(.${v.ios}, weight: .${weight[v.weight]})`}${v.digits ? '.monospacedDigit()' : ''}`).join('\n')}
        }
    }
    /// The largest size of a role that shrinks to fit, or the size a drawing starts from.
    var points: CGFloat {
        switch self {
${Object.entries(d.tokens.type).map(([k, v]) => `        case .${k}: ${v.size}`).join('\n')}
        }
    }
}
extension IconName {
    var symbol: String {
        switch self {
${Object.entries(d.tokens.icons).map(([k, v]) => `        case .${camel(k)}: "${v[0]}"`).join('\n')}
        }
    }
}
`;
}
