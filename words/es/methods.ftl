### Tuning curves, temperaments, pitch raises and orders: their names, what they do, and the screens to pick them on.

## Tuning curves. `.about` says what it does, `.inside` is its name in the middle of a sentence.

curve-reblitz = Octavas de Reblitz
    .inside = Octavas de Reblitz
    .about = Sigue los consejos sobre octavas del libro de Arthur Reblitz sobre mantenimiento de pianos: octavas 4:2 sin batidos en el centro, un poco anchas a ambos lados y lo más puras posible desde { KEY("C7") } hacia arriba. El autor no ha participado.
curve-blend = Mezcla de octavas
    .inside = Mezcla de octavas
    .about = Avanza desde { KEY("A4") } por octavas: 6:3 y más anchas en los graves, 4:2 en el centro y hasta 2:1 en lo más agudo.
curve-interval-weighted = Muchos intervalos a la vez
    .inside = Muchos intervalos a la vez
    .about = Busca el mejor equilibrio entre octavas, duodécimas, dobles octavas, quintas y cuartas en todo el piano a la vez.
curve-pure-twelfths = Duodécimas puras
    .inside = Duodécimas puras
    .about = Deja sin batidos cada octava más quinta. Las octavas quedan un poco anchas y el piano suena abierto.
curve-register-mix = Una mezcla para cada registro
    .inside = Una mezcla para cada registro
    .about = Fija primero de { KEY("A3") } a { KEY("A4") } y luego cada tecla hacia fuera con dos o tres intervalos, con una mezcla distinta en graves, medios y agudos.
curve-six-as = Seis la
    .inside = Seis la
    .about = Construye la afinación solo con los la y rellena las teclas entre ellos. Se mide rápido, pero es tan buena como esas pocas lecturas.
curve-two-intervals = Dos intervalos
    .inside = Dos intervalos
    .about = La curva más suave que deja sin batidos las octavas 6:3 en lo más grave y las dobles octavas en lo más agudo.
curve-least-roughness = Mínima aspereza
    .inside = Mínima aspereza
    .about = Da a cada octava la anchura que suena más suave, según la fuerza de los parciales de este piano.
curve-lowest-entropy = Parciales más juntos
    .inside = Parciales más juntos
    .about = Mueve cada tecla en pasos pequeños hasta que los parciales de todo el piano coinciden lo mejor posible. Tarda un momento en calcularse.
curve-table-none = Temperamento igual, sin estiramiento
    .about = Cada tecla en su tono calculado. Lo mismo para todos los pianos, sean como sean sus cuerdas.
curve-table-light = Tabla de estiramiento ligero
    .about = En los extremos, los agudos 12 cents por encima y los graves 8 cents por debajo. Lo mismo para todos los pianos.
curve-table-medium = Tabla de estiramiento medio
    .about = El doble que la tabla ligera. Lo mismo para todos los pianos.

curves-typical = Este piano aún no tiene objetivos, así que estos son los de uno típico.
# $count (Count) - keys measured
curves-from =
    { $count ->
        [one] Con { $count } tecla medida; la línea gruesa es la que se usa.
       *[other] Con { $count } teclas medidas; la línea gruesa es la que se usa.
    }
# $asked (Words) - the name of the curve that was picked
# $used (Words) - the name of the one used in its place, for the middle of a sentence
curves-cannot = Con estas cuerdas no se puede calcular «{ $asked }», así que los objetivos salen de «{ $used }».
# $key (Key) - where they differ most
# $cents (Number) - 9
curves-differ = Donde más difieren los métodos es en { $key }: { $cents } cents.
# $title (Words) - the name of a curve
# $cents (Number) - 0.4
curves-nearest = Este barrido se parece más a «{ $title }», a { $cents } cents de media.
# $keys (Words) - 31 keys
curves-sweep-before = { $keys } de la pasada previa de esta visita
# $keys (Words) - 31 keys
curves-sweep-after = { $keys } de la pasada final de esta visita

## How the stiffness of all strings is worked out from the ones measured

keyboard-fit-lines = Dos líneas suaves
    .about = Traza una línea suave por las cuerdas entorchadas y otra por las lisas. Basta con pocas teclas, y una mala lectura no la desvía mucho.
