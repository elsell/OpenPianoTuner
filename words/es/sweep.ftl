### The Sweep screen: every key struck once, to learn the piano's own strings.

sweep-first = Toca cada tecla una vez desde { KEY("A0") } hacia arriba, con firmeza, y déjala sonar unos 2 segundos.
sweep-first-after = Toca otra vez cada tecla desde { KEY("A0") } hacia arriba, ahora que el piano está afinado.
# $key (Key) - where to go on
sweep-go-on = Sigue con { $key }.
sweep-pass-done = Esta pasada está completa.
# $key (Key) - the key to strike
sweep-strike = Toca { $key }.
# $key (Key) - the key left out
sweep-skipped = { $key } omitida.
# $key (Key) - the first of them
sweep-redo = Otra vez las teclas dudosas y las omitidas, desde { $key }.
# $said (Words) - a sentence about the key before
# $key (Key) - the key to strike
sweep-next = { $said } Ahora { $key }.
# $time (Words) - 4:10
# $keys (List) - 80 good, 5 weak and 3 skipped
sweep-done = Hecho en { $time }: { $keys }. Fija la curva y luego afina.
# $time (Words) - 4:10
# $keys (List) - 80 good, 5 weak and 3 skipped
sweep-done-after = Hecho en { $time }: { $keys }. La pantalla Cliente muestra qué ha cambiado.
# $count (Count) - keys read well
sweep-count-good =
    { $count ->
        [one] { $count } buena
       *[other] { $count } buenas
    }
# $count (Count) - keys whose strikes don't agree
sweep-count-weak =
    { $count ->
        [one] { $count } dudosa
       *[other] { $count } dudosas
    }
# $count (Count) - keys whose stiffness couldn't be measured
sweep-count-pitch-only = { $count } con solo el tono
# $count (Count) - keys left out
sweep-count-skipped =
    { $count ->
        [one] { $count } omitida
       *[other] { $count } omitidas
    }
# $key (Key) - the key asked for
sweep-no-strike = No se ha oído un golpe claro. Toca { $key }.
# $key (Key) - the key asked for
sweep-waiting-for = esperando { $key }
# $heard (Key) - the key it sounded like
# $wanted (Key) - the key asked for
sweep-other-key = Eso ha sonado como { $heard }, no como { $wanted }. Toca { $wanted }, o pulsa { $heard } en el teclado para ir a ella.
# $key (Key) - the key asked for
sweep-not-clear = No se ha oído con claridad. Toca { $key } otra vez.
# $key (Key) - the key asked for
sweep-not = No es { $key }
# $key (Key) - the key it sounded like
# $sure (Number) - 0.62
sweep-heard = se ha oído { $key }, certeza { $sure }
# $key (Key) - the key
# $count (Count) - strikes so far
sweep-weak =
    { $count ->
        [one] { $key } sigue sin ser precisa tras { $count } golpe, así que queda como dudosa.
       *[other] { $key } sigue sin ser precisa tras { $count } golpes, así que queda como dudosa.
    }
# $key (Key) - the key
sweep-pitch-only = { $key } leída, pero tiene muy pocos parciales para medir su rigidez.
# $key (Key) - the key
sweep-read = { $key } leída.
# $key (Key) - the key
sweep-again-partials = Toca { $key } otra vez: se han oído muy pocos parciales.
# $key (Key) - the key
sweep-again-loose = Toca { $key } otra vez: sus golpes aún no coinciden lo suficiente.
# $keys (Words) - 88 keys
sweep-locked = Curva fijada con { $keys }. Los objetivos de Afinar salen ahora de ella.
sweep-unlocked = Curva liberada. Los objetivos siguen los golpes que haya hasta ahora.

sweep-state-ring = Déjala sonar
sweep-state-again = Una vez más
sweep-state-all = Todas leídas
sweep-state-listen = Pulsa Escuchar y luego tócala
sweep-state-waiting = Esperando un golpe
# $cents (Number) - 0.31
# $give (Number) - 0.01
sweep-stiffness = { $cents } ± { $give } cents
# How well the last key was read.
# $key (Key) - the key
# $quality (one of good, weak, pitch-only, again) - how well
sweep-fit =
    { $quality ->
        [good] { $key }, buena
        [weak] { $key }, dudosa
        [pitch-only] { $key }, solo el tono
       *[again] { $key }, otra vez
    }
sweep-measured-none = Aún no hay nada medido
# $strings (Words) - 31 strings
sweep-measured = Medidas de { $strings }
# $date (Date) - when
sweep-curve-locked = Fijada el { $date }
sweep-curve-settled = Estable
# $cents (Number) - 0.4
sweep-curve-settling-by = Ajustándose, último cambio { $cents } cents
sweep-curve-settling = Ajustándose
sweep-curve-typical = La de un piano típico hasta que se lean teclas
# $keys (Words) - 88 keys
sweep-lock-state = Fijada con { $keys }
sweep-lock-state-none = Sin fijar
