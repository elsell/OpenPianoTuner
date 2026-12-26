//! The test piano, and sounds that are not a piano.
//!
//! The piano is modelled closely enough that the strike check treats it as one: the strings of a unison start in phase
//! (one hammer), inharmonicity grows up the keyboard, partial levels follow a hammer striking about an eighth along the
//! string, and each partial has a fast early decay and a slow aftersound.

use std::f64::consts::{PI, TAU};

use crate::key::{partial_ratio, typical_inharmonicity};
use crate::math::{ratio, round, samples};

const HIGHEST: f64 = 10_000.0;
const THUMP: f64 = 0.05;
const THUMP_SECONDS: f64 = 0.004;
const HISS: f64 = 0.0006;
const ATTACK_SECONDS: f64 = 0.0008;
/// Partials above this frequency die away faster.
const FAST_DECAY_ABOVE: f64 = 2000.0;
/// Quiet lead-in before each sound.
const LEAD: f64 = 0.05;

/// Repeatable random numbers from 0 to 1 (Lehmer's generator).
struct Random(u64);

impl Random {
    fn next(&mut self) -> f64 {
        self.0 = self.0 * 16807 % 2_147_483_647;
        self.0 as f64 / 2_147_483_647.0
    }
}

/// One note of the test piano.
#[derive(Clone, Debug, PartialEq)]
pub struct SynthNote {
    /// Frequency in Hz of a string with no offset.
    pub frequency: f64,
    /// Offset of each string in cents.
    pub strings: Vec<f64>,
    /// Loudness; 0.25 is a firm strike.
    pub amplitude: f64,
}

/// Offsets of the strings of a test unison (1, 2 or 3 strings) that is `offset` cents off and `spread` cents wide.
pub fn unison_strings(count: usize, offset: f64, spread: f64) -> Vec<f64> {
    match count {
        0 | 1 => vec![offset],
        2 => vec![offset - spread / 2.0, offset + spread / 2.0],
        _ => vec![
            offset - spread / 2.0,
            offset + spread / 2.0,
            offset + spread * 0.15,
        ],
    }
}

/// Adds to a sample the way a 32-bit audio buffer does.
fn add(sample: &mut f32, v: f64) {
    *sample = (f64::from(*sample) + v) as f32;
}

/// Plays notes together for `seconds`, after a 0.05 s lead-in.
pub fn synthesize(notes: &[SynthNote], sample_rate: f64, seconds: f64) -> Vec<f32> {
    let sr = sample_rate;
    let len = samples(seconds, sr) as usize;
    let mut out = vec![0f32; len];
    let mut random = Random(7);
    for note in notes {
        let n = 49.0 + 12.0 * (note.frequency / 440.0).log2();
        let b = typical_inharmonicity(round(n)) * 0.9;
        let ring = 16.0 * (-(n - 1.0) / 22.0).exp2();
        let highest = (sr * 0.45).min(HIGHEST);
        let phases: [f64; 40] = std::array::from_fn(|_| random.next() * TAU);
        for offset in &note.strings {
            let f = note.frequency * ratio(*offset);
            let amplitude =
                note.amplitude / note.strings.len() as f64 * (0.9 + 0.1 * random.next());
            for (k, phase) in (1..).zip(phases) {
                let k = f64::from(k);
                let fk = f * partial_ratio(k, b);
                if fk > highest {
                    break;
                }
                let a = amplitude * (0.25 + (PI * k / 8.3).sin().abs()) / k.powf(0.9 + n / 70.0)
                    * if k == 1.0 && f < 90.0 { 0.5 } else { 1.0 };
                let slow = ring / (1.0 + 0.1 * k * (fk / FAST_DECAY_ABOVE).max(1.0));
                let fast = (slow / 9.0).max(0.04);
                let (fast_step, slow_step) =
                    ((-1.0 / (sr * fast)).exp(), (-1.0 / (sr * slow)).exp());
                let (mut fast_level, mut slow_level) = (0.65 * a, 0.35 * a);
                // a rotating pair of values: cheap and exact
                let (turn_sin, turn_cos) = (TAU * fk / sr).sin_cos();
                let (mut s, mut c) = phase.sin_cos();
                for sample in &mut out {
                    add(sample, (fast_level + slow_level) * s);
                    (c, s) = (c * turn_cos - s * turn_sin, s * turn_cos + c * turn_sin);
                    fast_level *= fast_step;
                    slow_level *= slow_step;
                }
            }
        }
    }
    let (lead, thump) = (samples(LEAD, sr) as usize, samples(0.02, sr) as usize);
    let mut low_pass = 0.0;
    for (i, sample) in out.iter_mut().enumerate() {
        let t = i as f64 / sr;
        *sample = (f64::from(*sample) * (1.0 - (-t / ATTACK_SECONDS).exp())) as f32;
        if i < thump {
            low_pass += 0.25 * ((random.next() - 0.5) - low_pass);
            add(sample, low_pass * THUMP * (-t / THUMP_SECONDS).exp());
        }
        add(sample, (random.next() - 0.5) * HISS);
    }
    // end smoothly, so that the end of the buffer is not heard as a new sound
    let fade = samples(0.3, sr) as usize;
    let fade_from = len as f64 - fade as f64;
    for (i, sample) in out.iter_mut().enumerate().skip(len.saturating_sub(fade)) {
        *sample = (f64::from(*sample)
            * (0.5 + 0.5 * (PI * (i as f64 - fade_from) / fade as f64).cos()))
            as f32;
    }
    let mut full: Vec<f32> = (0..lead)
        .map(|_| ((random.next() - 0.5) * HISS) as f32)
        .collect();
    full.extend(out);
    full
}

