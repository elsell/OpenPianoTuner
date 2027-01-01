### Tuning curves, temperaments, pitch raises and orders: their names, what they do, and the screens to pick them on.

## Tuning curves. `.about` says what it does, `.inside` is its name in the middle of a sentence.

curve-reblitz = Reblitz's octaves
    .inside = Reblitz's octaves
    .about = Follows the octave advice in Arthur Reblitz's book on piano servicing: 4:2 octaves without beats in the middle, a little wide on both sides, and the purest octaves from { KEY("C7") } up. The author had no part in it.
curve-blend = Octave blend
    .inside = octave blend
    .about = Works outward from { KEY("A4") } in octaves: 6:3 and wider in the bass, 4:2 in the middle, easing to 2:1 at the top.
curve-interval-weighted = Many intervals at once
    .inside = many intervals at once
    .about = Finds the best compromise between octaves, twelfths, double octaves, fifths and fourths over the whole piano at once.
curve-pure-twelfths = Pure twelfths
    .inside = pure twelfths
    .about = Makes every octave and a fifth still. Octaves come out slightly wide and the piano sounds open.
curve-register-mix = A mix for each register
    .inside = A mix for each register
    .about = Sets { KEY("A3") } to { KEY("A4") } first, then each key outward from two or three intervals, with a different mix in the bass, middle and treble.
curve-six-as = Six A's
    .inside = six A's
    .about = Builds the tuning from the A's alone and fills in the keys between them. Quick to measure, but only as good as those few readings.
curve-two-intervals = Two intervals
    .inside = two intervals
    .about = The smoothest curve that keeps 6:3 octaves still at the bottom and double octaves still at the top.
curve-least-roughness = Least roughness
    .inside = least roughness
    .about = Makes each octave as wide as sounds smoothest, going by how loud this piano's own partials are.
curve-lowest-entropy = Tightest partials
    .inside = tightest partials
    .about = Moves every key by small steps until the partials of the whole piano line up as tightly as they can. Takes a moment to work out.
curve-table-none = Equal temperament, no stretch
    .about = Every key at its calculated pitch. The same for every piano, whatever its strings.
curve-table-light = Light stretch table
    .about = Treble 12 cents sharp and bass 8 cents flat at the ends. The same for every piano.
curve-table-medium = Medium stretch table
    .about = Twice the light table. The same for every piano.

curves-typical = No targets from this piano yet, so these are for a typical one.
# $count (Count) - keys measured
curves-from = { $count ->
    [one] From { $count } measured key; the heavy line is in use.
   *[other] From { $count } measured keys; the heavy line is in use.
}
# $asked (Words) - the name of the curve that was picked
# $used (Words) - the name of the one used in its place, for the middle of a sentence
curves-cannot = { $asked } can't be worked out for these strings, so the targets come from the { $used }.
# $key (Key) - where they differ most
# $cents (Number) - 9
curves-differ = The methods differ most at { $key }, by { $cents } cents.
# $title (Words) - the name of a curve
# $cents (Number) - 0.4
curves-nearest = This sweep lies nearest to "{ $title }", { $cents } cents away on average.
# $keys (Words) - 31 keys
curves-sweep-before = { $keys } from the before pass of this visit
# $keys (Words) - 31 keys
curves-sweep-after = { $keys } from the after pass of this visit

## How the stiffness of all strings is worked out from the ones measured

keyboard-fit-lines = Two smooth lines
    .about = Draws one smooth line through the wound strings and one through the plain strings. Works from a few keys, and one bad reading can't bend it far.
keyboard-fit-readings = Follow the readings
    .about = Starts from the two smooth lines, then follows what this piano's own strings show on each side of the break. Best after a full sweep.
keyboard-fit-own = Each string its own
    .about = Every key you struck keeps its own reading, and the rest are filled in from their neighbours. A bad reading stays in, so strike with care.
fit-locked = The curve is locked, so this moves no target until you unlock it.
# $keys (Series) - A0 to B2, D♯3
fit-worth-striking = Worth striking, because their neighbours don't settle them: { $keys }.
# $keys (Series) - A0 to B2, D♯3
fit-safe-to-skip = Safe to skip: { $keys }.

## How the stiffness of one string is worked out

string-fit-weighted = Weighted line
    .about = Uses every partial it heard, trusts the clear ones most and leaves out any that don't fit the string.
string-fit-straightest = Straightest line
    .about = Finds the string that most of the partials agree on, so one or two false ones hardly matter.
string-fit-longer = Longer listen at the top
    .about = Like the weighted line, but from { KEY("C6") } up it listens to more of each ring. Repeat strikes of the top strings then agree better.
