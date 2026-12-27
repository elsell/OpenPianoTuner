### The Tune screen, and the reasons why a sound didn't count.

## The status line: a word, and a few words why

# Why the piano is swept before anything is tuned.
tune-sweep-why = No two pianos have the same strings. The app measures yours first and works out from them where each key belongs. That takes about four minutes.
# $keys (Words) - 31 keys
tune-sweep-why-some = { $keys } measured so far. Go on until the curve has settled, then lock it, and the targets here come from it.
tune-sweep-start = Start the sweep
tune-sweep-go-on = Go on with the sweep

tune-ready = Ready
tune-ready-why = tap Listen to start
tune-ready-why-test = tap Listen, or try the test piano
tune-listening = Listening
tune-listening-why = strike a key and let it ring
# $key (Key) - the only key it listens for
tune-listening-for = Listening for { $key }
tune-listening-for-why = every strike is read as this key
tune-measuring = Measuring
tune-measuring-ring = let it ring
tune-measuring-rest = listening to the rest of the ring
# $key (Key) - the key it may be
tune-measuring-unsure = could be { $key }, waiting for the whole ring
tune-again = Strike again
tune-ignored = Ignored
tune-settled = Settled
# $sure (Number) - from 0 to 1: 0.998
# $give (Words) - ± 0.08 cents
tune-settled-first = first look, sure { $sure }, { $give }
# $sure (Number) - from 0 to 1: 0.998
tune-settled-first-only = first look, sure { $sure }
# $ring (Words) - how long it rang: 2.4 s
# $sure (Number) - from 0 to 1: 0.998
# $give (Words) - ± 0.08 cents
tune-settled-full = full ring { $ring }, sure { $sure }, { $give }
# $ring (Words) - how long it rang: 2.4 s
# $sure (Number) - from 0 to 1: 0.998
tune-settled-full-only = full ring { $ring }, sure { $sure }
tune-strings-apart = Strings apart
# $cents (Number) - 4
tune-strings-apart-why = by { $cents } cents, tune the unison first
# $key (Key) - the key whose pin is being turned
tune-following = Following { $key }
tune-following-live = the number moves with the pin
tune-following-wait = strike it, or turn the pin while it rings
# $cents (Number) - +1.2
# $give (Words) - ± 0.08 cents
# $seconds (Number) - 0.4
tune-following-strike = last strike { $cents } { $give }, read in { $seconds } s
# Said of a key that was hard at the visit before.
# $key (Key) - the key on screen
# $times (Number) - 2.4
slow-times = { $key } took { $times }× as long as most last time
# $key (Key) - the key on screen
# $times (Count) - how often it was gone back to
slow-goes = { $times ->
    [one] went back to { $key } once last time
   *[other] went back to { $key } { $times } times last time
}
# $key (Key) - the key on screen
# $off (Words) - 2.4 cents flat
slow-left = { $key } was left { $off } last time

## Checking the key just tuned against another one, by striking both together

# A button, once the key is in tune.
# $key (Key) - the other key
tune-check-with = Check with { $key }
tune-checking = Checking
# $lower (Key) - the lower key
# $upper (Key) - the upper key
tune-checking-why = { $lower } with { $upper }, let them ring
# $key (Key) - the other key
# $verdict (one of right, fast, slow, none, short) - what the beats said
tune-checked = { $verdict ->
    [right] Right with { $key }
    [fast] Fast with { $key }
    [slow] Slow with { $key }
    [none] No beat with { $key }
   *[short] Too short
}
# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
# $heard (Words) - 9.0 a second
# $expected (Words) - 8.1 a second
tune-checked-why = { interval-inside } beats { $heard }, { $expected } expected
# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
tune-checked-slow = the { interval-inside } hardly beats, and hardly any beat was expected
tune-checked-again = strike both again, equally loud, and let them ring

# $key (Key) - the key it may be
# $sure (Number) - 62, a percentage
tune-probably = Probably { $key }, { $sure }% sure. Strike it again.
# $cents (Number) - 3.1
# $key (Key) - the key to strike
tune-pitch-moved = The pitch moved { $cents } cents since the last strike. Strike { $key } again.

## Why a sound wasn't taken. Each follows "Ignored" or "Sound ignored".

refused-no-partials = it doesn't sound like a string
refused-started-later = the note began after this sound
refused-ringing = the note was already ringing
refused-no-attack = it began too softly for a strike
refused-few-partials = too little of a piano in it
refused-too-short = it was cut short
refused-dies-fast = it died away too fast for a piano
refused-held = it holds instead of fading
refused-slides = its pitch slides, like a voice
refused-no-strike = it doesn't sound like a piano strike
refused-not-sure = not sure that was a piano strike
refused = not a piano strike

## Beside the big note

tune-cents = cents
tune-cents-apart = cents, strings apart
tune-cents-moving = cents, still moving
unison-listening = listening
unison-clean = clean
# $rate (Words) - 1.4/s
unison-beating = beating { $rate }
unison-beating-slowly = beating slowly
unison-beating-plain = beating
# In place of the above while some of the key's strings are muted.
# $open (Number) - 1
# $all (Number) - 3
unison-open = { $open } of { $all } strings
target-equal = equal
# $cents (Number) - +0.4
target-from-equal = { $cents } from equal
trace-steady = steady
# $cents (Number) - 1.4
trace-rising = rising { $cents } cents a second
# $cents (Number) - 1.4
trace-falling = falling { $cents } cents a second

