//! Judges one strike-like sound: was it a piano, which key, at what pitch, and does its unison beat?

mod judge;
mod reading;
mod salience;
mod spectra;

pub use reading::{StrikeReading, Unison};

use crate::key::{Key, Tuning};
use crate::net::{Picture, StrikeNet};
use crate::onset::{Segment, SegmentInfo};
use crate::spectrum::Workspace;
use crate::struck::{self, BEGINS_WITHIN, Struck, Unseen};
use crate::tone::SlopeReader;
use crate::trees::{FEATURE_COUNT, StrikeTrees};
use judge::{Judge, Judged};
use salience::{Ranking, Scorer};
use spectra::Spectra;

/// Which learned check decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum StrikeModel {
    /// The boosted trees alone.
    #[default]
    Trees,
    /// The neural net with a vote from the trees. It finds more soft strikes and top keys and lets less noise through.
    Net,
}

/// The probabilities a strike has to reach.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bars {
    /// A key that was not just played.
    pub new_key: f64,
    /// The key just played.
    pub same_key: f64,
    /// A key the app locked.
    pub locked: f64,
    /// Not enough to accept, but enough to hold until a second strike agrees. For the app to use.
    pub pending: f64,
}

const TREE_BARS: Bars = Bars {
    new_key: 0.99,
    same_key: 0.5,
    locked: 0.5,
    pending: 0.7,
};

/// How to analyse a strike.
#[derive(Clone, Copy, Debug)]
pub struct StrikeOptions<'a> {
    /// Where every key should be.
    pub tuning: &'a Tuning,
    /// Only consider this key.
    pub lock: Option<Key>,
    /// The key just played: it needs less proof.
    pub recent: Option<Key>,
    /// Which learned check decides.
    pub model: StrikeModel,
    /// The sound is the app's own test piano. The net, trained to ignore beeps, would refuse many of its high notes.
    pub test_piano: bool,
}

impl<'a> StrikeOptions<'a> {
    /// Any key, no history, the default model.
    pub fn new(tuning: &'a Tuning) -> StrikeOptions<'a> {
        StrikeOptions {
            tuning,
            lock: None,
            recent: None,
            model: StrikeModel::default(),
            test_piano: false,
        }
    }
}

/// A sound that was held and wavers by more than this many cents is called a sliding pitch.
const WAVERS: f64 = 4.0;

/// Why a sound was refused, or a rule it failed. `Display` gives the wording shown to the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reason {
    /// No series of partials like a string's.
    NoPartialSeries,
    /// The note started a moment after this sound.
    StartedLater,
    /// Nothing new: the note was already ringing.
    AlreadyRinging,
    /// The partials did not jump at the onset.
    NoAttack,
    /// Hardly any partials just after the onset.
    TooFewPartials,
    /// The sound was cut off too soon to judge.
    TooShort,
    /// The partials were gone after a third of a second.
    DiesTooFast,
    /// The tone does not decay.
    HeldTone,
    /// The pitch slides.
    PitchSlides,
    /// The learned check gives it under 10 %.
    NotAStrike,
    /// The learned check is not sure enough.
    NotSure,
}

impl std::fmt::Display for Reason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Reason::NoPartialSeries => "no clear string-like series of partials",
            Reason::StartedLater => "the note started after this sound",
            Reason::AlreadyRinging => "no new note: the sound was already ringing",
            Reason::NoAttack => "no sharp attack on the note",
            Reason::TooFewPartials => "not enough partials",
            Reason::TooShort => "too short: a piano note keeps ringing",
            Reason::DiesTooFast => "dies away too fast for a piano note",
            Reason::HeldTone => "held tone that doesn't decay",
            Reason::PitchSlides => "pitch slides, like a voice or whistle",
            Reason::NotAStrike => "doesn't look like a piano strike",
            Reason::NotSure => "not sure this was a piano strike",
        })
    }
}

