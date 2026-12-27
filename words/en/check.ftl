### The Check and Octave screens.

## Intervals

# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
interval = { $interval ->
    [third] Major third
    [sixth] Major sixth
    [tenth] Major tenth
    [seventeenth] Major seventeenth
    [fourth] Fourth
   *[fifth] Fifth
}
# A part of the texts below: the same inside a sentence.
# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
interval-inside = { $interval ->
    [third] major third
    [sixth] major sixth
    [tenth] major tenth
    [seventeenth] major seventeenth
    [fourth] fourth
   *[fifth] fifth
}

# $cents (Number) - +0.4
check-target = target { $cents }
# $lower (Key) - the lower key
# $upper (Key) - the key checked
# $beats (Words) - 0.4 a second
check-interval = { $lower } with { $upper }, { $beats }
# $lower (Key) - the lower key
# $upper (Key) - the key checked
# $beats (Words) - 0.4 a second
# $heard (Number) - beats a second heard last time: 0.7
check-interval-heard = { $lower } with { $upper }, { $beats }, heard { $heard }
# $lower (Key) - the lower key
# $upper (Key) - the key checked
# $beats (Words) - 0.4 a second
check-interval-heard-none = { $lower } with { $upper }, { $beats }, heard none
# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
# $lower (Key) - the lower key
# $upper (Key) - the key checked
check-title = { interval } { $lower } with { $upper }
check-none = No interval below this key
check-none-why = Pick a higher key: these checks need another key below it.
check-too-fast = These beats are too fast to time. Pick another interval.
# $lower (Key) - the lower key
# $upper (Key) - the key checked
check-strike = Strike { $lower } and { $upper } together and let them ring for 2 seconds.
# $lower (Key) - the lower key
# $upper (Key) - the key checked
check-too-short = That was too short to time. Strike { $lower } and { $upper } again and let them ring.
check-heard-none = none
# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
check-right = Right. The { interval-inside } beats as this piano's curve asks.
# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
check-too-slow = Too slow to time, and hardly any beat was expected: the { interval-inside } is about right.
# $beats (Words) - 1.4 a second
check-no-beat = No clear beat, though { $beats } was expected. Strike both keys again, equally loud.
# $much (one of little, much) - how far off it is
# $speed (one of fast, slow) - how it beats
# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
# $cents (Number) - 0.6
# $width (one of wider, narrower) - against the curve
check-off = { $much ->
    [little] A little { check-speed }
   *[much] Too { check-speed }
}. The { interval-inside } is about { $cents } cents { check-width } than this piano's curve.
# A part of check-off.
# $speed (one of fast, slow) - how it beats
check-speed = { $speed ->
    [fast] fast
   *[slow] slow
}
# A part of check-off and octave-verdict.
# $width (one of wider, narrower) - against the curve
check-width = { $width ->
    [wider] wider
   *[narrower] narrower
}
# The end of a row in the list of saved checks.
# $verdict (one of right, fast, slow, none) - what the beats said
check-verdict = { $verdict ->
    [right] Right
    [fast] Fast
    [slow] Slow
   *[none] No beat
}
# $lower (Key) - the lower key
# $upper (Key) - the upper key
check-pair = { $lower } with { $upper }
# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
# $at (Time) - 2:16 PM
# $heard (Words) - 9.0 a second
# $expected (Words) - 8.1 a second
check-saved-detail = { interval }, { $at }, { $heard } heard, { $expected } expected
check-rough = Fewer than two beats fit in the ring, so this is rough.

## Octaves

# Which partials are matched, as tuners say it.
# $kind (one of two-one, four-two, six-three) - which
octave-type = { $kind ->
    [two-one] 2 to 1
    [four-two] 4 to 2
   *[six-three] 6 to 3
}
# $lower (Key) - A3
# $upper (Key) - A4
octave-name = { $lower } to { $upper }
# $lower (Key) - A3
# $upper (Key) - A4
octave-heard = Octave { $lower } with { $upper }
octave-heard-why = two keys struck together, not logged as a strike
# $give (Words) - ± 0.5 cents
# $width (one of pure, wide, narrow) - against a pure 2 to 1
octave-width = { $width ->
    [pure] { $give }, pure 2 to 1
    [wide] { $give }, wide of pure
   *[narrow] { $give }, narrow of pure
}
octave-unsure = Not sure
octave-first-look = First look
octave-settled = Settled
# The nearest kind of octave.
# $kind (one of two-one, four-two, six-three) - which
octave-pure = A pure { octave-type } octave
# $kind (one of two-one, four-two, six-three) - which
# $beats (Words) - 0.4 a second
octave-nearest-wide = Nearest to a { octave-type } octave, wide by { $beats }
# $kind (one of two-one, four-two, six-three) - which
# $beats (Words) - 0.4 a second
octave-nearest-narrow = Nearest to a { octave-type } octave, narrow by { $beats }
# $nearest (Words) - one of the three before this, which has no full stop
octave-verdict-right = { $nearest }, just as this piano's curve asks.
# $nearest (Words) - one of the three before that, which has no full stop
# $cents (Number) - 0.6
# $width (one of wider, narrower) - against the curve
octave-verdict = { $nearest }, { $cents } cents { check-width } than this piano's curve asks.
# Which partial of one key is held against which of the other.
# $a (Count) - 4 for the 4th
# $lower (Key) - A3
# $b (Count) - 2 for the 2nd
# $upper (Key) - A4
octave-pair = { octave-pair-lower } of { $lower } with { octave-pair-upper } of { $upper }
# A part of octave-pair.
# $a (Count) - 4 for the 4th
octave-pair-lower = { NUMBER($a, type: "ordinal") ->
    [one] { $a }st
    [two] { $a }nd
    [few] { $a }rd
   *[other] { $a }th
}
# A part of octave-pair.
# $b (Count) - 2 for the 2nd
octave-pair-upper = { NUMBER($b, type: "ordinal") ->
    [one] { $b }st
    [two] { $b }nd
    [few] { $b }rd
   *[other] { $b }th
}
# $cents (Number) - +1.4
# $beats (Words) - 0.4/s
octave-pair-off = { $cents } c, { $beats }
octave-pair-nearest = Nearest

octave-guide-width = Width
    .about = How many cents wide or narrow it is, and whether this piano's curve asks for more or less
octave-guide-type = Matching partials
    .about = Which kind of octave it is nearest to, such as 2 to 1 or 4 to 2
octave-guide-beats = Beats
    .about = How fast the two keys beat against each other, as a number and as a wave
