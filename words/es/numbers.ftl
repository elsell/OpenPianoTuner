### Amounts, times and stretches of keys, used all over the app. Digits, decimal marks, signs and dates are written by the rules of the
### language already; what is here is the words and units around them.

# $cents (Number) - with its sign: +1.2
cents = { $cents } cents
# Without a sign, as the size of something.
# $cents (Number) - 4.0
cents-size = { $cents } cents
# The same where there is little room.
# $cents (Number) - +1.4
cents-short = { $cents } c
# How sure a reading is.
# $cents (Number) - 0.08
give-or-take = ± { $cents } cents
# How far the strings of one key are from each other.
# $cents (Number) - 4
strings-apart = abierto { $cents } cents

# Beats a second, short.
# $rate (Number) - 1.4
beats = { $rate }/s
# $rate (Number) - 0.4
beats-long = { $rate } por segundo
beats-none = sin batidos

# $seconds (Number) - 2.4
seconds = { $seconds } s
# A stretch of time as a clock shows it.
# $minutes (Number) - 4
# $seconds (Number) - 05
clock = { $minutes }:{ $seconds }
# $minutes (Number) - 2
# $seconds (Number) - 05
minutes-and-seconds = { $minutes } min { $seconds } s

# $n (Number) - 42
percent = { $n } %
# How much of something is done.
# $n (Count) - 31
# $of (Count) - 88
part-of = { $n } de { $of }

# $from (Key) - the lowest
# $to (Key) - the highest
key-range = { $from } a { $to }
# $from (Day) - the first
# $to (Day) - the last
day-range = del { $from } al { $to }
# A key or something else, and how many cents it is off.
# $key (Key) - C5
# $cents (Number) - −6.8
key-and-cents = { $key } { $cents }
# Two things to say about one thing.
# $a (Words) - the first
# $b (Words) - the second
two-facts = { $a }, { $b }
# Two sentences, each with its own full stop.
# $a (Words) - the first
# $b (Words) - the second
two-sentences = { $a } { $b }

# $count (Count) - how many
strikes =
    { $count ->
        [one] { $count } golpe
       *[other] { $count } golpes
    }
# $count (Count) - how many
keys =
    { $count ->
        [one] { $count } tecla
       *[other] { $count } teclas
    }
# $count (Count) - how many
partials =
    { $count ->
        [one] { $count } parcial
       *[other] { $count } parciales
    }
# $count (Count) - how many
strings =
    { $count ->
        [one] { $count } cuerda
       *[other] { $count } cuerdas
    }

# How far from its pitch something is.
# $cents (Number) - 12.0
# $way (one of level, flat, sharp) - where it lies
flat-or-sharp =
    { $way ->
        [flat] { $cents } cents por debajo
        [sharp] { $cents } cents por encima
       *[level] en su tono
    }

# The size of what is saved.
# $size (Number) - 3.4
megabytes = { $size } MB
megabytes-few = menos de 1 MB