keyboard-fit-readings = Seguir las lecturas
    .about = Parte de las dos líneas suaves y luego sigue lo que muestran las cuerdas de este piano a cada lado del cambio de entorchadas a lisas. Lo mejor tras un barrido completo.
keyboard-fit-own = Cada cuerda, la suya
    .about = Cada tecla que has tocado conserva su propia lectura y las demás se rellenan con sus vecinas. Una mala lectura se queda, así que toca con cuidado.
fit-locked = La curva está fijada, así que esto no mueve ningún objetivo hasta que la liberes.
# $keys (Series) - A0 to B2, D♯3
fit-worth-striking = Conviene tocar estas, porque sus vecinas no bastan para calcularlas: { $keys }.
# $keys (Series) - A0 to B2, D♯3
fit-safe-to-skip = Puedes omitir: { $keys }.

## How the stiffness of one string is worked out

string-fit-weighted = Línea ponderada
    .about = Usa todos los parciales que ha oído, se fía más de los claros y deja fuera los que no encajan con la cuerda.
string-fit-straightest = Línea más recta
    .about = Busca la cuerda en la que coincide la mayoría de los parciales, así que uno o dos falsos apenas importan.
string-fit-longer = Más escucha en los agudos
    .about = Como la línea ponderada, pero desde { KEY("C6") } hacia arriba escucha más tiempo cada sonido. Así, los golpes repetidos en las cuerdas más agudas coinciden mejor.
string-fit-pairs = La mitad de todos los pares
    .about = Calcula la rigidez con cada par de parciales y se queda con la respuesta del medio.

## Temperaments. `.music` is the period whose music it suits.

# Marks the choice that fits nearly everyone.
# $title (Words) - its name
recommended = { $title } (recomendado)
temperament-equal = Igual
    .music = cualquiera, y casi toda desde 1900
    .about = Todas las tonalidades suenan parecidas, como espera quien toca. Úsalo si nadie pide otro. Los expertos no coinciden en cuándo empezó en los pianos: desde alrededor de 1835 hasta después de 1900.
temperament-koval = Koval 1.3
    .about = Moderno, de Ron Koval. No se aparta más de { 1.3 } cents del igual, así que casi nadie notará que las tonalidades sencillas, como { KEY("C") } y { KEY("G") }, son un poco más tranquilas.
temperament-moore = Moore
    .music = de 1850 a 1900, más o menos
    .about = Cómo dejó un piano en 1885 un afinador de Moore and Moore, en Londres. Las tonalidades sencillas son un poco más cálidas y las lejanas tienen algo más de tensión.
temperament-ebvt = EBVT III
    .about = Moderno, de Bill Bremmer, al estilo victoriano. Las terceras son más tranquilas cerca de { KEY("C") } y más movidas cerca de { KEY("F♯") }. Para quien disfruta oyendo que las tonalidades son distintas.
temperament-coleman = Coleman 11
    .about = Moderno, de Jim Coleman, cercano a como afinaba Broadwood en 1885. Las tonalidades sencillas suenan más dulces y se puede tocar en todas. Se ha grabado con Grieg.
temperament-broadwood = Broadwood's Best
    .music = de 1850 a 1900, más o menos
    .about = Cómo dejó un piano en 1885 uno de los mejores afinadores de Broadwood, en Londres. Lo llamaban igual, pero las tonalidades sencillas quedaron más cálidas que las lejanas.
temperament-young-1 = Young n.º 1
    .music = de 1780 a 1830, más o menos
    .about = Las tonalidades sencillas son tranquilas y las que tienen muchos sostenidos o bemoles, brillantes. Lo propuso Thomas Young en 1799. Entonces no tuvo éxito, pero se ha grabado con Beethoven.
temperament-young-2 = Young n.º 2
    .music = de 1700 a 1830, más o menos
    .about = La versión más sencilla de Young, casi igual que Vallotti. El color cambia con claridad de una tonalidad a otra, y se puede tocar en todas.
temperament-vallotti = Vallotti
    .music = de 1700 a 1800, más o menos
    .about = Tranquilo cerca de { KEY("F") } y { KEY("C") }, brillante en las tonalidades lejanas, y se puede tocar en todas. Hoy es habitual en la música barroca, aunque parece que entonces lo usaron pocos.
