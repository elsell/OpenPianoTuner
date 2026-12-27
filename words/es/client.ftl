### The Client screen: what a tuning did, for the piano's owner, and the check they can do themselves.

# $date (Date) - when
client-tuned = Afinado el { $date }
# $date (Date) - when
client-heard = Escuchado el { $date }
# $date (Date) - when
client-visit-check = { $date }, autorrevisión
# $date (Date) - when
client-visit-now = { $date }, esta visita
client-average = Distancia media a la curva
client-average-before = antes de afinar
# $cents (Number) - 8.4
client-average-was = antes { $cents }
# $cents (Number) - 1.5
client-within = teclas a menos de { $cents } cents
# $cents (Number) - 1.5
# $before (Count) - how many before the tuning
client-within-was = teclas a menos de { $cents } cents, antes { $before }
client-clean = teclas con el unísono limpio
# $before (Count) - how many before the tuning
client-clean-was = teclas con el unísono limpio, antes { $before }
client-stop = Parar
client-play-all = Oír todo
client-tap = Pulsa una tecla para oírla
# $key (Key) - the key heard
# $before (Number) - −8.4
# $after (Number) - +0.3
client-key-both = { $key }: { $before } antes, { $after } después
# $key (Key) - the key heard
# $before (Number) - −8.4
client-key-before = { $key }: { $before } antes
# $key (Key) - the key heard
# $after (Number) - +0.3
client-key-after = { $key }: { $after } después
# $key (Key) - the key tapped
client-key-none = { $key } no se grabó

## The self-check

self-check-title = Autorrevisión del piano
self-check-press = Toca esta tecla una vez con firmeza y déjala sonar.
self-check-skipped = Omitida. Toca esta tecla una vez con firmeza y déjala sonar.
self-check-all = Gracias, ya están todas las teclas.
# $heard (Key) - the key it sounded like
# $wanted (Key) - the key that is lit
self-check-other-key = Eso ha sonado como { $heard }. Toca la tecla iluminada, { $wanted }.
self-check-not-clear = No se ha oído con claridad. Toca la tecla iluminada una vez, con firmeza, y déjala sonar.
self-check-again = Se ha oído, pero no con suficiente claridad. Tócala otra vez y déjala sonar.
# $key (Key) - the key just read
self-check-got = { $key } leída. Ahora la siguiente tecla iluminada.
self-check-listen = Pulsa Escuchar y luego toca la tecla iluminada.
# $n (Count) - 3
# $of (Count) - 9
self-check-progress = Tecla { $n } de { $of }
# How to find the key that is asked for.
# $key (one of c1, c2, c3, a3, c4, a4, c5, c6, c7) - which
self-check-where =
    { $key ->
        [c1] El do que está tres octavas por debajo del do central
        [c2] El do que está dos octavas por debajo del do central
        [c3] El do que está por debajo del do central
        [a3] El la que está justo por debajo del do central
        [c4] El do central
        [a4] El la que está justo por encima del do central
        [c5] El do que está por encima del do central
        [c6] El do que está dos octavas por encima del do central
       *[c7] El do que está tres octavas por encima del do central
    }
# $near (Count) - keys in tune
# $of (Count) - keys checked
# $cents (Number) - 1.5
self-check-result =
    { $near ->
        [one] Gracias. { $near } de { $of } teclas está a menos de { $cents } cents.
       *[other] Gracias. { $near } de { $of } teclas están a menos de { $cents } cents.
    }
self-check-none-moved = Ninguna tecla se ha movido desde la última afinación.
# $keys (List) - A4, C5 and D5
self-check-moved = Se han movido desde la última afinación: { $keys }.
self-check-off = de su objetivo
# $cents (Number) - −2.1
self-check-off-moved = de su objetivo, { $cents } desde la última afinación
self-check-moved-badge = Movida
# A client's self-check came as a file and is kept now.
# $day (Day) - when the client made it
# $near (Count) - keys in tune
# $of (Count) - keys checked
# $cents (Number) - 1.5
self-check-opened =
    { $near ->
        [one] Autorrevisión de tu cliente del { $day }: { $near } de { $of } teclas está a menos de { $cents } cents.
       *[other] Autorrevisión de tu cliente del { $day }: { $near } de { $of } teclas están a menos de { $cents } cents.
    }
self-check-here-already = Esa autorrevisión ya está aquí.
self-check-no-file = Ese archivo no es una autorrevisión. Pide el que crea la app cuando se termina la última tecla.