/// Physical signs of a strike on one key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Evidence {
    /// Jump of the key's partials at the onset in dB.
    pub rise: f64,
    /// Their level a third of a second later against just before the onset, in dB.
    pub late_rise: f64,
    /// Partials present just after the onset.
    pub early: usize,
    /// Partials still ringing a third of a second later.
    pub late: usize,
    /// Decay over the first second in dB, if the sound was long enough.
    pub decay: Option<f64>,
    /// Cents the strongest partial moved.
    pub drift: f64,
}

/// A peak found where a partial of the chosen key belongs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PartialPeak {
    /// Partial number.
    pub number: usize,
    /// Frequency in Hz.
    pub frequency: f64,
    /// Height above the noise floor in dB.
    pub snr: f64,
}

/// A key considered for a strike.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    /// The key.
    pub key: Key,
    /// How likely a strike on this key made the sound.
    pub probability: f64,
    /// How well the key's partials explain the sound. 0 for a key only the net proposed.
    pub salience: f64,
    /// Rules it failed.
    pub gates: Vec<Reason>,
    /// This is the key chosen.
    pub chosen: bool,
}

/// The decision about one sound.
#[derive(Clone, Debug, PartialEq)]
pub struct Judgement {
    /// The key it most likely is.
    pub key: Key,
    /// Target of that key in Hz.
    pub target: f64,
    /// How likely it was struck.
    pub probability: f64,
    /// What the probability had to reach.
    pub bar: f64,
    /// The check that decided. The net falls back to the trees when no key explains the sound.
    pub model: StrikeModel,
    /// How well the key's partials explain the sound.
    pub salience: f64,
    /// Physical signs of a strike.
    pub evidence: Evidence,
    /// Peaks found at the key's partials.
    pub partials: Vec<PartialPeak>,
    /// The measurements the trees saw, for retraining.
    pub features: [f64; FEATURE_COUNT],
    /// The key the rules alone would pick.
    pub rule_key: Key,
    /// Every key considered, most likely first.
    pub candidates: Vec<Candidate>,
}

/// Everything found out about one sound.
#[derive(Clone, Debug, PartialEq)]
pub struct StrikeAnalysis {
    /// Why it was refused; empty when accepted.
    pub reasons: Vec<Reason>,
    /// The decision, unless no key explained the sound at all.
    pub judgement: Option<Judgement>,
    /// Pitch and unison, only for an accepted strike.
    pub reading: Option<StrikeReading>,
}

impl StrikeAnalysis {
    /// It was a piano strike.
    pub fn is_accepted(&self) -> bool {
        self.reading.is_some()
    }
}

/// Analyses strikes. Holds the models and work space, so make one and keep it.
#[derive(Clone, Debug)]
pub struct StrikeAnalyzer {
    trees: StrikeTrees,
    net: StrikeNet,
    work: Workspace,
    slopes: SlopeReader,
}

impl Default for StrikeAnalyzer {
    fn default() -> Self {
        StrikeAnalyzer::new()
    }
}

impl StrikeAnalyzer {
    /// Unpacks the models.
    pub fn new() -> StrikeAnalyzer {
        StrikeAnalyzer {
            trees: StrikeTrees::embedded(),
            net: StrikeNet::embedded(),
            work: Workspace::default(),
            slopes: SlopeReader::default(),
        }
    }

    /// The probabilities strikes have to reach with this model.
    pub fn bars(&self, model: StrikeModel) -> Bars {
        match model {
            StrikeModel::Trees => TREE_BARS,
            StrikeModel::Net => self.net.bars(),
        }
    }

    /// Name of the neural model in use.
    pub fn net_name(&self) -> &str {
        self.net.name()
    }