temperament-kirnberger = Kirnberger III
    .music = de 1750 a 1800, más o menos
    .about = De { KEY("C") } a { KEY("E") } hay una tercera pura, y las tonalidades lejanas son intensas. Para música con pocos sostenidos o bemoles. Kirnberger estudió con Bach, lo que no demuestra que Bach lo usara.
temperament-werckmeister = Werckmeister III
    .music = de 1690 a 1750, más o menos
    .about = Las tonalidades sencillas son tranquilas y las lejanas, ásperas. Se publicó en 1691 para órganos, y hoy se usa para Bach y la generación anterior.
temperament-meantone = Mesotónico de cuarto de coma
    .music = de 1500 a 1700, más o menos
    .about = Ocho terceras puras, pero tonalidades como { KEY("F♯") } o { KEY("C♯") } mayor no se pueden usar. Para música del Renacimiento y del primer Barroco. Los órganos ingleses lo conservaron hasta el siglo XIX.
temperament-sixth-comma = Mesotónico de sexto de coma

# Under a temperament's name: two lines.
# $years (Words) - about 1700 to 1800
# $about (Words) - what it does
temperament-detail =
    Música: { $years }
    { $about }
temperament-any-music = cualquiera, sin una época propia
temperament-text-equal = Todas las tonalidades suenan parecidas. Es la opción habitual.
# $years (Words) - about 1700 to 1800
temperament-text = Va bien con música { $years }.
temperament-text-modern = Moderno, para música de cualquier época.
temperament-in-use-equal = En uso: Igual.
# $title (Words) - its name
# $notes (Series) - A 0.0, A♯ −1.2, and so on for all twelve
temperament-in-use = En uso: { $title }. Cents respecto al igual, sumados a la curva: { $notes }.
# $note (Note) - A♯, with no octave
# $cents (Number) - −1.2
temperament-note = { $note } { $cents }
temperament-graph-equal = La gráfica es la curva de afinación de este piano. Elige otro temperamento para ver qué notas mueve.
# $title (Words) - its name
temperament-graph = La línea gruesa es la curva de afinación de este piano en { $title }, y la fina es la misma curva en Igual.

## Pitch raises. `.about` says what it does.

raise-off = Sin subida
    .about = Afina directamente al objetivo. Va bien si el piano está a unos 10 cents o menos de su tono.
raise-six-below = Seis teclas por debajo
    .about = Calcula cuánto estaban por debajo, de media, las seis teclas anteriores y apunta por encima una parte de eso: alrededor del 12 % en los graves y hasta el 38 % en los agudos.
raise-last-seven = Últimas siete teclas
    .about = La misma idea, pero esta tecla también cuenta y las más cercanas pesan más. Reacciona antes si el piano está bajo solo por zonas.
raise-own = Su propio desvío
    .about = Se guía solo por esta tecla: el 10 % de lo que estaba por debajo en las cuerdas entorchadas, el 30 % en las lisas y el 36 % desde { KEY("F5") } hacia arriba. Una mala lectura pasa directamente al objetivo.
raise-every-eighth = Cada ocho teclas
    .about = Lo que está por debajo una tecla sirve para ella y las siete siguientes: una cuarta parte de eso, o un tercio justo por encima del cambio a cuerdas lisas. Es poco fino, porque no ve cómo difieren esas teclas.
raise-bridge = Modelo del puente
    .about = Calcula cuánto hundirán el puente las cuerdas que faltan, y así apunta menos por encima. Está calculado con pianos típicos, no medido en el tuyo.

# Marks the pitch raise to start with.
# $title (Words) - its name
raise-good-default = { $title } (buena opción para empezar)
# The line before the others under that one's name.
# $detail (Words) - those lines
raise-start-here =
    ¿No sabes cuál? Empieza por esta: viene de una patente de CyberTuner de 1998.
    { $detail }

# Under a pitch raise's name: three lines.
# $order (one of up, tenor, any) - the order to tune in with it
# $about (Words) - what it does
# $low (Number) - cents past the target at A1
# $middle (Number) - at A4
# $high (Number) - at A6
raise-detail =
    { $order ->
        [up] Afina: de { KEY("A0") } hacia arriba hasta { KEY("C8") }, con los unísonos sobre la marcha
        [tenor] Afina: del tenor hacia arriba hasta { KEY("C8") } y luego los graves hacia abajo
       *[any] Afina: en cualquier orden
    }
    { $about }
    Si todo está 40 cents por debajo: { $low } cents por encima en { KEY("A1") }, { $middle } en { KEY("A4") } y { $high } en { KEY("A6") }.
