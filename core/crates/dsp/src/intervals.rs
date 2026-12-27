//! Checking a key against a lower one by the beats of the interval they make.

use crate::beats::beating;
use crate::key::{KEY_COUNT, Key, Tuning};
use crate::math::samples;
use crate::onset::Segment;
use crate::spectrum::Workspace;
use crate::tone::find_peak;

/// An interval that beats at a useful rate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interval {
    /// Major third.
    MajorThird,
    /// Major sixth.
    MajorSixth,
    /// Major tenth.
    MajorTenth,
    /// Major seventeenth.
    MajorSeventeenth,
    /// Perfect fourth.
    Fourth,
    /// Perfect fifth.
    Fifth,
}

impl Interval {
    /// Every interval, in the order to suggest them.
    pub const ALL: [Interval; 6] = [
        Interval::MajorThird,
        Interval::MajorSixth,
        Interval::MajorTenth,
        Interval::MajorSeventeenth,
        Interval::Fourth,
        Interval::Fifth,
    ];

    /// Semitones between the keys.
    pub fn semitones(self) -> i32 {
        match self {
            Interval::MajorThird => 4,
            Interval::MajorSixth => 9,
            Interval::MajorTenth => 16,
            Interval::MajorSeventeenth => 28,
            Interval::Fourth => 5,
            Interval::Fifth => 7,
        }
    }

    /// The partials of the lower and the upper key that beat against each other.
    pub fn partials(self) -> (u32, u32) {
        match self {
            Interval::MajorThird => (5, 4),
            Interval::MajorSixth => (5, 3),
            Interval::MajorTenth => (5, 2),
            Interval::MajorSeventeenth => (5, 1),
            Interval::Fourth => (4, 3),
            Interval::Fifth => (3, 2),
        }
    }
}

/// A check worth making: play both keys together and time the beats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IntervalCheck {
    /// The interval.
    pub interval: Interval,
    /// Its keys.
    pub lower: Key,
    /// The key being checked.
    pub upper: Key,
    /// Beats per second when both keys are on target.
    pub expected: f64,
    /// Beats per second going by the pitches measured, when both keys have been.
    pub predicted: Option<f64>,
    /// The interval is wide of pure, so more beats mean the upper key is sharper.
    pub is_wide: bool,
    /// Frequency in Hz where the beating partials meet.
    pub frequency: f64,
}

/// The checks for a key. `measured` holds the measured fundamental of each key in Hz where known.
pub fn interval_checks(
    upper: Key,
    tuning: &Tuning,
    measured: &[Option<f64>; KEY_COUNT],
) -> Vec<IntervalCheck> {
    let check = |interval: Interval| {
        let lower = Key::new(upper.number() - interval.semitones())?;
        let (pl, pu) = interval.partials();
        let (pl, pu) = (f64::from(pl), f64::from(pu));
        let beats = pu * tuning.target(upper) - pl * tuning.target(lower);
        let predicted = measured[lower.index()]
            .zip(measured[upper.index()])
            .map(|(l, u)| (pu * u - pl * l).abs());
        Some(IntervalCheck {
            interval,
            lower,
            upper,
            expected: beats.abs(),
            predicted,
            is_wide: beats > 0.0,
            frequency: pu * tuning.target(upper),
        })
    };
    Interval::ALL.into_iter().filter_map(check).collect()
}

/// What the beats say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntervalVerdict {
    /// The rate is within tolerance.
    Right,
    /// No clear beats, though some were expected.
    NotHeard,
    /// No clear beats, and hardly any were expected: about right.
    TooSlowToTime,
    /// Too many beats, or too few.
    Off {
        /// Faster than expected.
        faster: bool,
        /// The upper key may be sharp (or the lower one flat); otherwise the other way round.
        upper_sharp: bool,
    },
}

/// The timed beats of an interval.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IntervalReading {
    /// What they say.
    pub verdict: IntervalVerdict,
    /// Beats per second, 0 when none were clear.
    pub rate: f64,
    /// Half the resolution of the time window, in beats per second: a deliberately careful uncertainty.
    pub sigma: f64,
    /// How far off the expected rate still counts as right.
    pub tolerance: f64,
    /// Beat depth in dB, peak to peak.
    pub depth: f64,
    /// Share of the wobble that is the beat.
    pub share: f64,
    /// Fewer than two beats fit in the window, so the rate is rough.
    pub is_slow: bool,
    /// Frequency listened at in Hz.
    pub frequency: f64,
    /// Seconds listened to.
    pub seconds: f64,
}

/// Times the beats of an interval in one segment; `None` when it is under a second long.
pub fn read_interval(
    segment: &Segment,
    sample_rate: f64,
    check: &IntervalCheck,
) -> Option<IntervalReading> {
    let x = segment.audio.as_slice();
    let len = x.len() as i64;
    let from = segment.info.pre_roll as i64 + samples(0.08, sample_rate);
    if ((len - from) as f64) < 0.8 * sample_rate {
        return None;
    }
    let mut work = Workspace::default();
    let window = work.windowed(x, from, samples(0.3, sample_rate) as usize);
    let frequency = find_peak(&window, sample_rate, check.frequency, 40.0).frequency;
    let [beats, ..] = beating(
        &mut work,
        x,
        sample_rate,
        [frequency; 3],
        from,
        len.min(from + samples(2.6, sample_rate)),
    )?;
    let tolerance = (0.07 * check.expected).max(0.3);
    // a faint beat counts where it is just the one expected
    let share = if (beats.rate - check.expected).abs() <= tolerance {
        0.15
    } else {
        0.25
    };
    let heard = beats.share > share && beats.depth > 1.2;
    let rate = if heard { beats.rate } else { 0.0 };
    let verdict = if !heard {
        if check.expected > 1.5 {
            IntervalVerdict::NotHeard
        } else {
            IntervalVerdict::TooSlowToTime
        }
    } else if (rate - check.expected).abs() <= tolerance {
        IntervalVerdict::Right
    } else {
        let faster = rate > check.expected;
        IntervalVerdict::Off {
            faster,
            upper_sharp: faster == check.is_wide,
        }
    };
    Some(IntervalReading {
        verdict,
        rate,
        sigma: 0.5 / beats.seconds,
        tolerance,
        depth: beats.depth,
        share: beats.share,
        is_slow: heard && rate < 2.0 / beats.seconds,
        frequency,
        seconds: beats.seconds,
    })
}
