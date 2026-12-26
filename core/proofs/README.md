# Proofs of the tuning maths

`crates/math` holds the tuning maths of OpenTuner in whole numbers only: targets, curves, temperaments, pitch raise, tuning orders and
readings. Everything in this folder is about that exact Rust code, written in Lean 4 and checked by a computer.

- `OpentunerMath.lean` is `crates/math` translated to Lean. Never edit it by hand.
- `Tuning/` holds what is claimed and why it holds.
- `Audit.lean` lists what each main theorem rests on.
- `setup.sh`, `extract.sh` and `verify.sh` install the tools, translate the code and check everything.

Two crates beside it are **not proven**. `crates/find` proposes curves, which `crates/math` checks or finishes. `crates/tuning` picks the
curve, changes units, and works out how stiff the strings are.

## Checking it

```sh
bash setup.sh    # once: downloads the proof tools to a folder outside the repository. Needs nix, git, rustup and 16 GB of memory
bash verify.sh   # translation, proofs, what they rest on, Lean's separate checker, and the numeric tests
```

After any change in `crates/math`, even to a comment: run `bash extract.sh`, mend the proofs until they hold, then `bash verify.sh`. The
exact tool versions are pinned in `setup.sh`. The long tables in `crates/math/src/tables.rs` were written by a script from the
JavaScript prototype, which isn't in this repository.

## What is proven

In plain words; the exact statements are the theorems named in brackets.

- **It always answers.** For any 88 inharmonicities from 0 to 1 the target curve never crashes or overflows, and it refuses, rather than guesses, anything above 1. (`blend_spec`)
- **The default curve is the curve we say it is.** Each target is within 4 billionths of a cent of the exact formula, worked out with no rounding at all. (`blend_close`, `recipe_exact`)
- **The three best-fit curves really are the best fit.** "Many intervals at once", "Pure twelfths" and "Two intervals" each have a list of weighted wishes. An ordinary solver proposes the curve, and proven code checks it before anyone sees it. If it passes, no other curve with A4 on pitch and within 100 cents beats its score by more than 0.005 square cents over the whole piano. That is before the finishing steps below. (`best_fit_spec`, `best_fit_best`)
- **"A mix for each register" and "Six A's" follow their recipes**, step by step: the temperament octave, every weighted mix, all six smoothing rounds, every A and every key between. (`mixed_spec`, `register_mix_spec`, `anchors_spec`, `six_as_spec`)
- **"Least roughness"** builds the curve from its octave widths exactly as described. The widths themselves are not proven. (`from_octaves_spec`, `steady_between`)
- **The finishing steps are safe.** Evening out never touches A4 or a key outside its range, and leaves an already smooth piano alone. Putting thirds and sixths in order moves only F3 to G♯4, by at most 3 cents, and only if every one of them then beats in order. (`even_spec`, `even_keeps_parabola`, `settle_spec`)
- **Readings are right.** Cents, distance from target, partial frequencies, interval widths and the nearest key are all within a billionth of a cent or so of their definitions, and a string exactly on target reads zero. (`cents_between_spec`, `off_target_spec`, `off_target_exact`, `partial_freq_spec`, `interval_width_spec`, `nearest_key_spec`)
- **Temperaments** never move the A's or change the width of an octave, and equal temperament changes nothing. (`temper_spec`, `temper_keeps`)
- **Pitch raise is bounded.** The extra is never past the cap you set, never more than 38% of the worst reading at or below that key, never lowers a flat piano, and is zero on a piano already at pitch. (`raise_spec`, `raise_at_pitch`, `cap_all_spec`)
- **The bridge-based pitch raise** has the same caps, is never the wrong way, never pulls more than the worst reading it counts, and ignores strings that are already done. (`bridge_spec`, `bridge_done`, `bridge_at_pitch`)
- **Locked targets don't move, with any of the eight curves.** A lock keeps the finished numbers of every curve, so new readings, dropped readings, and switching curves or temperaments and back all leave them exactly as they were. (`locked_targets_fixed`, `lock_keeps_now`)
- **Tuning orders** cover the temperament strings once each and only ever tune from a string that is already done. (`sanderson_good`, `cerisano_good`, `roeder_good`, `checks_good`)