# $middle (Words) - 12.0 cents flat
# $advice (Words) - a sentence: how to go about it
raise-before = En la pasada previa, el centro del piano está { $middle }. { $advice }
raise-advice-close = Está cerca de su tono. Afina directamente al objetivo.
raise-advice-one = Una pasada, directa al objetivo o con una pequeña subida de tono.
raise-advice-fine = Una pasada con la subida de tono activada y luego una pasada fina.
raise-advice-sweep = Una pasada con la subida de tono activada; luego otro barrido y afinación fina.
raise-advice-rough = Está a más de 50 cents. Haz primero una pasada rápida, luego otro barrido y afina. Las cuerdas viejas u oxidadas pueden romperse.
raise-needs-sweep = Necesita una pasada previa de esta visita para calcular.
raise-not-on = Afinas directamente al objetivo. Actívala si el piano está a más de unos 10 cents de su tono.
raise-graph = La línea fina es el objetivo y la gruesa, adónde apuntar. Las tenues son las otras formas de estimarlo.
raise-graph-example = La línea fina es el objetivo y la gruesa, adónde apuntar, en un piano 40 cents por debajo mientras esta visita no tenga una pasada previa.
raise-graph-off = La línea gruesa es el objetivo. Las tenues son adónde apuntaría cada forma de estimarlo.
raise-graph-off-example = La línea gruesa es el objetivo. Las tenues son adónde apuntaría cada forma de estimarlo en un piano 40 cents por debajo, mientras esta visita no tenga una pasada previa.
# $order (Words) - the name of an order
raise-other-order = Esta subida de tono está pensada para el orden «{ $order }». En otro orden, sus cantidades no son correctas.

## Tuning orders

order-free = Mi propio orden
    .about = Sin guía. Toca cualquier tecla.
order-up = De { KEY("A0") } a { KEY("C8") }
    .about = Todas las teclas seguidas, con sus unísonos. La mayoría de los métodos de subida de tono esperan este orden.
order-tenor = Tenor hacia arriba, luego graves hacia abajo
    .about = Desde la cuerda lisa más grave hasta { KEY("C8") }, y luego desde la entorchada más aguda hasta { KEY("A0") }.
order-thirds = Partición por terceras
    .about = Divide en terceras las octavas entre { KEY("A2") } y { KEY("A4") } y completa con cuartas. Cualquier error aparece en el último paso, donde lo repartes.
order-windows = Márgenes de batidos
    .about = Cada tecla nueva debe batir más rápido que un intervalo y más lento que otro, así que cada paso es un sí o un no.
order-circle = Cuartas y quintas
    .about = Da la vuelta por cuartas y quintas desde { KEY("A3") } y termina donde empezó.

## The steps of an order

# $n (Count) - 4
# $of (Count) - 88
# $key (Key) - the key to tune
step-now = Paso { $n } de { $of }, { $key }
# $n (Count) - 4
# $of (Count) - 88
# $key (Key) - the key to tune
# $what (Words) - what to do and hear, for the middle of a sentence
step-now-do = Paso { $n } de { $of }, { $key }: { $what }
# $n (Count) - 4
# $key (Key) - the key to tune
step-title = { $n }. { $key }
# Two things to do or hear at one step.
# $a (Words) - the first
# $b (Words) - the second
step-both = { $a }; { $b }
# $at (one of start, middle) - whether it starts a sentence or stands inside one
step-fork =
    { $at ->
        [start] Ajústala a tu diapasón o a su objetivo
       *[middle] ajústala a tu diapasón o a su objetivo
    }
# How to tune a key from one that is done.
# $interval (one of minor-third, third, fourth, fifth, sixth, octave) - which
# $way (one of up, down) - from the other key to this one
# $from (Key) - the other key
# $at (one of start, middle) - whether it starts a sentence or stands inside one
step-from =
    { $at ->
        [start]
            { $interval ->
                [minor-third] Tercera menor
                [third] Tercera
                [fourth] Cuarta
                [fifth] Quinta
                [sixth] Sexta
               *[octave] Octava
            }
       *[middle]
            { $interval ->
                [minor-third] tercera menor
                [third] tercera
                [fourth] cuarta
                [fifth] quinta
                [sixth] sexta
               *[octave] octava
            }
    } hacia { $way ->
        [up] arriba
       *[down] abajo
    } desde { $from }
