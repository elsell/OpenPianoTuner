### The Check and Octave screens.

## Intervals

# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
interval =
    { $interval ->
        [third] Tercera mayor
        [sixth] Sexta mayor
        [tenth] Décima mayor
        [seventeenth] Decimoséptima mayor
        [fourth] Cuarta
       *[fifth] Quinta
    }
# A part of the texts below: the same inside a sentence.
# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
interval-inside =
    { $interval ->
        [third] tercera mayor
        [sixth] sexta mayor
        [tenth] décima mayor
        [seventeenth] decimoséptima mayor
        [fourth] cuarta
       *[fifth] quinta
    }

# $cents (Number) - +0.4
check-target = objetivo { $cents }
# $lower (Key) - the lower key
# $upper (Key) - the key checked
# $beats (Words) - 0.4 a second
check-interval = { $lower } con { $upper }, { $beats }
# $lower (Key) - the lower key
# $upper (Key) - the key checked
# $beats (Words) - 0.4 a second
# $heard (Number) - beats a second heard last time: 0.7
check-interval-heard = { $lower } con { $upper }, { $beats }, se oyó { $heard }
# $lower (Key) - the lower key
# $upper (Key) - the key checked
# $beats (Words) - 0.4 a second
check-interval-heard-none = { $lower } con { $upper }, { $beats }, no se oyeron
# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
# $lower (Key) - the lower key
# $upper (Key) - the key checked
check-title = { interval } { $lower } con { $upper }
check-none = Ningún intervalo por debajo de esta tecla
check-none-why = Elige una tecla más aguda: estas comprobaciones necesitan otra tecla por debajo.
check-too-fast = Estos batidos son demasiado rápidos para medirlos. Elige otro intervalo.
# $lower (Key) - the lower key
# $upper (Key) - the key checked
check-strike = Toca { $lower } y { $upper } a la vez y déjalas sonar 2 segundos.
# $lower (Key) - the lower key
# $upper (Key) - the key checked
check-too-short = Ha sido demasiado corto para medirlo. Toca otra vez { $lower } y { $upper } y déjalas sonar.
check-heard-none = ninguno
# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
check-right = Bien. La { interval-inside } bate como pide la curva de este piano.
# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
check-too-slow = Demasiado lento para medirlo, y apenas se esperaban batidos: la { interval-inside } está más o menos bien.
# $beats (Words) - 1.4 a second
check-no-beat = No se oye un batido claro, aunque se esperaban { $beats }. Toca otra vez las dos teclas, con la misma fuerza.
# $much (one of little, much) - how far off it is
# $speed (one of fast, slow) - how it beats
# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
# $cents (Number) - 0.6
# $width (one of wider, narrower) - against the curve
check-off =
    { $much ->
        [little] Un poco { check-speed }
       *[much] Demasiado { check-speed }
    }. La { interval-inside } es unos { $cents } cents { check-width } que en la curva de este piano.
# A part of check-off.
# $speed (one of fast, slow) - how it beats
check-speed =
    { $speed ->
        [fast] rápido
       *[slow] lento
    }
# A part of check-off and octave-verdict.
# $width (one of wider, narrower) - against the curve
check-width =
    { $width ->
        [wider] más ancha
       *[narrower] más estrecha
    }
# The end of a row in the list of saved checks.
# $verdict (one of right, fast, slow, none) - what the beats said
check-verdict =
    { $verdict ->
        [right] Bien
        [fast] Rápido
        [slow] Lento
       *[none] Sin batidos
    }
# $lower (Key) - the lower key
# $upper (Key) - the upper key
check-pair = { $lower } con { $upper }
# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
# $at (Time) - 2:16 PM
# $heard (Words) - 9.0 a second
# $expected (Words) - 8.1 a second
check-saved-detail = { interval }, { $at }, oído: { $heard }, esperado: { $expected }
check-rough = Mientras suena caben menos de dos batidos, así que esto es aproximado.

## Octaves

# Which partials are matched, as tuners say it.
# $kind (one of two-one, four-two, six-three) - which
octave-type =
    { $kind ->
        [two-one] 2:1
        [four-two] 4:2
       *[six-three] 6:3
    }
# $lower (Key) - A3
# $upper (Key) - A4
octave-name = { $lower } a { $upper }
# $lower (Key) - A3
# $upper (Key) - A4
octave-heard = Octava { $lower } con { $upper }
octave-heard-why = dos teclas tocadas a la vez, no cuenta como golpe
# $give (Words) - ± 0.5 cents
# $width (one of pure, wide, narrow) - against a pure 2 to 1
octave-width =
    { $width ->
        [pure] { $give }, 2:1 pura
        [wide] { $give }, más ancha que la pura
       *[narrow] { $give }, más estrecha que la pura
    }
octave-unsure = No es seguro
octave-first-look = Primera lectura
octave-settled = Estable
# The nearest kind of octave.
# $kind (one of two-one, four-two, six-three) - which
octave-pure = Una octava { octave-type } pura
# $kind (one of two-one, four-two, six-three) - which
# $beats (Words) - 0.4 a second
octave-nearest-wide = Lo más cercano es una octava { octave-type } algo ancha ({ $beats })
# $kind (one of two-one, four-two, six-three) - which
# $beats (Words) - 0.4 a second
octave-nearest-narrow = Lo más cercano es una octava { octave-type } algo estrecha ({ $beats })
# $nearest (Words) - one of the three before this, which has no full stop
octave-verdict-right = { $nearest }, justo como pide la curva de este piano.
# $nearest (Words) - one of the three before that, which has no full stop
# $cents (Number) - 0.6
# $width (one of wider, narrower) - against the curve
octave-verdict = { $nearest }, { $cents } cents { check-width } de lo que pide la curva de este piano.
# Which partial of one key is held against which of the other.
# $a (Count) - 4 for the 4th
# $lower (Key) - A3
# $b (Count) - 2 for the 2nd
# $upper (Key) - A4
octave-pair = Parcial { octave-pair-lower } de { $lower } con parcial { octave-pair-upper } de { $upper }
# A part of octave-pair.
# $a (Count) - 4 for the 4th
octave-pair-lower = { $a }
# A part of octave-pair.
# $b (Count) - 2 for the 2nd
octave-pair-upper = { $b }
# $cents (Number) - +1.4
# $beats (Words) - 0.4/s
octave-pair-off = { $cents } c, { $beats }
octave-pair-nearest = El más cercano

octave-guide-width = Anchura
    .about = Cuántos cents tiene de más o de menos, y si la curva de este piano pide más o menos
octave-guide-type = Parciales que coinciden
    .about = A qué tipo de octava se parece más, como 2:1 o 4:2
octave-guide-beats = Batidos
    .about = Con qué rapidez baten las dos teclas entre sí, en número y en forma de onda
