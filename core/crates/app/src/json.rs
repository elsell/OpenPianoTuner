//! The JSON at the door: live state out, actions in.

use crate::generated::{Choice, Icon, Row, Screen, Tone};
use serde_json::{Map, Value, json};

pub type Object = Map<String, Value>;

/// What a control sent.
pub struct Args(Object);

impl Args {
    pub fn parse(text: &str) -> Option<Args> {
        match serde_json::from_str(text) {
            Ok(Value::Object(o)) => Some(Args(o)),
            _ => None,
        }
    }
    pub fn name(&self) -> &str {
        self.0.get("do").and_then(Value::as_str).unwrap_or("")
    }
    pub fn text(&self, name: &str) -> Option<String> {
        self.0.get(name)?.as_str().map(str::to_owned)
    }
    pub fn number(&self, name: &str) -> Option<f64> {
        self.0.get(name)?.as_f64()
    }
    pub fn int(&self, name: &str) -> Option<i64> {
        self.number(name).map(|v| v.round() as i64)
    }
    pub fn boolean(&self, name: &str) -> Option<bool> {
        self.0.get(name)?.as_bool()
    }
    pub fn screen(&self, name: &str) -> Option<Screen> {
        Screen::from_word(self.0.get(name)?.as_str()?)
    }
}

pub fn write_value(out: &mut Object, key: &str, value: &impl ToJson) {
    out.insert(key.to_owned(), value.to_json());
}

pub trait ToJson {
    fn to_json(&self) -> Value;
}
impl ToJson for String {
    fn to_json(&self) -> Value {
        Value::from(self.as_str())
    }
}
impl ToJson for bool {
    fn to_json(&self) -> Value {
        Value::from(*self)
    }
}
impl ToJson for f64 {
    fn to_json(&self) -> Value {
        Value::from(if self.is_finite() { *self } else { 0.0 })
    }
}
impl ToJson for Tone {
    fn to_json(&self) -> Value {
        Value::from(self.word())
    }
}
impl ToJson for Icon {
    fn to_json(&self) -> Value {
        Value::from(self.word())
    }
}
impl ToJson for Vec<Row> {
    fn to_json(&self) -> Value {
        self.iter()
            .map(|r| json!({ "id": r.id, "title": r.title, "detail": r.detail, "trailing": r.trailing, "tone": r.tone.word(), "badge": r.badge, "selected": r.selected, "heading": r.heading }))
            .collect()
    }
}
impl ToJson for Vec<Choice> {
    fn to_json(&self) -> Value {
        self.iter().map(|c| json!({ "id": c.id, "title": c.title, "detail": c.detail })).collect()
    }
}
