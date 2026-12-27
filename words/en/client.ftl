### The Client screen: what a tuning did, for the piano's owner, and the check they can do themselves.

# $date (Date) - when
client-tuned = Tuned { $date }
# $date (Date) - when
client-heard = Heard { $date }
# $date (Date) - when
client-visit-check = { $date }, self-check
# $date (Date) - when
client-visit-now = { $date }, this visit
client-average = Average distance from the curve
client-average-before = before tuning
# $cents (Number) - 8.4
client-average-was = was { $cents }
# $cents (Number) - 1.5
client-within = keys within { $cents } cents
# $cents (Number) - 1.5
# $before (Count) - how many before the tuning
client-within-was = keys within { $cents } cents, was { $before }
client-clean = keys with a clean unison
# $before (Count) - how many before the tuning
client-clean-was = keys with a clean unison, was { $before }
client-stop = Stop
client-play-all = Play all
client-tap = Tap a key to hear it
# $key (Key) - the key heard
# $before (Number) - −8.4
# $after (Number) - +0.3
client-key-both = { $key }: { $before } before, { $after } after
# $key (Key) - the key heard
# $before (Number) - −8.4
client-key-before = { $key }: { $before } before
# $key (Key) - the key heard
# $after (Number) - +0.3
client-key-after = { $key }: { $after } after
# $key (Key) - the key tapped
client-key-none = { $key } wasn't recorded

## The self-check

self-check-title = Piano self-check
self-check-press = Press this key firmly once and let it ring.
self-check-skipped = Skipped. Press this key firmly once and let it ring.
self-check-all = Thank you, that's all the keys.
# $heard (Key) - the key it sounded like
# $wanted (Key) - the key that is lit
self-check-other-key = That sounded like { $heard }. Press the lit key, { $wanted }.
self-check-not-clear = That wasn't clear. Press the lit key once, firmly, and let it ring.
self-check-again = Heard it, but not clearly enough. Press it again and let it ring.
# $key (Key) - the key just read
self-check-got = Got { $key }. Now the next lit key.
self-check-listen = Tap Listen, then press the lit key.
# $n (Count) - 3
# $of (Count) - 9
self-check-progress = Key { $n } of { $of }
# How to find the key that is asked for.
# $key (one of c1, c2, c3, a3, c4, a4, c5, c6, c7) - which
self-check-where = { $key ->
    [c1] The C three octaves below middle C
    [c2] The C two octaves below middle C
    [c3] The C below middle C
    [a3] The A just below middle C
    [c4] Middle C
    [a4] The A just above middle C
    [c5] The C above middle C
    [c6] The C two octaves above middle C
   *[c7] The C three octaves above middle C
}
# $near (Count) - keys in tune
# $of (Count) - keys checked
# $cents (Number) - 1.5
self-check-result = Thank you. { $near } of { $of } keys are within { $cents } cents.
self-check-none-moved = No key moved since the last tuning.
# $keys (List) - A4, C5 and D5
self-check-moved = Moved since the last tuning: { $keys }.
self-check-off = from its target
# $cents (Number) - −2.1
self-check-off-moved = from its target, { $cents } since the last tuning
self-check-moved-badge = Moved
# A client's self-check came as a file and is kept now.
# $day (Day) - when the client made it
# $near (Count) - keys in tune
# $of (Count) - keys checked
# $cents (Number) - 1.5
self-check-opened = Your client's self-check from { $day }: { $near } of { $of } keys are within { $cents } cents.
self-check-here-already = That self-check is here already.
self-check-no-file = That file isn't a self-check. Ask for the one the app makes when the last key is done.
