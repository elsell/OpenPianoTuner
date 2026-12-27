### The Sweep screen: every key struck once, to learn the piano's own strings.

sweep-first = Strike each key once from { KEY("A0") } up, firmly, and let it ring about 2 seconds.
sweep-first-after = Strike each key once more from { KEY("A0") } up, now that it is tuned.
# $key (Key) - where to go on
sweep-go-on = Go on with { $key }.
sweep-pass-done = This pass is done.
# $key (Key) - the key to strike
sweep-strike = Strike { $key }.
# $key (Key) - the key left out
sweep-skipped = { $key } skipped.
# $key (Key) - the first of them
sweep-redo = Weak and skipped keys once more, from { $key }.
# $said (Words) - a sentence about the key before
# $key (Key) - the key to strike
sweep-next = { $said } Next { $key }.
# $time (Words) - 4:10
# $keys (List) - 80 good, 5 weak and 3 skipped
sweep-done = Done in { $time }: { $keys }. Lock the curve, then tune.
# $time (Words) - 4:10
# $keys (List) - 80 good, 5 weak and 3 skipped
sweep-done-after = Done in { $time }: { $keys }. The Client screen shows what changed.
# $count (Count) - keys read well
sweep-count-good = { $count } good
# $count (Count) - keys whose strikes don't agree
sweep-count-weak = { $count } weak
# $count (Count) - keys whose stiffness couldn't be measured
sweep-count-pitch-only = { $count } pitch only
# $count (Count) - keys left out
sweep-count-skipped = { $count } skipped
# $key (Key) - the key asked for
sweep-no-strike = No clear strike there. Strike { $key }.
# $key (Key) - the key asked for
sweep-waiting-for = waiting for { $key }
# $heard (Key) - the key it sounded like
# $wanted (Key) - the key asked for
sweep-other-key = That sounded like { $heard }, not { $wanted }. Strike { $wanted }, or tap { $heard } on the keyboard to go there.
# $key (Key) - the key asked for
sweep-not-clear = That wasn't clear. Strike { $key } again.
# $key (Key) - the key asked for
sweep-not = Not { $key }
# $key (Key) - the key it sounded like
# $sure (Number) - 0.62
sweep-heard = heard { $key }, sure { $sure }
# $key (Key) - the key
# $count (Count) - strikes so far
sweep-weak = { $key } is still loose after { $count } strikes, so it is marked weak.
# $key (Key) - the key
sweep-pitch-only = { $key } read, but it has too few partials to measure its stiffness.
# $key (Key) - the key
sweep-read = { $key } read.
# $key (Key) - the key
sweep-again-partials = Strike { $key } again: too few partials came through.
# $key (Key) - the key
sweep-again-loose = Strike { $key } again: its strikes don't agree well enough yet.
# $keys (Words) - 88 keys
sweep-locked = Curve locked on { $keys }. Targets on Tune come from it now.
sweep-unlocked = Curve unlocked. Targets follow the strikes so far.

sweep-state-ring = Let it ring
sweep-state-again = Once more
sweep-state-all = All read
sweep-state-listen = Tap Listen, then strike it
sweep-state-waiting = Waiting for a strike
# $cents (Number) - 0.31
# $give (Number) - 0.01
sweep-stiffness = { $cents } ± { $give } cents
# How well the last key was read.
# $key (Key) - the key
# $quality (one of good, weak, pitch-only, again) - how well
sweep-fit = { $quality ->
    [good] { $key }, good
    [weak] { $key }, weak
    [pitch-only] { $key }, pitch only
   *[again] { $key }, again
}
sweep-measured-none = Nothing measured yet
# $strings (Words) - 31 strings
sweep-measured = { $strings } measured
# $date (Date) - when
sweep-curve-locked = Locked { $date }
sweep-curve-settled = Settled
# $cents (Number) - 0.4
sweep-curve-settling-by = Settling, last change { $cents } cents
sweep-curve-settling = Settling
sweep-curve-typical = A typical piano until keys are read
# $keys (Words) - 88 keys
sweep-lock-state = Locked on { $keys }
sweep-lock-state-none = Not locked