tune-any-key = Any key
# $key (Key) - the only key that counts
tune-only-key = Only { $key }
# $key (Key) - the key a finger is on
tune-picked = Picked { $key }
tune-no-keys = No keys yet
# $count (Count) - keys struck
# $good (Count) - those in tune
tune-keys-summary = { $count } of 88 keys, { $good } in tune

## Beside the name of each graph

# $keys (Words) - 31 keys
# $key (Key) - the key on screen
# $cents (Number) - +1.2
graph-curve = { $keys }, { $key } { $cents }
# $key (Key) - the key on screen
# $hertz (Number) - 440.36
graph-key = { $key }, { $hertz } Hz
# $total (Words) - 42 min 05 s
# $keys (Words) - 31 keys
graph-time = { $total }, { $keys }
# $key (Key) - the key on screen
graph-spectrum = { $key }'s partials, yellow ones didn't fit
# $key (Key) - the key on screen
graph-spectrum-expected = where { $key }'s partials belong
# $key (Key) - the key struck last
# $fit (Count) - partials that fit the string
# $of (Count) - partials heard
# $hertz (Number) - 440.36
# $stiffness (Number) - 0.71
graph-partials = { $key }, { $fit } of { $of } fit, { $hertz } Hz, stiffness { $stiffness } cents
# $strings (Words) - 31 strings
# $low (Number) - −12
# $high (Number) - +20
graph-stiffness = { $strings }, dashes are the curve, { $low } to { $high } cents
graph-stiffness-typical = a typical piano
# $hertz (Count) - 48,000
# $peak (Words) - peak −18 dB
graph-sound = { $hertz } Hz, { $peak }
# $level (Number) - −18
graph-sound-peak = peak { $level } dB
graph-sound-silent = silent
# $partial (Count) - which partial: 1 for the 1st
# $key (Key) - the key on screen
# $hertz (Number) - 440.4
graph-filtered = { NUMBER($partial, type: "ordinal") ->
    [one] { $partial }st partial of { $key }, { $hertz } Hz
    [two] { $partial }nd partial of { $key }, { $hertz } Hz
    [few] { $partial }rd partial of { $key }, { $hertz } Hz
   *[other] { $partial }th partial of { $key }, { $hertz } Hz
}
# $hertz (Number) - 440
graph-filtered-around = around { $hertz } Hz
# $now (Number) - 3
# $bar (Number) - 12
graph-rises = now { $now }, bar { $bar }
# $sure (Number) - 0.998
graph-decisions = sure { $sure }

## The strikes of a key

# $time (Time) - when
# $unison (Words) - beating 1.4/s
strike-detail = { $time }, { $unison }
# Which partial its pitch was read from.
# $partial (Count) - 1 for the 1st
strike-partial = { NUMBER($partial, type: "ordinal") ->
    [one] { $partial }st
    [two] { $partial }nd
    [few] { $partial }rd
   *[other] { $partial }th
}
strike-before = Before
strike-after = After

## What was taken and what wasn't

decision-ignored = Sound ignored
# $key (Key) - the key it probably is
decision-unsure = { $key }?
# $sure (Number) - 0.62
decision-unsure-why = sure { $sure }, waiting for a second strike
# $key (Key) - the key
decision-again = { $key } again
decision-again-why = same strike, kept the first reading
# $key (Key) - the key
decision-taken = { $key } taken
# $key (Key) - the key
decision-taken-both = { $key } taken, both strikes
# $sure (Number) - 0.998
# $partials (Words) - 9 partials
decision-taken-why = sure { $sure }, { $partials }
# $why (Words) - what is said about it, with no full stop
# $needed (Number) - a percentage it had to reach: 90
decision-weighed = { $why }. Needed { $needed }%
# $why (Words) - what is said about it, with no full stop
# $needed (Number) - a percentage it had to reach: 90
# $others (Series) - what else it could have been: A♯4 3%, A3 1%
decision-weighed-others = { $why }. Needed { $needed }%, also { $others }
# $key (Key) - a key it could have been
# $share (Number) - how likely, a percentage: 3
decision-other = { $key } { $share }%

## The line over the note

# $table (one of none, light, medium) - which fixed table the targets come from
banner-table = { $table ->
    [none] Targets come from equal temperament with no stretch, not from this piano's own strings.
    [light] Targets come from the light stretch table, not from this piano's own strings.
   *[medium] Targets come from the medium stretch table, not from this piano's own strings.
}
banner-table-button = Use its curve
banner-raise-needs-sweep = The pitch raise needs a before pass of this visit. Sweep the piano first.
# How far past its target the number on screen is zero while the pitch is raised.
# $key (Key) - the key on screen
# $over (Words) - 3.2 cents sharp
# $before (Words) - 12.0 cents flat
banner-raise = Pitch raise: zero on { $key } is { $over } of its target. It was { $before }.
# $key (Key) - the key on screen
# $over (Words) - 20.0 cents sharp
# $before (Words) - 60.0 cents flat
banner-raise-most = Pitch raise: zero on { $key } is { $over } of its target, the most allowed. It was { $before }.
# $key (Key) - the key on screen
# $before (Words) - on pitch
banner-raise-none = Pitch raise: zero on { $key } is its target. It was { $before }.
# $key (Key) - the key on screen
# $before (Words) - on pitch
banner-raise-none-most = Pitch raise: zero on { $key } is its target, the most allowed. It was { $before }.
banner-plan-button = Plan
banner-lock = The tuning curve isn't locked. Lock it on Sweep so targets come from the strings you measured.
banner-sweep = The tuning curve isn't locked. Sweep the piano first so targets come from its own strings.
banner-sweep-button = Sweep