string-fit-pairs = Middle of all pairs
    .about = Works out the stiffness from every pair of partials and takes the middle answer.

## Temperaments. `.music` is the period whose music it suits.

# Marks the choice that fits nearly everyone.
# $title (Words) - its name
recommended = { $title } (recommended)
temperament-equal = Equal
    .music = any, and nearly all since 1900
    .about = Every key sounds alike, as players expect. Use it unless someone asks for another. Experts date its start on pianos anywhere from about 1835 to after 1900.
temperament-koval = Koval 1.3
    .about = Modern, by Ron Koval. It stays within 1.3 cents of equal, so most players won't notice that plain keys such as { KEY("C") } and { KEY("G") } are slightly calmer.
temperament-moore = Moore
    .music = about 1850 to 1900
    .about = How a tuner at Moore and Moore in London left a piano in 1885. Plain keys are a little warmer, and far ones have a little more edge.
temperament-ebvt = EBVT III
    .about = Modern, by Bill Bremmer, in the Victorian style. Thirds are calmer around { KEY("C") } and busier around { KEY("F♯") }. For players who like to hear keys differ.
temperament-coleman = Coleman 11
    .about = Modern, by Jim Coleman, close to how Broadwood tuned in 1885. Plain keys sound sweeter, and every key can be played. Recorded with Grieg.
temperament-broadwood = Broadwood's Best
    .music = about 1850 to 1900
    .about = How one of Broadwood's best tuners in London left a piano in 1885. They called it equal, yet plain keys came out warmer than far ones.
temperament-young-1 = Young no. 1
    .music = about 1780 to 1830
    .about = Plain keys are calm, and keys with many sharps or flats are bright. Proposed by Thomas Young in 1799. It never caught on then, but has been recorded with Beethoven.
temperament-young-2 = Young no. 2
    .music = about 1700 to 1830
    .about = Young's simpler version, almost the same as Vallotti. The colour changes clearly from key to key, and every key can be played.
temperament-vallotti = Vallotti
    .music = about 1700 to 1800
    .about = Calm around { KEY("F") } and { KEY("C") }, bright in the far keys, and every key can be played. Common for Baroque music today, though few seem to have used it back then.
temperament-kirnberger = Kirnberger III
    .music = about 1750 to 1800
    .about = { KEY("C") } to { KEY("E") } is a pure third, and the far keys are strong. For music in few sharps or flats. Kirnberger studied with Bach, which doesn't show that Bach used it.
temperament-werckmeister = Werckmeister III
    .music = about 1690 to 1750
    .about = Plain keys are calm and far ones are harsh. Published in 1691 for organs, and used today for Bach and the generation before him.
temperament-meantone = Quarter-comma meantone
    .music = about 1500 to 1700
    .about = Eight pure thirds, but keys such as { KEY("F♯") } and { KEY("C♯") } major can't be used. For Renaissance and early Baroque music. English organs kept it into the 1800s.
temperament-sixth-comma = Sixth-comma meantone

# Under a temperament's name: two lines.
# $years (Words) - about 1700 to 1800
# $about (Words) - what it does
temperament-detail =
    Music: { $years }
    { $about }
temperament-any-music = any, with no period of its own
temperament-text-equal = Every key sounds alike. The usual choice.
# $years (Words) - about 1700 to 1800
temperament-text = Suits music of { $years }.
temperament-text-modern = Modern, for music of any period.
temperament-in-use-equal = In use: Equal.
# $title (Words) - its name
# $notes (Series) - A 0.0, A♯ −1.2, and so on for all twelve
temperament-in-use = In use: { $title }. Cents from equal, on top of the curve: { $notes }.
# $note (Note) - A♯, with no octave
# $cents (Number) - −1.2
temperament-note = { $note } { $cents }
temperament-graph-equal = The graph is this piano's tuning curve. Pick another temperament to see which notes it moves.
# $title (Words) - its name
temperament-graph = The heavy line is this piano's tuning curve in { $title }, and the thin one is the same curve in Equal.

## Pitch raises. `.about` says what it does.

raise-off = Off
    .about = Tune straight to the target. Fine for a piano within about 10 cents of pitch.
raise-six-below = Six keys below
    .about = Averages how flat the six keys below were, and aims past by a share of that: about 12% in the bass, up to 38% in the treble.
raise-last-seven = Last seven keys
    .about = The same idea, but this key counts too and the nearest count most. It follows sooner where a piano is flat in patches.