    /// Judges and reads one segment cut out by the onset detector.
    pub fn analyze(
        &mut self,
        segment: &Segment,
        sample_rate: f64,
        options: &StrikeOptions,
    ) -> StrikeAnalysis {
        let (x, info) = (segment.audio.as_slice(), &segment.info);
        let spectra = Spectra::new(&mut self.work, x, sample_rate, info.pre_roll as i64);
        let net = if options.model == StrikeModel::Net {
            self.net_probabilities(x, info, &spectra, options)
        } else {
            None
        };
        let Some(ranking) = Scorer::new(&spectra, options).rank() else {
            return StrikeAnalysis {
                reasons: vec![Reason::NoPartialSeries],
                judgement: None,
                reading: None,
            };
        };

        let (judged, chosen, probabilities, model) = match &net {
            Some(p) => {
                let key = options.lock.unwrap_or_else(|| most_likely(p));
                let judged = self.judge(x, info, &spectra, options, &ranking, &[key]);
                (
                    judged,
                    0,
                    vec![f64::from(p[key.number() as usize])],
                    StrikeModel::Net,
                )
            }
            None => {
                let keys = options
                    .lock
                    .map_or_else(|| judge::candidates(&ranking), |key| vec![key]);
                let judged = self.judge(x, info, &spectra, options, &ranking, &keys);
                let probabilities: Vec<f64> = judged
                    .iter()
                    .map(|j| self.trees.probability(&j.features))
                    .collect();
                let chosen = (1..judged.len()).fold(0, |best, i| {
                    if probabilities[i] > probabilities[best] {
                        i
                    } else {
                        best
                    }
                });
                (judged, chosen, probabilities, StrikeModel::Trees)
            }
        };
        let pick = &judged[chosen];
        let (key, probability) = (pick.score.key, probabilities[chosen]);
        let bars = self.bars(model);
        let bar = if options.lock.is_some() {
            bars.locked
        } else if options.recent == Some(key) {
            bars.same_key
        } else {
            bars.new_key
        };
        let reasons = if pick.gates.contains(&Reason::TooShort) {
            vec![Reason::TooShort]
        } else if probability >= bar {
            vec![]
        } else if probability < 0.1 {
            vec![Reason::NotAStrike]
        } else {
            vec![Reason::NotSure]
        };

        // a held sound can have all the partials of a key, and the learned check has met few of those
        let end = info.beat_end.unwrap_or(x.len()).min(x.len());
        let heard = end as f64 / sample_rate - info.pre_roll as f64 / sample_rate;
        let seen = match struck::look(&mut self.work, &x[..end], sample_rate, info.pre_roll) {
            // a sound that begins in two steps shows what it is after the second
            Err(Unseen::TooSoon) if end < x.len() => struck::look(&mut self.work, x, sample_rate, info.pre_roll),
            seen => seen,
        };
        // a sound that only counts because its key was just heard has to look struck too
        let least = if probability < bars.new_key { Struck::LIKELY } else { Struck::POSSIBLE };
        let held = match seen {
            Ok(s) if s.score() > least => None,
            Ok(s) if s.wavers > WAVERS => Some(Reason::PitchSlides),
            Ok(_) => Some(Reason::HeldTone),
            Err(Unseen::NothingNew) => Some(Reason::NoAttack),
            // what the learned check isn't sure of has to be seen being struck
            Err(Unseen::TooSoon) if !reasons.is_empty() || heard > BEGINS_WITHIN => Some(Reason::NoAttack),
            Err(Unseen::TooSoon) => None,
        };
        let reasons = match held {
            Some(held) if reasons.is_empty() || reasons == [Reason::NotSure] => vec![held],
            _ => reasons,
        };

        let mut candidates: Vec<Candidate> = judged
            .iter()
            .zip(&probabilities)
            .enumerate()
            .map(|(i, (j, &probability))| Candidate {
                key: j.score.key,
                probability,
                salience: j.score.salience,
                gates: j.gates.clone(),
                chosen: i == chosen,
            })
            .collect();
        if let (Some(p), None) = (&net, options.lock) {
            let others = Key::all()
                .map(|k| (k, f64::from(p[k.number() as usize])))
                .filter(|&(k, p)| k != key && p > 0.005);
            candidates.extend(others.map(|(key, probability)| Candidate {
                key,
                probability,
                salience: 0.0,
                gates: vec![],
                chosen: false,
            }));
        }
        candidates.sort_by(|a, b| {
            b.probability
                .total_cmp(&a.probability)
                .then(b.salience.total_cmp(&a.salience))
        });

        let judgement = Judgement {
            key,
            target: pick.score.target,
            probability,
            bar,
            model,
            salience: pick.score.salience,
            evidence: pick.evidence,
            partials: pick
                .score
                .slots
                .iter()
                .map(|s| PartialPeak {
                    number: s.k,
                    frequency: s.bin as f64 * spectra.bin_hz,
                    snr: s.snr,
                })
                .collect(),
            features: pick.features,
            rule_key: ranking.best.key,
            candidates,
        };
        let reading = reasons.is_empty().then(|| {
            reading::read(
                &mut self.work,
                &mut self.slopes,
                x,
                &spectra,
                info,
                options,
                &pick.score,
            )
        });
        StrikeAnalysis {
            reasons,
            judgement: Some(judgement),
            reading,
        }
    }

