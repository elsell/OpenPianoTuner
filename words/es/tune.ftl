### The Tune screen, and the reasons why a sound didn't count.

## The status line: a word, and a few words why

# Why the piano is swept before anything is tuned.
tune-sweep-why = No hay dos pianos con las mismas cuerdas. La app mide primero las del tuyo y con ellas calcula dónde va cada tecla. Son unos cuatro minutos.
# $keys (Words) - 31 keys
tune-sweep-why-some = Ya hay medidas de { $keys }. Sigue hasta que la curva esté estable y fíjala: los objetivos de aquí saldrán de ella.
tune-sweep-start = Empezar el barrido
tune-sweep-go-on = Seguir con el barrido

tune-ready = Listo
tune-ready-why = pulsa Escuchar para empezar
tune-ready-why-test = pulsa Escuchar o usa el piano de prueba
tune-listening = Escuchando
tune-listening-why = toca una tecla y déjala sonar
# $key (Key) - the only key it listens for
tune-listening-for = Escuchando { $key }
tune-listening-for-why = cada golpe se lee como esta tecla
tune-measuring = Midiendo
tune-measuring-ring = déjala sonar
tune-measuring-rest = escuchando el resto del sonido
# $key (Key) - the key it may be
tune-measuring-unsure = podría ser { $key }, esperando el sonido completo
tune-again = Toca otra vez
tune-ignored = Ignorado
tune-settled = Estable
# $sure (Number) - from 0 to 1: 0.998
# $give (Words) - ± 0.08 cents
tune-settled-first = primera lectura, certeza { $sure }, { $give }
# $sure (Number) - from 0 to 1: 0.998
tune-settled-first-only = primera lectura, certeza { $sure }
# $ring (Words) - how long it rang: 2.4 s
# $sure (Number) - from 0 to 1: 0.998
# $give (Words) - ± 0.08 cents
tune-settled-full = sonido completo { $ring }, certeza { $sure }, { $give }
# $ring (Words) - how long it rang: 2.4 s
# $sure (Number) - from 0 to 1: 0.998
tune-settled-full-only = sonido completo { $ring }, certeza { $sure }
tune-strings-apart = Unísono abierto
# $cents (Number) - 4
tune-strings-apart-why = { $cents } cents, afina primero el unísono
# $key (Key) - the key whose pin is being turned
tune-following = Siguiendo { $key }
tune-following-live = el número se mueve con la clavija
tune-following-wait = tócala, o gira la clavija mientras suena
# $cents (Number) - +1.2
# $give (Words) - ± 0.08 cents
# $seconds (Number) - 0.4
tune-following-strike = último golpe { $cents } { $give }, leído en { $seconds } s
# Said of a key that was hard at the visit before.
# $key (Key) - the key on screen
# $times (Number) - 2.4
slow-times = { $key } llevó { $times }× más de lo normal la última vez
# $key (Key) - the key on screen
# $times (Count) - how often it was gone back to
slow-goes =
    { $times ->
        [one] la última vez volviste a { $key } una vez
       *[other] la última vez volviste a { $key } { $times } veces
    }
# $key (Key) - the key on screen
# $off (Words) - 2.4 cents flat
slow-left = la última vez { $key } quedó { $off }

## Checking the key just tuned against another one, by striking both together

# A button, once the key is in tune.
# $key (Key) - the other key
tune-check-with = Comprobar con { $key }
tune-checking = Comprobando
# $lower (Key) - the lower key
# $upper (Key) - the upper key
tune-checking-why = { $lower } con { $upper }, déjalas sonar
# $key (Key) - the other key
# $verdict (one of right, fast, slow, none, short) - what the beats said
tune-checked =
    { $verdict ->
        [right] Bien con { $key }
        [fast] Rápido con { $key }
        [slow] Lento con { $key }
        [none] Sin batidos con { $key }
       *[short] Demasiado corto
    }
# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
# $heard (Words) - 9.0 a second
# $expected (Words) - 8.1 a second
tune-checked-why = la { interval-inside } bate { $heard }, lo esperado es { $expected }
# $interval (one of third, sixth, tenth, seventeenth, fourth, fifth) - which
tune-checked-slow = la { interval-inside } apenas bate, y apenas se esperaban batidos
tune-checked-again = toca otra vez las dos, con la misma fuerza, y déjalas sonar

# $key (Key) - the key it may be
# $sure (Number) - 62, a percentage
tune-probably = Probablemente { $key }, { $sure } % de certeza. Tócala otra vez.
# $cents (Number) - 3.1
# $key (Key) - the key to strike
tune-pitch-moved = El tono se ha movido { $cents } cents desde el último golpe. Toca { $key } otra vez.

## Why a sound wasn't taken. Each follows "Ignored" or "Sound ignored".

refused-no-partials = no suena como una cuerda
refused-started-later = la nota empezó después de este sonido
refused-ringing = la nota ya estaba sonando
refused-no-attack = empezó con demasiada suavidad para ser un golpe
refused-few-partials = tiene muy poco de piano
refused-too-short = se cortó enseguida
refused-dies-fast = se apagó demasiado rápido para ser un piano
refused-held = se mantiene en vez de apagarse
refused-slides = su tono se desliza, como una voz
refused-no-strike = no suena como una tecla de piano
refused-not-sure = no es seguro que fuera una tecla de piano
refused = no es una tecla de piano

## Beside the big note