/// A sound the engine should ignore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DemoNoise {
    /// A steady 120 Hz hum with harmonics and a soft start.
    Hum,
    /// A rising whistle.
    Whistle,
    /// A dull knock.
    Knock,
    /// A vowel-like sound with vibrato.
    Voice,
}

/// Makes a sound that is not a piano. `seed` (1 to 2^31 - 2) varies its noise.
pub fn synthesize_noise(kind: DemoNoise, sample_rate: f64, seed: u32) -> Vec<f32> {
    let sr = sample_rate;
    let mut random = Random(u64::from(seed));
    let lead = samples(LEAD, sr) as usize;
    let seconds = match kind {
        DemoNoise::Hum => 2.5,
        DemoNoise::Whistle => 1.6,
        DemoNoise::Knock => 0.6,
        DemoNoise::Voice => 1.8,
    };
    let len = lead + samples(seconds, sr) as usize;
    let mut out: Vec<f32> = (0..len)
        .map(|_| ((random.next() - 0.5) * 0.0006) as f32)
        .collect();
    let swell =
        |t: f64, rise: f64, fall: f64| (t / rise).min(1.0) * ((seconds - t) / fall).min(1.0);
    let sound = out[lead..]
        .iter_mut()
        .enumerate()
        .map(|(i, sample)| (i as f64 / sr, sample));
    match kind {
        DemoNoise::Hum => {
            for (t, sample) in sound {
                let envelope = swell(t, 0.25, 0.2) * (1.0 + 0.05 * (TAU * 0.7 * t).sin());
                let v = (1..=6)
                    .map(f64::from)
                    .fold(0.0, |v, k| v + (TAU * 120.0 * k * t + k).sin() / k);
                add(sample, 0.1 * envelope * v);
            }
        }
        DemoNoise::Whistle => {
            let mut phase = 0.0;
            for (t, sample) in sound {
                let f =
                    1100.0 * ((t / seconds) * 0.6).exp2() * (1.0 + 0.004 * (TAU * 5.0 * t).sin());
                phase += TAU * f / sr;
                add(sample, 0.2 * swell(t, 0.06, 0.15) * phase.sin());
            }
        }
        DemoNoise::Knock => {
            let mut y = 0.0;
            for (t, sample) in sound {
                y += 0.3 * ((random.next() - 0.5) - y);
                add(sample, 2.2 * y * (-t / 0.03).exp());
            }
        }
        DemoNoise::Voice => {
            let mut phases = [0.0; 10];
            for (t, sample) in sound {
                let f0 = 160.0 * ratio(40.0 * (TAU * 5.5 * t).sin() + 70.0 * (t / seconds));
                let envelope = swell(t, 0.15, 0.2) * (0.55 + 0.45 * (TAU * 3.0 * t - 1.2).sin());
                let mut v = 0.0;
                for (k, phase) in (1..).map(f64::from).zip(&mut phases) {
                    *phase += TAU * k * f0 / sr;
                    let formant =
                        |centre: f64, width: f64| (-((k * f0 - centre) / width).powi(2)).exp();
                    v += (1.0 + 2.0 * formant(700.0, 250.0) + 1.5 * formant(1200.0, 300.0)) / k
                        * phase.sin();
                }
                add(sample, 0.06 * envelope * v);
            }
        }
    }
    out
}
