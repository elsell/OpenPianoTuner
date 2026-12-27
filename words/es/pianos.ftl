### Pianos and their visits, moving strikes to another piano, and Settings.

# The name of the first piano, until the person gives it another. It is saved as it is here.
piano-practice = Piano de práctica
# The name of a piano made for strikes that were moved. It is saved as it is here.
# $n (Count) - 2
piano-numbered = Piano { $n }
# $n (Count) - which visit
# $day (Day) - when it began
piano-visit = Visita { $n }, { $day }
# $visits (Words) - 2 visits
# $strikes (Words) - 176 strikes
piano-summary = { $visits }, { $strikes }
# $visits (Words) - 2 visits
# $strikes (Words) - 176 strikes
piano-summary-locked = { $visits }, { $strikes }, curva fijada
# $count (Count) - how many
visits =
    { $count ->
        [one] { $count } visita
       *[other] { $count } visitas
    }
# A client's piano that has no name of its own. It is saved as it is here.
# $client (Text) - the client's name
piano-of-client = Piano de { $client }
piano-plain-low-auto = Buscarla
# For a new piano: the person doesn't know its lowest plain string.
piano-plain-low-unknown = No lo sé
# $n (Count) - which visit
# $day (Day) - when it began
# $strikes (Words) - 88 strikes
piano-visit-info = La visita { $n } empezó el { $day } y tiene { $strikes }.
# $day (Day) - when
# $keys (Words) - 88 keys
piano-locked = Curva fijada el { $day } con { $keys }.
piano-not-measured = Aún no hay teclas medidas, así que los objetivos son los de un piano típico.
# $keys (Words) - 31 keys
piano-measured-unlocked = Ya hay medidas de { $keys }. Fija la curva en Barrido para afinar con ella.
# $keys (Words) - 31 keys
piano-measured = Hay medidas de { $keys }.
# $key (Key) - the key
piano-lowest-plain = La cuerda lisa más grave es { $key }.

## When strikes look like another piano's

# $piano (Text) - the open piano's name
wrong-piano = Puede que este piano no sea { $piano }. Sus cuerdas guardadas no coinciden con estas.
# $piano (Text) - the open piano's name
# $other (Text) - another piano's name
wrong-piano-fits = Puede que este piano no sea { $piano }. Sus cuerdas guardadas no coinciden con estas, pero las de { $other } sí.
# $piano (Text) - the open piano's name
# $days (List) - Dec 18 and Dec 20
wrong-piano-mixed = Algunos golpes guardados en { $piano }, de { $days }, pueden ser de otro piano.
# $piano (Text) - the open piano's name
move-why-other = Demasiadas de estas cuerdas son distintas de las guardadas para { $piano }. El tono no cuenta, así que esto no se debe a que el piano se haya desafinado ni a una subida de tono. Unas cuerdas nuevas sí pueden causarlo.
# $piano (Text) - the open piano's name
move-why-mixed = Los golpes de ahora coinciden con algunos de los guardados para { $piano }, pero no con los marcados aquí.
move-why = Las lecturas y el sonido se mueven juntos y no se pierde nada: se pueden devolver de la misma manera.
# $strikes (Words) - 14 strikes
# $piano (Text) - the piano they went to
moved = Movido a { $piano }: { $strikes }.
moved-open = Ese piano está abierto ahora.
# $piano (Text) - the piano they came from
moved-locked = La curva de { $piano } se fijó con ellos dentro: libérala en Barrido y fíjala otra vez.
# $days (Words) - Dec 18
# $strikes (Words) - 14 strikes
move-group = { $days }, { $strikes }
move-latest = Lo último
move-new = Un piano nuevo

## Settings

# $pianos (Words) - 3 pianos
# $strikes (Words) - 1,204 strikes
# $size (Words) - 3.4 MB
settings-storage = { $pianos } y { $strikes }, { $size }
# What a new piano starts with.
# $pitch (Number) - 440
# $curve (Words) - Octave blend
settings-new-pianos-now = { $pitch } Hz, { $curve }
# $count (Count) - how many
pianos =
    { $count ->
        [one] { $count } piano
       *[other] { $count } pianos
    }
# Under About in Settings. A screen's layout and words can be renewed without a new version of the app
settings-screens-own = Las pantallas que venían con esta versión.
# $day (Date) - the day they were made, Dec 28, 2026
settings-screens-newer = Pantallas más nuevas, del { $day }.
news-new = Nuevo
# A heading in What's new.
# $version (Text) - 0.12.0
news-version = Versión { $version }
# Under that heading.
# $day (Day) - when that version came out
# $n (Count) - how many changes it brought
news-about = { $n ->
    [one] { $day }, { $n } cambio
   *[other] { $day }, { $n } cambios
}
# Small headings within a version, over what was mended, what became quicker, and what was undone again.
news-fixed = Arreglado
news-faster = Más rápido
news-taken-back = Retirado

## The app

app-stop = Parar
app-listen = Escuchar
app-no-mic = El micrófono está desactivado para esta app. Actívalo en los ajustes del dispositivo.