raise-own = Its own flatness
    .about = Goes by this key alone: 10% of how flat it was on wound strings, 30% on plain ones, 36% from { KEY("F5") } up. One bad reading goes straight into the target.
raise-every-eighth = Every eighth key
    .about = One key's flatness serves for it and the next seven: a quarter of it, or a third just above the break. Coarse, as it misses how those keys differ.
raise-bridge = Bridge model
    .about = Works out how far the strings still to come will press the bridge down, so it aims less far past. Calculated from typical pianos, not measured on yours.

# Marks the pitch raise to start with.
# $title (Words) - its name
raise-good-default = { $title } (good default)
# The line before the others under that one's name.
# $detail (Words) - those lines
raise-start-here =
    Not sure? Start here: it comes from a CyberTuner patent of 1998.
    { $detail }

# Under a pitch raise's name: three lines.
# $order (one of up, tenor, any) - the order to tune in with it
# $about (Words) - what it does
# $low (Number) - cents past the target at A1
# $middle (Number) - at A4
# $high (Number) - at A6
raise-detail =
    { $order ->
        [up] Tune: from { KEY("A0") } up to { KEY("C8") }, unisons as you go
        [tenor] Tune: from the tenor up to { KEY("C8") }, then the bass downward
       *[any] Tune: in any order
    }
    { $about }
    If all is 40 cents flat: { $low } cents past at { KEY("A1") }, { $middle } at { KEY("A4") }, { $high } at { KEY("A6") }.
# $middle (Words) - 12.0 cents flat
# $advice (Words) - a sentence: how to go about it
raise-before = The before pass is { $middle } in the middle. { $advice }
raise-advice-close = Close to pitch. Tune straight to the target.
raise-advice-one = One pass, either straight to the target or with a small pitch raise.
raise-advice-fine = One pass with the pitch raise on, then a fine pass.
raise-advice-sweep = One pass with the pitch raise on, then sweep again and fine tune.
raise-advice-rough = More than 50 cents off. Make a rough pass first, then sweep again and tune. Old or rusty strings can break.
raise-needs-sweep = It needs a before pass of this visit to work from.
raise-not-on = You tune straight to the target. Turn it on for a piano more than about 10 cents from pitch.
raise-graph = The thin line is the target and the heavy one is where to aim. The faint ones are the other ways to guess.
raise-graph-example = The thin line is the target and the heavy one is where to aim, on a piano 40 cents flat until this visit has a before pass.
raise-graph-off = The heavy line is the target. The faint ones are where each way to guess would aim.
raise-graph-off-example = The heavy line is the target. The faint ones are where each way to guess would aim on a piano 40 cents flat, until this visit has a before pass.
# $order (Words) - the name of an order
raise-other-order = This pitch raise was made for the order "{ $order }". In another order its amounts are off.

## Tuning orders

order-free = My own order
    .about = No guide. Strike any key.
order-up = { KEY("A0") } up to { KEY("C8") }
    .about = Every key in turn, with its unisons. Most pitch raise methods expect this order.
order-tenor = Tenor up, then bass down
    .about = From the lowest plain string up to { KEY("C8") }, then from the top of the wound strings down to { KEY("A0") }.
order-thirds = Temperament in thirds
    .about = Splits the octaves between { KEY("A2") } and { KEY("A4") } into thirds, then fills in with fourths. Any error shows up at the last step, where you share it out.
order-windows = Beat windows
    .about = Each new key must beat faster than one interval and slower than another, so every step is a yes or no.
order-circle = Fourths and fifths
    .about = Goes around by fourths and fifths from { KEY("A3") } and ends where it began.

## The steps of an order

