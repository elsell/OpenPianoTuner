### Guided recordings to train the app's hearing with.

## The parts

recording-sweep = Cada tecla una vez
    .about = La parte más útil, mejor antes de afinar.
recording-room = La sala
    .about = Cómo suena la sala sin que nadie toque.
recording-ends = Graves y agudos, flojo y fuerte
    .about = Las teclas más difíciles de oír.
recording-octaves = Octavas a la vez
    .about = Dos teclas a la vez, a lo largo del teclado.
recording-release = Mantener y soltar
    .about = Cómo afectan los apagadores a la lectura.
recording-noise = Ruidos de la sala sobre una nota
    .about = Hablar, dar palmadas y golpear mientras suena una tecla.
recording-checks = Intervalos de comprobación
    .about = Batidos reales, para medirlos y compararlos con los esperados.
recording-unisons = Una cuerda y luego todas
    .about = Hace falta una tira de fieltro.
recording-pins = Girar una clavija
    .about = Mientras afinas, en cuatro teclas.
# $count (Count) - how long it takes
# $about (Words) - a sentence about the part
recording-part-seconds =
    { $count ->
        [one] { $count } segundo. { $about }
       *[other] { $count } segundos. { $about }
    }
# $count (Count) - how long it takes
# $about (Words) - a sentence about the part
recording-part-minutes =
    { $count ->
        [one] { $count } minuto. { $about }
       *[other] { $count } minutos. { $about }
    }
recording-part-done = Hecha
# $part (Words) - the name of a part
recording-all = { $part }: todo grabado.

## What to do

recording-quiet = Silencio
recording-talk = Hablar
recording-do-quiet = Mantén la sala en silencio y no toques el piano.
recording-do-talk = Habla con voz normal, sin tocar.
# $key (Key) - the key
recording-do-one-string = Apaga todas las cuerdas de { $key } menos una, pulsa Listo, toca la tecla una vez y déjala sonar.
# $key (Key) - the key
recording-do-all-strings = Quita el fieltro, pulsa Listo, toca { $key } una vez y déjala sonar.
# $how (one of medium, softly, loudly) - how hard
recording-do-strike =
    { $how ->
        [softly] Tócala una vez, flojo, y déjala sonar.
        [loudly] Tócala una vez, fuerte, y déjala sonar.
       *[medium] Tócala una vez, a media fuerza, y déjala sonar.
    }
# $interval (one of octave, third, fourth, fifth, sixth, tenth, seventeenth) - which two keys
recording-do-pair =
    { $interval ->
        [octave] Toca las dos a la vez, una octava, y mantenlas 2 segundos.
        [third] Toca las dos a la vez, una tercera mayor, y mantenlas 2 segundos.
        [fourth] Toca las dos a la vez, una cuarta, y mantenlas 2 segundos.
        [fifth] Toca las dos a la vez, una quinta, y mantenlas 2 segundos.
        [sixth] Toca las dos a la vez, una sexta mayor, y mantenlas 2 segundos.
        [tenth] Toca las dos a la vez, una décima mayor, y mantenlas 2 segundos.
       *[seventeenth] Toca las dos a la vez, una decimoséptima mayor, y mantenlas 2 segundos.
    }
recording-do-release = Tócala y mantén la tecla abajo hasta que se te diga que la sueltes.
recording-do-hold = Sigue manteniéndola.
recording-do-let-go = Suéltala ahora.
# $noise (one of talk, clap, knock, rustle) - what to do
recording-do-noise =
    { $noise ->
        [talk] Tócala y, en cuanto suene, habla con voz normal.
        [clap] Tócala y, en cuanto suene, da dos palmadas.
        [knock] Tócala y, en cuanto suene, golpea el mueble con los nudillos.
       *[rustle] Tócala y, en cuanto suene, arruga papel o agita unas llaves.
    }
# $noise (one of talk, clap, knock, rustle) - what to do
recording-do-noise-now =
    { $noise ->
        [talk] Ahora habla con voz normal mientras suena.
        [clap] Ahora da dos palmadas mientras suena.
        [knock] Ahora golpea el mueble con los nudillos mientras suena.
       *[rustle] Ahora arruga papel o agita unas llaves mientras suena.
    }
# $key (Key) - the key
recording-do-pin-ready = Pon la llave de afinar en una clavija de { $key } y pulsa Listo. Luego toca y gira como cuando afinas.
recording-do-pin = Toca y gira como siempre. Pulsa Hecho cuando esté afinada.
recording-listen = Pulsa Escuchar primero.

## How it went

recording-no-dampers = No se han oído los apagadores. Mantén la tecla hasta que se te diga que la sueltes.
recording-too-loud = Demasiado fuerte para el micrófono. Toca más flojo o aléjate.
recording-too-quiet = Demasiado flojo para medirlo. Toca más fuerte o acércate.
# $keys (List) - the key, or both
recording-not-clear = { $keys }: no se ha leído con claridad. Toca otra vez y deja sonar.
# $heard (Key) - the key it sounded like
# $keys (List) - the key asked for, or both
recording-other-key = Eso ha sonado como { $heard }. Toca { $keys }.
# $keys (List) - the key, or both
recording-got = Leído: { $keys }.
# $keys (List) - the key, or both
recording-got-unsure = Leído: { $keys }, marcado como no seguro.

## How far it is

recording-no-session = Aún no hay ninguna sesión
# $day (Day) - when it began
# $n (Count) - parts done
# $of (Count) - parts there are
recording-session = Sesión del { $day }, { $n } de { $of } partes hechas
recording-start = Al empezar una parte empieza una sesión. Cada parte se guarda sobre la marcha, así que puedes parar y volver.
# $count (Count) - how many
takes =
    { $count ->
        [one] { $count } toma
       *[other] { $count } tomas
    }
# $part (Words) - the name of the part
# $n (Count) - which of them
# $of (Count) - how many there are
# $seconds (Number) - 45
recording-left-seconds = { $part }, { $n } de { $of }, quedan unos { $seconds } s
# $part (Words) - the name of the part
# $n (Count) - which of them
# $of (Count) - how many there are
# $minutes (Number) - 4
recording-left-minutes = { $part }, { $n } de { $of }, quedan unos { $minutes } min
# $seconds (Number) - 12
recording-countdown = { $seconds } s
