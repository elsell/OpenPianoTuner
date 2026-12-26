//! The graphs of Tune: which one is in front, whether it fills the lower part of the screen, and how closely it is looked at.

use crate::app::Core;
use crate::generated::Drawing;
use crate::ink::View;

/// Every graph by its name in the screen file, and the drawing in it; two are lists.
const GRAPHS: [(&str, Option<Drawing>); 13] = [
    ("curve", Some(Drawing::TuneCurve)),
    ("key", None),
    ("time", Some(Drawing::TimeChart)),
    ("spectrum", Some(Drawing::Spectrum)),
    ("spectrogram", Some(Drawing::Spectrogram)),
    ("partials", Some(Drawing::Partials)),
    ("stiffness", Some(Drawing::Stiffness)),
    ("sound", Some(Drawing::Waveform)),
    ("filtered", Some(Drawing::Filtered)),
    ("rises", Some(Drawing::Onsets)),
    ("decisions", None),
    ("trace", Some(Drawing::TraceBig)),
    ("beats", Some(Drawing::BeatWaveBig)),
];
/// The closest look: this share of the whole.
const CLOSEST: f64 = 0.02;
/// How near a tap has to be to a dot, in points.
const NEAR: f32 = 14.0;

#[derive(Default)]
pub struct Graphs {
    pub big: bool,
    /// The graph to go back to, when another was made large from outside the row of graphs.
    before: Option<String>,
    /// Only one is zoomed at a time.
    zoom: Option<(&'static str, Drawing, View)>,
}
impl Graphs {
    pub fn zoomed(&self) -> &'static str {
        self.zoom.map_or("", |z| z.0)
    }
    pub fn view(&self, d: Drawing) -> View {
        self.zoom.filter(|z| z.1 == d).map_or(View::WHOLE, |z| z.2)
    }
}

/// A stretch of a whole, brought nearer around one spot of it and then moved, and never past its ends.
fn closer(shown: (f64, f64), by: f64, at: f64, moved: f64) -> (f64, f64) {
    let size = shown.1 - shown.0;
    let next = (size / by).clamp(CLOSEST, 1.0);
    let from = (shown.0 + at * (size - next) + moved * next).clamp(0.0, 1.0 - next);
    (from, from + next)
}

impl Core {
    pub(crate) fn show_graph(&mut self, name: &str) {
        if !GRAPHS.iter().any(|g| g.0 == name) || self.store.settings.graph == name {
            return;
        }
        self.whole_graph();
        self.graphs.before = None;
        self.store.settings.graph = name.to_owned();
        self.store.save_settings();
    }
    pub(crate) fn size_graph(&mut self, name: &str) {
        if self.graphs.big && self.store.settings.graph == name {
            self.graphs.big = false;
            if let Some(before) = self.graphs.before.take() {
                self.show_graph(&before);
            }
            return;
        }
        // the trace beside the note isn't one of the small graphs, so afterwards the one before comes back
        let before = (!self.graphs.big && matches!(name, "trace" | "beats")).then(|| self.store.settings.graph.clone());
        self.show_graph(name);
        self.graphs.before = before.filter(|b| b != name);
        self.graphs.big = true;
    }
    /// In a large graph a tap on a dot picks its key. Small ones have their dots too close together for a finger.
    pub(crate) fn tap_graph(&mut self, name: &str, x: f64, y: f64) {
        if name == "curve"
            && self.graphs.big
            && let Some((_, n)) = self.charts.curve_hit(x, y, NEAR)
        {
            return self.pick_key(n);
        }
        self.size_graph(name);
    }
    pub(crate) fn zoom_graph(&mut self, name: &str, by: f64, (x, y): (f64, f64), (dx, dy): (f64, f64)) {
        let Some((name, d)) = GRAPHS.iter().find(|g| g.0 == name).and_then(|g| Some((g.0, g.1?))) else { return };
        let Some((x, y, wide, high)) = self.charts.inside(d, x, y) else { return };
        if ![by, x, y, dx, dy].iter().all(|v| v.is_finite()) || by <= 0.0 {
            return;
        }
        let now = self.graphs.view(d);
        // the others stand on their floor or swing around their middle, so only their width is spread
        let both = matches!(d, Drawing::TuneCurve | Drawing::Spectrogram | Drawing::Partials | Drawing::Stiffness | Drawing::TraceBig);
        let next = View { x: closer(now.x, by, x, -dx * wide), y: if both { closer(now.y, by, y, dy * high) } else { now.y } };
        self.graphs.zoom = (next.x.1 - next.x.0 < 0.995 || next.y.1 - next.y.0 < 0.995).then_some((name, d, next));
        self.charts.again(d);
    }
    pub(crate) fn whole_graph(&mut self) {
        if let Some((_, d, _)) = self.graphs.zoom.take() {
            self.charts.again(d);
        }
    }
}