    fn judge(
        &mut self,
        x: &[f32],
        info: &SegmentInfo,
        spectra: &Spectra,
        options: &StrikeOptions,
        ranking: &Ranking,
        keys: &[Key],
    ) -> Vec<Judged> {
        let scorer = Scorer::new(spectra, options);
        let score = |&key: &Key| match &ranking.best {
            best if best.key == key => best.clone(),
            _ => ranking
                .scored
                .iter()
                .find(|s| s.key == key)
                .cloned()
                .unwrap_or_else(|| scorer.score(key)),
        };
        Judge::new(&mut self.work, x, spectra, info, ranking)
            .judge_all(keys.iter().map(score).collect())
    }

    /// The net's answer: how likely no strike `[0]` and a strike on each key `[1..=88]`. `None` when no key explains
    /// the sound. The trees vote on the keys they would judge with no lock and no history.
    fn net_probabilities(
        &mut self,
        x: &[f32],
        info: &SegmentInfo,
        spectra: &Spectra,
        options: &StrikeOptions,
    ) -> Option<[f32; 89]> {
        let open = StrikeOptions {
            lock: None,
            recent: None,
            ..*options
        };
        let ranking = Scorer::new(spectra, &open).rank()?;
        let judged = self.judge(
            x,
            info,
            spectra,
            &open,
            &ranking,
            &judge::candidates(&ranking),
        );
        let votes: Vec<(Key, f64)> = judged
            .iter()
            .map(|j| (j.score.key, self.trees.probability(&j.features)))
            .collect();

        let picture = Picture::new(
            &mut self.work,
            x,
            spectra.sample_rate,
            spectra.onset,
            options.tuning.a4,
        );
        let seconds = |samples: i64| samples as f64 / spectra.sample_rate;
        let next = info
            .next_onset
            .map(|next| seconds(next as i64 - spectra.onset));
        let mut p = self.net.probabilities(
            &picture,
            info.flux,
            info.busy,
            seconds(spectra.available),
            next,
            &votes,
        );
        if options.test_piano {
            // for the test piano only, a key the trees find likely that is also the net's best key counts as struck
            let key = most_likely(&p);
            let by_key = votes.iter().copied().reduce(|a, b| {
                if b.1 > a.1 || (b.1 == a.1 && b.0 < a.0) {
                    b
                } else {
                    a
                }
            });
            if by_key.is_some_and(|(best, vote)| best == key && vote >= 0.5) {
                let own = &mut p[key.number() as usize];
                *own = own.max(0.9);
            }
        }
        Some(p)
    }
}

/// The key with the highest probability.
fn most_likely(p: &[f32; 89]) -> Key {
    Key::all()
        .reduce(|a, b| {
            if p[b.number() as usize] > p[a.number() as usize] {
                b
            } else {
                a
            }
        })
        .expect("88 keys")
}