## What is not proven, and can't be

**A proof here is about arithmetic, not about a real piano.** It shows that the app computes exactly what the formula says. It can't show:

- that a real string follows the stiff-string formula. Bridges, false beats, rust and wound strings all bend it;
- that the inharmonicity we measured is the piano's true one. Every target depends on it, and an error in it passes straight into the targets;
- that the microphone heard the right string, or that a strike was found at all;
- that a piano tuned this way sounds best, or which of the curves does;
- that "Least roughness" finds the smoothest octaves, or "Tightest partials" the tightest pile. Both searches go by a model of hearing. The second stops at the first low point it finds, so it isn't even claimed to be the lowest. What stands in is a comparison with the prototype, and the proven finishing steps and lock still apply to both;
- that the bridge model is right about a real bridge;
- how far a real piano sinks during a pitch raise. Only the limits on our answer are proven, not that the answer is enough;
- that every piano gets every curve. The core refuses a curve that would put a key more than 1,200 cents out, or that fails its check. None was refused on hundreds of made-up pianos;
- that targets rise from each key to the next. For strange enough inharmonicity they don't.

Those need recordings and tuners' ears, so they belong in measured comparisons and not in proofs.

## What the proofs rest on

- Lean's checker and its three standard axioms (`propext`, `Classical.choice`, `Quot.sound`). Nothing else is assumed, and there are no unfinished proofs.
- Charon and Aeneas, which translate the Rust to Lean. Their translation is trusted, not proven.
- The Rust compiler and the phone or browser running the result.
- The theorem statements saying what we mean. They are short, so read them: `Tuning/`.
- `crates/find/src/lib.rs`, which chooses the steps for each curve, and `crates/tuning`, which rounds decimals to whole-number steps. A wrong unit there would get past every proof. `crates/tuning/tests/golden.rs` covers it.

## Every method, and what stands behind it

- **Proven**: checked by a computer about the Rust code the apps run.
- **Checked**: an ordinary solver proposes an answer, and proven code accepts it only if it is right.
- **Measured**: no proof is possible or useful. It needs recordings.

| Method | Correct means | Status |
|---|---|---|
| Octave blend | Exactly the recipe: mixed octave types, joined smoothly | Proven |
| Many intervals at once, Pure twelfths, Two intervals | The best fit to a weighted list of wishes | Checked |
| A mix for each register, Six A's | Follows the recipe step by step | Proven |
| Least roughness | Octave widths that sound smoothest, steadied, then built out from A4 | The building is proven, the widths are measured |
| Tightest partials | Partials piled up as tightly as possible | Measured. Its finishing steps are proven |
| Evening out the middle; thirds and sixths in order | Follows its formula; in order with at most 3 cents, or left alone | Proven |
| Temperaments | The A's stay and octaves keep their width | Proven |
| Pitch raise, all five rules | Within the cap, never the wrong way, nothing at pitch | Proven. That the piano then lands on pitch is measured |
| Tuning orders and checks | Every string once, always from one already tuned | Proven |
| Beats, partials, distance from target, nearest key | The formula of a stiff string | Proven, for the stiffness given |
| Lock | Nothing done later moves the targets | Proven, for the numbers a lock keeps. The app saves those with the piano and never works them out again |
| Stiffness of the strings, octave screen, last tuning, which piano, everything heard | Close to the real piano | Measured |

## Where it differs from the prototype on purpose

- **Temperament in thirds** tuned D4, D♯4 and E4 as octaves from strings that weren't tuned yet (`prototype_order_wrong`). They now
  come as fourths up from A3, A♯3 and B3. A tuner should confirm this choice.
- **A locked curve could still move** with Six A's, Least roughness and Tightest partials, which also read the saved strikes. A lock now
  keeps the finished numbers of every curve.
- **The bridge model gave no numbers** for uprights whose lowest plain string is C♯4 or higher. It now uses the last place on the bridge.
- **Many intervals at once** always weighs as if A4 were 440 Hz, so the curve doesn't change with the pitch you tune to. At 435 or
  445 Hz that moves a target by at most 0.025 cents. Its weights are rounded, which moves it by at most 0.00002 cents.

Everything else agrees to better than a millionth of a cent.
