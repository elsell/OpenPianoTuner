import { type Design, type StateType, pascal } from './model.ts';

const snake = (s: string) => s.replace(/[A-Z]/g, c => '_' + c.toLowerCase());
const words = new Set(['type', 'move', 'match', 'where', 'loop', 'in', 'ref', 'self', 'use', 'mod', 'fn', 'as', 'box', 'final', 'yield', 'try', 'do']);
const field = (s: string) => { const f = snake(s); return words.has(f) ? `r#${f}` : f; };
const scalar: Record<string, string> = { text: 'String', bool: 'bool', int: 'i64', number: 'f64', tone: 'Tone', icon: 'Icon' };
const stateType = (t: StateType) => (t === 'rows' ? 'Vec<Row>' : t === 'options' ? 'Vec<Choice>' : scalar[t]);
const wordEnum = (name: string, about: string, w: string[]) => `/// ${about}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ${name} {
${w.map((x, i) => `    ${i ? '' : '#[default]\n    '}${pascal(x)},`).join('\n')}
}
impl ${name} {
    pub const ALL: [${name}; ${w.length}] = [${w.map(x => `${name}::${pascal(x)}`).join(', ')}];
    pub fn word(self) -> &'static str {
        match self {
${w.map(x => `            ${name}::${pascal(x)} => "${x}",`).join('\n')}
        }
    }
    pub fn from_word(word: &str) -> Option<${name}> {
        ${name}::ALL.into_iter().find(|v| v.word() == word)
    }
}`;

export function rust(d: Design, fits: string, hash: string): string {
  const groups = [...new Set(d.state.map(s => s.group))];
  const of = (g: string) => d.state.filter(s => s.group === g);
  const argType: Record<string, string> = { text: 'String', number: 'f64', int: 'i64', bool: 'bool', screen: 'Screen' };
  const argRead: Record<string, string> = { text: 'text', number: 'number', int: 'int', bool: 'boolean', screen: 'screen' };
  return `// Generated from design/. Change it there, then run \`npm run generate\`.
#![cfg_attr(rustfmt, rustfmt_skip)]
//! The live state every screen can show, and every action a control can ask for.

use crate::json::{Args, Object, write_value};

${wordEnum('Tone', 'What a value means, which is the only way to give it a colour.', Object.keys(d.tokens.tones))}
${wordEnum('Icon', 'The icons a control can carry.', Object.keys(d.tokens.icons))}
${wordEnum('Area', 'The parts of the app, each with tabs of its own.', d.app.areas.map(a => a.id))}
${wordEnum('Screen', 'Every screen.', d.screens.map(s => s.id))}
impl Screen {
    /// Which part of the app it is a tab of, if it is one.
    pub fn area(self) -> Option<Area> {
        match self {
${d.app.areas.map(a => `            ${a.tabs.map(t => `Screen::${pascal(t.screen)}`).join(' | ')} => Some(Area::${pascal(a.id)}),`).join('\n')}
            _ => None,
        }
    }
    /// It opens over what is there, to be closed again.
    pub fn is_sheet(self) -> bool {
        matches!(self, ${d.screens.filter(s => s.opensAs === 'sheet' || s.opensAs === 'halfSheet').map(s => `Screen::${pascal(s.id)}`).join(' | ')})
    }
    /// It listens to the piano, so it only ever changes with the app.
    pub fn is_live(self) -> bool {
        matches!(self, ${d.screens.filter(s => s.live).map(s => `Screen::${pascal(s.id)}`).join(' | ')})
    }
}
/// What a pack of newer screens has to say to be for this app, and what the screens and words are that it came with (design/src/pack.ts).
pub const FITS: &str = "${fits}";
pub const HASH: &str = "${hash}";
/// What a screen can name: components, actions and live values, by the field that names them.
pub const NAMES: [(&str, &[&str]); 3] = [
${([['type', d.components.map(c => c.name)], ['do', d.actions.map(a => a.name)], ['state', d.state.map(s => s.path)]] as [string, string[]][]).map(([k, all]) => `    ("${k}", &[${all.map(n => `"${n}"`).join(', ')}]),`).join('\n')}
];
${wordEnum('Drawing', 'Every picture the core draws.', d.drawings)}
${wordEnum('Ink', 'The colours a drawing can use, in the order the apps know them by.', Object.keys(d.tokens.colors))}
${wordEnum('TypeRole', 'The text roles a drawing can use, in the order the apps know them by.', Object.keys(d.tokens.type))}
impl TypeRole {
    /// The size the role is drawn at, in points.
    pub fn points(self) -> f32 {
        match self {
${Object.entries(d.tokens.type).map(([k, v]) => `            TypeRole::${pascal(k)} => ${v.size.toFixed(1)},`).join('\n')}
        }
    }
}

/// A row of a list. \`id\` comes back with the action when the row is tapped.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
${Object.entries(d.rowFields).map(([k, t]) => `    pub ${field(k)}: ${scalar[t]},`).join('\n')}
}
/// One option of a choice.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    pub id: String,
    pub title: String,
    pub detail: String,
}

${groups.map(g => `#[derive(Clone, Debug, Default, PartialEq)]
pub struct ${pascal(g)}State {
${of(g).map(s => `    pub ${field(s.field)}: ${stateType(s.type)},`).join('\n')}
}`).join('\n')}

/// Everything the apps can show.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
${groups.map(g => `    pub ${field(g)}: ${pascal(g)}State,`).join('\n')}
}
impl State {
    /// Writes the values that differ from \`shown\`, all of them when there is nothing shown yet.
    pub fn changes(&self, shown: Option<&State>, out: &mut Object) {
${d.state.map(s => { const p = `${field(s.group)}.${field(s.field)}`; return `        if shown.is_none_or(|s| s.${p} != self.${p}) { write_value(out, "${s.path}", &self.${p}); }`; }).join('\n')}
    }
}

/// Everything a control can ask for.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
${d.actions.map(a => `    ${pascal(a.name)}${a.args.length ? ` { ${a.args.map(q => `${field(q.name)}: ${argType[q.type]}`).join(', ')} }` : ''},`).join('\n')}
}
impl Action {
    /// Reads \`{"do": "tune.step", "by": 1}\`.
    pub fn read(args: &Args) -> Option<Action> {
        Some(match args.name() {
${d.actions.map(a => `            "${a.name}" => Action::${pascal(a.name)}${a.args.length ? ` { ${a.args.map(q => `${field(q.name)}: args.${argRead[q.type]}("${q.name}")?`).join(', ')} }` : ''},`).join('\n')}
            _ => return None,
        })
    }
}
`;
}