# $n (Count) - 4
# $of (Count) - 88
# $key (Key) - the key to tune
step-now = Step { $n } of { $of }, { $key }
# $n (Count) - 4
# $of (Count) - 88
# $key (Key) - the key to tune
# $what (Words) - what to do and hear, for the middle of a sentence
step-now-do = Step { $n } of { $of }, { $key }: { $what }
# $n (Count) - 4
# $key (Key) - the key to tune
step-title = { $n }. { $key }
# Two things to do or hear at one step.
# $a (Words) - the first
# $b (Words) - the second
step-both = { $a }; { $b }
# $at (one of start, middle) - whether it starts a sentence or stands inside one
step-fork = { $at ->
    [start] Set it to your fork, or to its target
   *[middle] set it to your fork, or to its target
}
# How to tune a key from one that is done.
# $interval (one of minor-third, third, fourth, fifth, sixth, octave) - which
# $way (one of up, down) - from the other key to this one
# $from (Key) - the other key
# $at (one of start, middle) - whether it starts a sentence or stands inside one
step-from = { $at ->
    [start] { $interval ->
        [minor-third] Minor third
        [third] Third
        [fourth] Fourth
        [fifth] Fifth
        [sixth] Sixth
       *[octave] Octave
    }
   *[middle] { $interval ->
        [minor-third] minor third
        [third] third
        [fourth] fourth
        [fifth] fifth
        [sixth] sixth
       *[octave] octave
    }
} { $way ->
    [up] up
   *[down] down
} from { $from }
# $step (Words) - step-from
step-wide-4-2 = { $step }, a cent wide as a 4:2 octave
# $step (Words) - step-from
step-wide-6-3 = { $step }, a cent wide as a 6:3 octave
# $step (Words) - step-from
# $low (Key) - G3
# $high (Key) - B3
step-share-out = { $step }. Then check { $low }–{ $high }: a quarter of its error belongs to each of the last four fourths
# $step (Words) - step-from
step-no-beat = { $step }, with no beat
# $step (Words) - step-from
step-even = { $step }. The thirds speed up evenly from here
# $step (Words) - step-from
# $low (Key) - D4
# $high (Key) - G4
step-circle = { $step }. Then check { $low }–{ $high }, where the circle closes
# An interval to listen to.
# $lower (Key) - the lower key
# $upper (Key) - the upper key
# $beats (Words) - 2.3 a second
step-check = { $lower } with { $upper } { $beats }
# The same, held between two others.
# $lower (Key) - the lower key
# $upper (Key) - the upper key
# $beats (Words) - 2.3 a second
# $slow-lower (Key) - the interval that beats slower
# $slow-upper (Key) - its upper key
# $slow-beats (Words) - 2.0 a second
# $fast-lower (Key) - the interval that beats faster
# $fast-upper (Key) - its upper key
# $fast-beats (Words) - 2.6 a second
step-check-between = { $lower } with { $upper } { $beats }, faster than { $slow-lower } with { $slow-upper } at { $slow-beats } and slower than { $fast-lower } with { $fast-upper } at { $fast-beats }

## The last tuning, read from the sweep

# The temperament that was set, as the start of a report.
# $family (one of equal, mild, strong, meantone) - which kind
last-is = { $family ->
    [equal] Equal temperament, or very close to it
    [mild] A mildly unequal temperament
    [strong] A strongly unequal temperament
   *[meantone] A meantone temperament
}
# $family (one of equal, mild, strong, meantone) - which kind
last-is-probably = { $family ->
    [equal] Probably equal temperament, or very close to it
    [mild] Probably a mildly unequal temperament
    [strong] Probably a strongly unequal temperament
   *[meantone] Probably a meantone temperament
}
last-unknown = Can't tell which temperament
# $keys (Words) - 88 keys
# $date (Date) - when
last-from = From { $keys } of the before pass on { $date }.
# $cents (Number) - 6
last-uneven = The keys have drifted too unevenly, about { $cents } cents each, for any pattern to be trusted.
# $cents (Number) - 6
last-drifted = The keys have drifted about { $cents } cents each on their own, as much as the temperaments differ.
last-stretched = The octaves were stretched, as a tuner or a tuning app does it.
last-not-stretched = The octaves weren't stretched, as with a plain chromatic tuner.
# $cents (Number) - 12
# $way (one of level, flat, sharp) - against A440
# $low (Number) - 436
# $high (Number) - 441
last-pitch = { $way ->
    [flat] The middle now sits { $cents } cents flat of A440, so the last { KEY("A4") } was somewhere from { $low } to { $high } Hz.
    [sharp] The middle now sits { $cents } cents sharp of A440, so the last { KEY("A4") } was somewhere from { $low } to { $high } Hz.
   *[level] The middle now sits at A440, so the last { KEY("A4") } was somewhere from { $low } to { $high } Hz.
}
last-wetter = The room is probably wetter than it was then: the notes just above the bass strings went sharp of the rest.
last-drier = The room is probably drier than it was then: the notes just above the bass strings went flat of the rest.
# $keys (List) - C5 −6.8, D5 +4.1 and 3 more
last-out-of-line = Out of line with their neighbours: { $keys }.
# $count (Count) - keys not named
last-more = { $count } more
# $family (one of equal, mild, strong, meantone) - which kind
last-family = { $family ->
    [equal] Equal, or nearly
    [mild] Mildly unequal
    [strong] Strongly unequal
   *[meantone] Meantone
}
# $first (Words) - the name of the nearest temperament
# $second (Words) - the name of the next
last-nearest = Nearest: { $first }, then { $second }
last-other = None of these
