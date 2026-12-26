//! The core as the web app's worker sees it. Nothing is decided here; it only passes things through.

use js_sys::{Array, Float32Array, Object, Reflect, Uint8Array};
use opentuner_app as app;
use wasm_bindgen::prelude::*;

fn object(fields: &[(&str, JsValue)]) -> JsValue {
    let o = Object::new();
    for (k, v) in fields {
        let _ = Reflect::set(&o, &JsValue::from_str(k), v);
    }
    o.into()
}
fn get(o: &JsValue, k: &str) -> JsValue {
    Reflect::get(o, &JsValue::from_str(k)).unwrap_or(JsValue::UNDEFINED)
}

#[wasm_bindgen]
pub struct Core(app::Core);

#[wasm_bindgen]
impl Core {
    #[wasm_bindgen(constructor)]
    pub fn new(name: String, minutes_from_utc: i32, clock_24_hours: bool) -> Core {
        Core(app::Core::new(app::Device { app: name, minutes_from_utc, clock_24_hours }))
    }
    /// An array of `{ key, text, blob }`.
    pub fn restore(&mut self, records: Array) {
        self.0.restore(
            records
                .iter()
                .map(|r| app::Record {
                    key: get(&r, "key").as_string().unwrap_or_default(),
                    text: get(&r, "text").as_string().unwrap_or_default(),
                    blob: get(&r, "blob").dyn_into::<Uint8Array>().map(|b| b.to_vec()).unwrap_or_default(),
                })
                .collect(),
        );
    }
    pub fn hear(&mut self, samples: &[f32], rate: f64) {
        self.0.hear(samples, rate);
    }
    /// "on", "off" or "refused".
    pub fn mic(&mut self, mic: &str) {
        self.0.mic(match mic {
            "on" => app::Mic::On,
            "refused" => app::Mic::Refused,
            _ => app::Mic::Off,
        });
    }
    #[wasm_bindgen(js_name = soundEnded)]
    pub fn sound_ended(&mut self) {
        self.0.sound_ended();
    }
    pub fn act(&mut self, action: &str) {
        self.0.act(action);
    }
    pub fn place(&mut self, drawing: &str, width: f32, height: f32) {
        if let Some(d) = app::Drawing::from_word(drawing) {
            self.0.place(d, width, height);
        }
    }
    /// `{ state?: string, pictures: { drawing, strokes, words }[], effects: { do, ... }[] }`
    pub fn tick(&mut self, now: f64) -> JsValue {
        let t = self.0.tick(now);
        let pictures: Array = t
            .pictures
            .iter()
            .map(|p| {
                object(&[
                    ("drawing", p.drawing.word().into()),
                    ("strokes", Float32Array::from(p.strokes.as_slice()).into()),
                    ("words", p.words.iter().map(|w| JsValue::from_str(w)).collect::<Array>().into()),
                ])
            })
            .collect();
        let effects: Array = t.effects.into_iter().map(effect).collect();
        object(&[("state", t.state.map_or(JsValue::UNDEFINED, JsValue::from)), ("pictures", pictures.into()), ("effects", effects.into())])
    }
}

fn effect(e: app::Effect) -> JsValue {
    match e {
        app::Effect::Save(r) => object(&[("do", "save".into()), ("key", r.key.into()), ("text", r.text.into()), ("blob", Uint8Array::from(r.blob.as_slice()).into())]),
        app::Effect::Delete { key } => object(&[("do", "delete".into()), ("key", key.into())]),
        app::Effect::StartMic => object(&[("do", "startMic".into())]),
        app::Effect::StopMic => object(&[("do", "stopMic".into())]),
        app::Effect::Play { samples, rate } => object(&[("do", "play".into()), ("samples", Float32Array::from(samples.as_slice()).into()), ("rate", rate.into())]),
        app::Effect::StopSound => object(&[("do", "stopSound".into())]),
        app::Effect::Knock => object(&[("do", "knock".into())]),
        app::Effect::Open(s) => object(&[("do", "open".into()), ("screen", s.word().into())]),
        app::Effect::Close => object(&[("do", "close".into())]),
        app::Effect::ShowTab(s) => object(&[("do", "showTab".into()), ("screen", s.word().into())]),
        app::Effect::Share(files) => {
            let files: Array = files.iter().map(|f| object(&[("name", f.name.as_str().into()), ("data", Uint8Array::from(f.data.as_slice()).into())])).collect();
            object(&[("do", "share".into()), ("files", files.into())])
        }
        app::Effect::StayAwake(on) => object(&[("do", "stayAwake".into()), ("on", on.into())]),
    }
}
