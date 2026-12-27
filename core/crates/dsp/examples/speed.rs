//! Times the engine: `cargo run --release --example speed`.

use std::hint::black_box;
use std::time::Instant;

use openpianotuner_dsp::*;

/// Median milliseconds of `n` runs.
fn median_ms(n: usize, mut run: impl FnMut()) -> f64 {
    let mut times: Vec<f64> = (0..n)
        .map(|_| {
            let start = Instant::now();
            run();
            start.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    times.sort_by(f64::total_cmp);
    times[n / 2]
}

fn main() {
    let sr = 48000.0;
    let tuning = Tuning::equal(440.0);
    println!("{:<34} {:>9} {:>9} {:>9}", "", "A1", "A4", "A6");
    let sounds: Vec<(Key, Vec<f32>)> = [13, 49, 73]
        .into_iter()
        .filter_map(Key::new)
        .map(|key| {
            let note = SynthNote {
                frequency: tuning.target(key),
                strings: unison_strings(3, 4.0, 1.0),
                amplitude: 0.2,
            };
            let mut x = vec![0.0; 24000];
            x.extend(synthesize(&[note], sr, 3.2));
            x.resize(4 * 48000 / BLOCK * BLOCK, 0.0);
            // a quiet room
            let mut seed = 1u64;
            for v in &mut x {
                seed = seed * 16807 % 2_147_483_647;
                *v += (seed as f32 / 2_147_483_647.0 - 0.5) * 3e-4;
            }
            (key, x)
        })
        .collect();
    let row = |name: &str, unit: &str, f: &dyn Fn(Key, &[f32]) -> f64| {
        let values: Vec<f64> = sounds.iter().map(|(key, x)| f(*key, x)).collect();
        println!(
            "{name:<34} {:>9.3} {:>9.3} {:>9.3} {unit}",
            values[0], values[1], values[2]
        );
    };

    let segment = |x: &[f32]| {
        let mut found: Option<Segment> = None;
        let mut detector = OnsetDetector::new(sr);
        detector.push(x, &mut |e| {
            if let OnsetEvent::Segment(s) = e
                && found.as_ref().is_none_or(|f| s.info.flux > f.info.flux)
            {
                found = Some(s);
            }
        });
        found.expect("one strike")
    };
    for (name, model, locked) in [
        ("judge and read, trees", StrikeModel::Trees, false),
        ("judge and read, net", StrikeModel::Net, false),
        ("read on a known key", StrikeModel::Trees, true),
    ] {
        row(name, "ms per 2.6 s strike", &|key, x| {
            let segment = segment(x);
            let mut analyzer = StrikeAnalyzer::new();
            let options = StrikeOptions {
                model,
                lock: locked.then_some(key),
                recent: Some(key),
                ..StrikeOptions::new(&tuning)
            };
            assert!(analyzer.analyze(&segment, sr, &options).is_accepted());
            median_ms(21, || {
                black_box(analyzer.analyze(&segment, sr, &options));
            })
        });
    }
    row("onset detector", "ms per 21 ms block", &|_, x| {
        let mut detector = OnsetDetector::new(sr);
        let mut blocks = x.chunks(BLOCK).cycle();
        median_ms(2000, || {
            detector.push(blocks.next().expect("endless"), &mut |e| drop(black_box(e)))
        })
    });
    row("onsets and live tracking", "ms per 21 ms block", &|_, x| {
        let mut detector = Detector::new(sr, DetectorSettings::new(tuning.clone()));
        let mut events = Vec::new();
        let head = 2 * 48000 / BLOCK * BLOCK;
        detector.push(&x[..head], &mut events);
        assert!(detector.following().is_some());
        let mut blocks = x[head..].chunks(BLOCK);
        median_ms(40, || {
            detector.push(blocks.next().expect("enough"), &mut events)
        })
    });
    row("whole engine", "x real time", &|_, x| {
        let seconds = x.len() as f64 / sr;
        seconds * 1e3
            / median_ms(5, || {
                drop(black_box(analyze_recording(
                    x,
                    sr,
                    DetectorSettings::new(tuning.clone()),
                )))
            })
    });
}