# $step (Words) - step-from
step-wide-4-2 = { $step }, un cent ancha como octava 4:2
# $step (Words) - step-from
step-wide-6-3 = { $step }, un cent ancha como octava 6:3
# $step (Words) - step-from
# $low (Key) - G3
# $high (Key) - B3
step-share-out = { $step }. Luego comprueba { $low }–{ $high }: una cuarta parte de su error corresponde a cada una de las cuatro últimas cuartas
# $step (Words) - step-from
step-no-beat = { $step }, sin batidos
# $step (Words) - step-from
step-even = { $step }. Desde aquí las terceras se aceleran por igual
# $step (Words) - step-from
# $low (Key) - D4
# $high (Key) - G4
step-circle = { $step }. Luego comprueba { $low }–{ $high }, donde se cierra el círculo
# An interval to listen to.
# $lower (Key) - the lower key
# $upper (Key) - the upper key
# $beats (Words) - 2.3 a second
step-check = { $lower } con { $upper } { $beats }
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
step-check-between = { $lower } con { $upper } { $beats }, más rápido que { $slow-lower } con { $slow-upper } a { $slow-beats } y más lento que { $fast-lower } con { $fast-upper } a { $fast-beats }

## The last tuning, read from the sweep

# The temperament that was set, as the start of a report.
# $family (one of equal, mild, strong, meantone) - which kind
last-is =
    { $family ->
        [equal] Temperamento igual, o muy cercano
        [mild] Un temperamento ligeramente desigual
        [strong] Un temperamento muy desigual
       *[meantone] Un temperamento mesotónico
    }
# $family (one of equal, mild, strong, meantone) - which kind
last-is-probably =
    { $family ->
        [equal] Probablemente temperamento igual, o muy cercano
        [mild] Probablemente un temperamento ligeramente desigual
        [strong] Probablemente un temperamento muy desigual
       *[meantone] Probablemente un temperamento mesotónico
    }
last-unknown = No se puede saber qué temperamento es
# $keys (Words) - 88 keys
# $date (Date) - when
last-from = Con { $keys } de la pasada previa del { $date }.
# $cents (Number) - 6
last-uneven = Las teclas se han movido de forma demasiado irregular, unos { $cents } cents cada una, para fiarse de ningún patrón.
# $cents (Number) - 6
last-drifted = Las teclas se han movido unos { $cents } cents cada una por su cuenta, tanto como difieren los temperamentos entre sí.
last-stretched = Las octavas se estiraron, como hace un afinador o una app de afinación.
last-not-stretched = Las octavas no se estiraron, como con un afinador cromático sencillo.
# $cents (Number) - 12
# $way (one of level, flat, sharp) - against A440
# $low (Number) - 436
# $high (Number) - 441
last-pitch =
    { $way ->
        [flat] El centro está ahora { $cents } cents por debajo de 440 Hz, así que el último { KEY("A4") } estaba entre { $low } y { $high } Hz.
        [sharp] El centro está ahora { $cents } cents por encima de 440 Hz, así que el último { KEY("A4") } estaba entre { $low } y { $high } Hz.
       *[level] El centro está ahora en 440 Hz, así que el último { KEY("A4") } estaba entre { $low } y { $high } Hz.
    }
last-wetter = Es probable que la sala esté más húmeda que entonces: las notas justo por encima de los bordones han subido más que el resto.
last-drier = Es probable que la sala esté más seca que entonces: las notas justo por encima de los bordones han bajado más que el resto.
# $keys (List) - C5 −6.8, D5 +4.1 and 3 more
last-out-of-line = No van con sus vecinas: { $keys }.
# $count (Count) - keys not named
last-more = { $count } más
# $family (one of equal, mild, strong, meantone) - which kind
last-family =
    { $family ->
        [equal] Igual, o casi
        [mild] Ligeramente desigual
        [strong] Muy desigual
       *[meantone] Mesotónico
    }
# $first (Words) - the name of the nearest temperament
# $second (Words) - the name of the next
last-nearest = El más cercano: { $first }, y después { $second }
last-other = Ninguno de estos
