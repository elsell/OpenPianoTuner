//! Open Piano Tuner's audio engine: finds piano strikes in a microphone stream, names the key, and reads its pitch and unison.
//!
//! [`Detector`] runs everything on a live stream. Its parts can be used alone: [`OnsetDetector`] cuts sounds out of a
//! stream, [`StrikeAnalyzer`] judges and reads one, [`Follower`] tracks a key while its pin is turned. Where each key
//! should be comes in as a [`Tuning`]; the engine computes no tuning curve. It does no input or output, reads no clock
//! and starts no threads.

mod beats;
mod bytes;
mod detector;
mod follow;
mod intervals;
mod key;
mod math;
mod net;
mod onset;
mod others;
mod pairs;
mod pitch;
mod spectrum;
mod strike;
mod strings;
mod struck;
mod synth;
mod together;
mod tone;
mod trees;
mod wave;
mod which_piano;

pub use detector::{
    BLOCK, Detector, DetectorSettings, Event, NeedleFrame, Strike, analyze_recording,
};
pub use follow::{
    FollowEvent, FollowLive, FollowStrike, FollowTarget, Follower, NotFollowed, StepBack,
};
pub use intervals::{
    Interval, IntervalCheck, IntervalReading, IntervalVerdict, interval_checks, read_interval,
};
pub use key::{CentsReference, KEY_COUNT, Key, Tuning, typical_inharmonicity};
pub use math::cents;
pub use onset::{Onset, OnsetDetector, OnsetEvent, SampleRing, Segment, SegmentInfo, Stage};
pub use pairs::{Pair, Sounded, both_sounded};
pub use pitch::{LiveFrame, Pitch, PitchReader};
pub use strike::{
    Bars, Candidate, Evidence, Judgement, PartialPeak, Reason, StrikeAnalysis, StrikeAnalyzer,
    StrikeModel, StrikeOptions, StrikeReading, Unison,
};
pub use strings::{MOST_STRINGS, StringPitch, Strings};
pub use synth::{DemoNoise, SynthNote, synthesize, synthesize_noise, unison_strings};
pub use trees::FEATURE_COUNT;
pub use wave::{BeatWave, WAVE_COLUMNS, WaveColumn};
pub use which_piano::{
    Comparison, KeyDifference, LoadedPiano, PianoPrint, StringReading, check_loaded_piano,
    recognise_piano, split_latest_visit,
};
