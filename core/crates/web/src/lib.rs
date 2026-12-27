//! The core as the web app's worker sees it. Nothing is decided here; it only passes things through.

use js_sys::{Array, Float32Array, Function, Object, Reflect, Uint8Array};
use openpianotuner_app as app;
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

/// 32 bytes from the browser's own source of chance.
fn seed() -> [u8; 32] {
    let bytes = Uint8Array::new_with_length(32);
    let crypto = get(&js_sys::global(), "crypto");
    let filled = get(&crypto, "getRandomValues").dyn_into::<Function>().and_then(|f| f.call1(&crypto, &bytes));
    filled.expect("every browser has a source of chance");
    let mut seed = [0; 32];
    bytes.copy_to(&mut seed);
    seed
}

#[wasm_bindgen]
pub struct Core(app::Core);

#[wasm_bindgen]
impl Core {
    #[wasm_bindgen(constructor)]
    pub fn new(name: String, minutes_from_utc: i32, clock_24_hours: bool, languages: Vec<String>, camera: bool, back: String) -> Core {
        Core(app::Core::new(app::Device { app: name, minutes_from_utc, clock_24_hours, languages, camera, reminds: false, back, seed: seed() }))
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
    /// The person changed the browser's languages.
    pub fn languages(&mut self, languages: Vec<String>) {
        self.0.languages(languages);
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
    /// Without a status when no answer came.
    pub fn answered(&mut self, id: f64, status: Option<u16>, body: &[u8]) {
        self.0.answered(id as u64, status, body);
    }
    /// The address this app itself came from, when that is a server to sign in at.
    #[wasm_bindgen(js_name = atHome)]
    pub fn at_home(&mut self, server: &str) {
        self.0.at_home(server);
    }
    #[wasm_bindgen(js_name = cameBack)]
    pub fn came_back(&mut self, address: &str) {
        self.0.came_back(address);
    }
    /// What was kept under a key the core asked for, if there is anything.
    pub fn loaded(&mut self, key: &str, blob: Option<Vec<u8>>) {
        self.0.loaded(key, blob);
    }
    /// Whether the way to the internet costs by the amount. Never called where that can't be told.
    pub fn metered(&mut self, metered: bool) {
        self.0.metered(metered);
    }
    /// A photo as a JPEG, small enough and without the place it was taken at.
    pub fn photo(&mut self, jpeg: Vec<u8>) {
        self.0.photo(jpeg);
    }
    #[wasm_bindgen(js_name = noPhoto)]
    pub fn no_photo(&mut self, camera_refused: bool) {
        self.0.no_photo(camera_refused);
    }
    /// The window can't show the screens it was told.
    #[wasm_bindgen(js_name = refuseScreens)]
    pub fn refuse_screens(&mut self) {
        self.0.refuse_screens();
    }
    /// What is in the file the person picked.
    pub fn opened(&mut self, data: &[u8]) {
        self.0.opened(data);
    }
    pub fn act(&mut self, action: &str) {
        self.0.act(action);
    }
    pub fn place(&mut self, drawing: &str, width: f32, height: f32) {
        if let Some(d) = app::Drawing::from_word(drawing) {
            self.0.place(d, width, height);
        }
    }
    /// `{ words?: string, screens?: string, state?: string, pictures: { drawing, strokes, words }[], effects: { do, ... }[] }`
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
        let text = |t: Option<String>| t.map_or(JsValue::UNDEFINED, JsValue::from);
        object(&[("words", text(t.words)), ("screens", text(t.screens)), ("state", text(t.state)), ("pictures", pictures.into()), ("effects", effects.into())])
    }
}

fn effect(e: app::Effect) -> JsValue {
    match e {
        app::Effect::Save(r) => object(&[("do", "save".into()), ("key", r.key.into()), ("text", r.text.into()), ("blob", Uint8Array::from(r.blob.as_slice()).into())]),
        app::Effect::Delete { key } => object(&[("do", "delete".into()), ("key", key.into())]),
        // a web page can't remind anyone once it is closed, and says so in Device
        app::Effect::AskToRemind | app::Effect::Remind(_) => object(&[("do", "nothing".into())]),
        app::Effect::Load { key } => object(&[("do", "load".into()), ("key", key.into())]),
        app::Effect::TakePhoto { camera } => object(&[("do", "takePhoto".into()), ("camera", camera.into())]),
        // this browser's own database is the safest place a web page has, and the records are there too
        app::Effect::SaveSecret { key, text } => object(&[("do", "save".into()), ("key", key.into()), ("text", text.into()), ("blob", Uint8Array::new_with_length(0).into())]),
        app::Effect::DeleteSecret { key } => object(&[("do", "delete".into()), ("key", key.into())]),
        app::Effect::Fetch(r) => {
            let headers: Vec<(&str, JsValue)> = r.headers.iter().map(|(k, v)| (k.as_str(), v.into())).collect();
            object(&[("do", "fetch".into()), ("id", (r.id as f64).into()), ("method", r.method.into()), ("url", r.url.into()), ("headers", object(&headers)), ("body", Uint8Array::from(r.body.as_slice()).into())])
        }
        app::Effect::SignIn { page, .. } => object(&[("do", "signIn".into()), ("page", page.into())]),
        app::Effect::StartMic => object(&[("do", "startMic".into())]),
        app::Effect::StopMic => object(&[("do", "stopMic".into())]),
        app::Effect::Play { samples, rate } => object(&[("do", "play".into()), ("samples", Float32Array::from(samples.as_slice()).into()), ("rate", rate.into())]),
        app::Effect::StopSound => object(&[("do", "stopSound".into())]),
        app::Effect::Knock => object(&[("do", "knock".into())]),
        app::Effect::Open(s) => object(&[("do", "open".into()), ("screen", s.word().into())]),
        app::Effect::Close => object(&[("do", "close".into())]),
        app::Effect::Back => object(&[("do", "back".into())]),
        app::Effect::Reach(c) => {
            let (way, to, subject, text) = match c {
                app::Contact::Call { to } => ("call", to, String::new(), String::new()),
                app::Contact::Text { to, text } => ("text", to, String::new(), text),
                app::Contact::Email { to, subject, text } => ("email", to, subject, text),
                app::Contact::Map { to } => ("map", to, String::new(), String::new()),
                app::Contact::Web { to } => ("web", to, String::new(), String::new()),
            };
            object(&[("do", "reach".into()), ("way", way.into()), ("to", to.into()), ("subject", subject.into()), ("text", text.into())])
        }
        app::Effect::ShowTab(s) => object(&[("do", "showTab".into()), ("screen", s.word().into())]),
        app::Effect::Share { files, cover } => {
            let files: Array = files.iter().map(|f| object(&[("name", f.name.as_str().into()), ("data", Uint8Array::from(f.data.as_slice()).into())])).collect();
            object(&[("do", "share".into()), ("files", files.into()), ("to", cover.to.into()), ("subject", cover.subject.into()), ("text", cover.text.into())])
        }
        app::Effect::PickFile => object(&[("do", "pickFile".into())]),
        app::Effect::Ask(q) => object(&[("do", "ask".into()), ("title", q.title.into()), ("text", q.text.into()), ("yes", q.yes.into()), ("no", q.no.into()), ("destroys", q.destroys.into())]),
        app::Effect::StayAwake(on) => object(&[("do", "stayAwake".into()), ("on", on.into())]),
    }
}