tune-cents = cents
tune-cents-apart = cents, unísono abierto
tune-cents-moving = cents, aún se mueve
unison-listening = escuchando
unison-clean = limpio
# $rate (Words) - 1.4/s
unison-beating = bate { $rate }
unison-beating-slowly = bate despacio
unison-beating-plain = bate
# In place of the above while some of the key's strings are muted.
# $open (Number) - 1
# $all (Number) - 3
unison-open = { $open } de { $all } cuerdas
target-equal = igual
# $cents (Number) - +0.4
target-from-equal = { $cents } del igual
trace-steady = quieto
# $cents (Number) - 1.4
trace-rising = sube { $cents } cents por segundo
# $cents (Number) - 1.4
trace-falling = baja { $cents } cents por segundo

tune-any-key = Cualquier tecla
# $key (Key) - the only key that counts
tune-only-key = Solo { $key }
# $key (Key) - the key a finger is on
tune-picked = Elegida { $key }
tune-no-keys = Aún no hay teclas
# $count (Count) - keys struck
# $good (Count) - those in tune
tune-keys-summary = { $count } de 88 teclas, { $good } en su tono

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
graph-spectrum = parciales de { $key }, los amarillos no encajan
# $key (Key) - the key on screen
graph-spectrum-expected = dónde van los parciales de { $key }
# $key (Key) - the key struck last
# $fit (Count) - partials that fit the string
# $of (Count) - partials heard
# $hertz (Number) - 440.36
# $stiffness (Number) - 0.71
graph-partials = { $key }, encajan { $fit } de { $of }, { $hertz } Hz, rigidez { $stiffness } cents
# $strings (Words) - 31 strings
# $low (Number) - −12
# $high (Number) - +20
graph-stiffness = { $strings }, a trazos la curva, de { $low } a { $high } cents
graph-stiffness-typical = un piano típico
# $hertz (Count) - 48,000
# $peak (Words) - peak −18 dB
graph-sound = { $hertz } Hz, { $peak }
# $level (Number) - −18
graph-sound-peak = pico { $level } dB
graph-sound-silent = silencio
# $partial (Count) - which partial: 1 for the 1st
# $key (Key) - the key on screen
# $hertz (Number) - 440.4
graph-filtered = parcial { $partial } de { $key }, { $hertz } Hz
# $hertz (Number) - 440
graph-filtered-around = alrededor de { $hertz } Hz
# $now (Number) - 3
# $bar (Number) - 12
graph-rises = ahora { $now }, umbral { $bar }
# $sure (Number) - 0.998
graph-decisions = certeza { $sure }

## The strikes of a key

# $time (Time) - when
# $unison (Words) - beating 1.4/s
strike-detail = { $time }, { $unison }
# Which partial its pitch was read from.
# $partial (Count) - 1 for the 1st
strike-partial = { $partial }.º
strike-before = Antes
strike-after = Después

## What was taken and what wasn't

decision-ignored = Sonido ignorado
# $key (Key) - the key it probably is
decision-unsure = ¿{ $key }?
# $sure (Number) - 0.62
decision-unsure-why = certeza { $sure }, esperando un segundo golpe
# $key (Key) - the key
decision-again = { $key } otra vez
decision-again-why = mismo golpe, se mantiene la primera lectura
# $key (Key) - the key
decision-taken = { $key } aceptada
# $key (Key) - the key
decision-taken-both = { $key } aceptada, los dos golpes
# $sure (Number) - 0.998
# $partials (Words) - 9 partials
decision-taken-why = certeza { $sure }, { $partials }
# $why (Words) - what is said about it, with no full stop
# $needed (Number) - a percentage it had to reach: 90
decision-weighed = { $why }. Necesitaba { $needed } %
# $why (Words) - what is said about it, with no full stop
# $needed (Number) - a percentage it had to reach: 90
# $others (Series) - what else it could have been: A♯4 3%, A3 1%
decision-weighed-others = { $why }. Necesitaba { $needed } %, también { $others }
# $key (Key) - a key it could have been
# $share (Number) - how likely, a percentage: 3
decision-other = { $key } { $share } %

## The line over the note

# $table (one of none, light, medium) - which fixed table the targets come from
banner-table =
    { $table ->
        [none] Los objetivos salen del temperamento igual sin estiramiento, no de las cuerdas de este piano.
        [light] Los objetivos salen de la tabla de estiramiento ligero, no de las cuerdas de este piano.
       *[medium] Los objetivos salen de la tabla de estiramiento medio, no de las cuerdas de este piano.
    }
banner-table-button = Usar su curva
banner-raise-needs-sweep = La subida de tono necesita una pasada previa de esta visita. Haz primero el barrido del piano.
# How far past its target the number on screen is zero while the pitch is raised.
# $key (Key) - the key on screen
# $over (Words) - 3.2 cents sharp
# $before (Words) - 12.0 cents flat
banner-raise = Subida de tono: el cero de { $key } está { $over } de su objetivo. Estaba { $before }.
# $key (Key) - the key on screen
# $over (Words) - 20.0 cents sharp
# $before (Words) - 60.0 cents flat
banner-raise-most = Subida de tono: el cero de { $key } está { $over } de su objetivo, el máximo permitido. Estaba { $before }.
# $key (Key) - the key on screen
# $before (Words) - on pitch
banner-raise-none = Subida de tono: el cero de { $key } es su objetivo. Estaba { $before }.
# $key (Key) - the key on screen
# $before (Words) - on pitch
banner-raise-none-most = Subida de tono: el cero de { $key } es su objetivo, el máximo permitido. Estaba { $before }.
banner-plan-button = Plan
banner-lock = La curva de afinación no está fijada. Fíjala en Barrido para que los objetivos salgan de las cuerdas que has medido.
banner-sweep = La curva de afinación no está fijada. Haz primero el barrido del piano para que los objetivos salgan de sus propias cuerdas.
banner-sweep-button = Barrido
