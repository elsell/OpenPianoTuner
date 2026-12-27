### Clients, their pianos, what was done at each visit, and who is due for a tuning.

## Times

# $date (Date) - the last tuning
tuned-on = Afinado el { $date }
never-tuned = Aún sin afinar
# $date (Date) - the last tuning
# $due (Date) - the next one
tuned-and-due = Afinado el { $date }. Le toca otra vez el { $due }.
# $date (Date) - the last tuning
# $due (Date) - when the next one was due
tuned-and-overdue = Afinado el { $date }. Le tocaba el { $due }.
# $date (Date) - the last tuning
tuned-no-next = Afinado el { $date }. Desactivaste los avisos de este piano.
# Nothing is known of an earlier tuning, but the person set the day of the next.
# $due (Date) - the next one
first-due = La próxima afinación es el { $due }.
# $n (Count) - 12
every-months =
    { $n ->
        [one] Cada mes
       *[other] Cada { $n } meses
    }
# $n (Count) - 12
every-usual =
    { $n ->
        [one] Lo habitual, cada mes
       *[other] Lo habitual, cada { $n } meses
    }
every-never = No avisarme
# $n (Count) - 12
months =
    { $n ->
        [one] { $n } mes
       *[other] { $n } meses
    }

## Clients

client-none = Sin cliente
# $pianos (Words) - 2 pianos
# $tuned (Words) - Tuned Dec 26, 2026
client-line = { $pianos }. { $tuned }.
# $piano (Text) - the name of their only piano
# $tuned (Words) - Tuned Dec 26, 2026
client-line-one = { $piano }. { $tuned }.
client-line-none = Aún sin pianos
client-due = Le toca
client-call = Llamar
client-text = Mensaje
client-email = Correo
client-map = Cómo llegar
client-form-new = Cliente nuevo
client-form-edit = Datos del cliente
# $client (Text) - whose piano it is
# $tuned (Words) - Tuned Dec 26, 2026
piano-line = { $client }. { $tuned }.
# The name of a piano and something about it.
# $piano (Text) - Hall upright
# $what (Words) - the start of the service notes, or when it was tuned
piano-and-more = { $piano }. { $what }
visit-tuned-badge = Afinado

## Visits

service-none = Aún no hay notas
# Buttons on a piano's page and on a visit's page. They open the tuning: a new one, the one under way, or what was tuned then.
tuning-start = Empezar a afinar
tuning-go-on = Seguir afinando
tuning-look = Ver esta afinación
# Two buttons on a piano's page, for a visit where nothing or something else is done: the one going on, or a new one.
visit-open = Esta visita
visit-start = Empezar una visita sin afinar
# $piano (Text) - Hall upright
# $client (Text) - Ruth Hale
piano-and-client = { $piano }, { $client }
# $keys (Words) - 88 keys
# $from (Time) - when the first key was struck
# $to (Time) - when the last one was
service-struck = De { $from } a { $to } tocaste { $keys }.
# $keys (Words) - 88 keys
# $from (Date) - the day the first key was struck
# $to (Date) - the day the last one was
service-struck-days = Del { $from } al { $to } tocaste { $keys }.
service-not-struck = No se tocó ninguna tecla en esta visita.

## Inspection

# The name of one part of a piano, or of all of it.
# $part (one of case, keys, action, hammers, dampers, strings, pins, bridges, soundboard, plate, pedals, legs, room, whole) - which
part-name =
    { $part ->
        [case] Mueble y acabado
        [keys] Teclas
        [action] Mecanismo
        [hammers] Martillos
        [dampers] Apagadores
        [strings] Cuerdas
        [pins] Clavijas
        [bridges] Puentes
        [soundboard] Tabla armónica
        [plate] Arpa de hierro
        [pedals] Pedales
        [legs] Patas y ruedas
        [room] Sala y humedad
       *[whole] El piano entero
    }
# The same on the picture of the piano, where there is little room: one short word if there is one.
# $part (one of case, keys, action, hammers, dampers, strings, pins, bridges, soundboard, plate, pedals, legs, room, whole) - which
part-short =
    { $part ->
        [case] Mueble
        [keys] Teclas
        [action] Mecanismo
        [hammers] Martillos
        [dampers] Apagadores
        [strings] Cuerdas
        [pins] Clavijas
        [bridges] Puentes
        [soundboard] Tabla
        [plate] Arpa
        [pedals] Pedales
        [legs] Patas
        [room] Sala
       *[whole] Piano
    }
# And with its photos.
# $part (Text) - Hammers
# $n (Count) - how many photos it has
part-name-photos = { $part } ({ $n })
# How a part was found.
# $how (one of fine, needs, done) - as the person said
part-how =
    { $how ->
        [fine] Bien
        [needs] Por arreglar
       *[done] Hecho
    }
# Nobody has said how the part is, and something speaks against it.
part-look = Revisar
# $date (Date) - the visit it was found at
part-last-needs = Por arreglar el { $date }.
# $date (Date) - the visit it was found at
# $note (Text) - Worn in the middle.
part-last-needs-note = Por arreglar el { $date }: { $note }
# $n (Count) - 2
photos =
    { $n ->
        [one] { $n } foto
       *[other] { $n } fotos
    }
photo-no-camera = OpenTuner no tiene permiso para usar la cámara. Puedes cambiarlo en los ajustes de tu dispositivo.
photo-unreadable = Ese archivo no se puede abrir aquí como foto. Uno guardado como JPEG o PNG funciona en todas partes.
inspection-none = Sin empezar
# $n (Count) - 2
inspection-needs =
    { $n ->
        [one] { $n } parte por arreglar
       *[other] { $n } partes por arreglar
    }
# $n (Count) - 4
inspection-open =
    { $n ->
        [one] Falta { $n } parte
       *[other] Faltan { $n } partes
    }
inspection-fine = Todo está en orden
inspection-all-fine = Todo está bien
inspection-rest-fine = El resto está bien
measured-pitch = Tono
# $cents (Number) - 8
# $way (one of level, flat, sharp) - where it lies
measured-pitch-is =
    { $way ->
        [flat] { $cents } cents por debajo antes de afinar
        [sharp] { $cents } cents por encima antes de afinar
       *[level] En su tono antes de afinar
    }
measured-in-tune = Afinado ahora
# $keys (Count) - 82
# $all (Count) - 88
# $cents (Number) - 1.5
measured-in-tune-are =
    { $keys ->
        [one] { $keys } de { $all } teclas está a menos de { $cents } cents
       *[other] { $keys } de { $all } teclas están a menos de { $cents } cents
    }
measured-unisons = Unísonos
measured-unisons-clean = No se oyen batidos
# $keys (List) - F2, B3 and C5
measured-unisons-beat = Baten en { $keys }
measured-held = Clavijas firmes
measured-held-all = Todas las teclas se quedaron donde las dejaste
# $cents (Number) - 3
# $keys (List) - F2, B3 and C5
measured-held-not = Se movieron más de { $cents } cents después de dejarlas: { $keys }
measured-slow = Llevaron tiempo
# $keys (List) - F2, B3 and C5
measured-slow-are = { $keys }

## Invoices and earnings

# An amount of money. A language can write the sign after the number, also for some currencies only.
# $sign (Text) - $
# $amount (Words) - 1,234.50
# $currency (one of USD, EUR, GBP, CAD, AUD, NZD, CHF, SEK, NOK, DKK, ISK, PLN, CZK, HUF, RON, JPY, KRW, CNY, TWD, HKD, SGD, INR, BRL, MXN, ZAR, ILS, TRY) - which, not needed in English
money =
    { $currency ->
        [EUR] { $amount } { $sign }
       *[USD] { $sign }{ $amount }
    }
# Less than nothing, like a discount.
# $money (Words) - $20.00
money-below = −{ $money }
invoice-tuning = Afinación de piano
# $number (Text) - 1001
invoice-number = Factura { $number }
invoice-not-sent = Sin enviar
# $date (Date) - the last day to pay
invoice-due = Vence el { $date }
# $date (Date) - the last day to pay
invoice-late = Venció el { $date }
# $money (Words) - what was paid so far
# $date (Date) - the last day to pay
invoice-part-paid = { $money } pagados. El resto vence el { $date }.
invoice-paid = Pagada
# $date (Date) - the day of the last payment
invoice-paid-on = Pagada el { $date }
invoice-line-empty = Algo sin nombre
invoice-add = Elegir algo
invoice-add-own = Otra cosa
# Something on the price list.
# $name (Text) - Piano tuning
# $money (Words) - $150.00
price-and-amount = { $name }, { $money }
pay-not-yet = Aún no
# How a client paid.
# $how (one of cash, check, card, transfer, other) - which way
paid-how =
    { $how ->
        [cash] Efectivo
        [check] Cheque
        [card] Tarjeta
        [transfer] Transferencia
       *[other] De otra forma
    }
terms-at-once = En el momento
# $n (Count) - 30
terms-days =
    { $n ->
        [one] { $n } día
       *[other] { $n } días
    }
# $year (Text) - 2026
earnings-year = { $year }
# $money (Words) - $914.00
earnings-of-which-tax = { $money } son impuestos
# $money (Words) - $162.00
earnings-owed = { $money } sin pagar

## On the invoice itself, a page for the client

invoice-word = Factura
invoice-fact-number = Número
invoice-fact-date = Fecha
invoice-fact-due = Vence el
invoice-to = Para
invoice-piano = Piano
# $serial (Text) - 1234567
invoice-serial = Número de serie { $serial }
invoice-what = Concepto
invoice-amount = Importe
invoice-before-tax = Antes de impuestos
# A tax the tuner gave no name.
# $rate (Words) - 8%
invoice-tax = Impuesto, { $rate }
invoice-total = Total
invoice-paid-so-far = Pagado
invoice-left = Por pagar
invoice-how-to-pay = Cómo pagar
invoice-note = Nota
# The name of the file.
# $number (Text) - 1001
# $client (Text) - Ruth Hale
invoice-file = Factura { $number } { $client }

## The table of payments, for a spreadsheet

csv-day = Fecha
csv-invoice = Factura
csv-client = Cliente
csv-how = Forma de pago
csv-amount = Importe
csv-tax = Impuesto incluido
csv-currency = Moneda
# The name of the file.
# $day (Text) - 2026-12-26
csv-file = Pagos hasta { $day }

## Due for a tuning

# $piano (Text) - Hall upright
# $date (Date) - the last tuning
due-line = { $piano }. Afinado el { $date }.
# $name (Text) - the client's name
# $date (Date) - the last tuning
due-letter = Hola, { $name }: su piano se afinó por última vez el { $date }, así que ya le toca otra vez. ¿Quiere que busquemos un día?
# $name (Text) - the client's name
due-letter-no-date = Hola, { $name }: a su piano ya le toca una afinación. ¿Quiere que busquemos un día?
# The title of a reminder on the phone. The clients stand under it.
due-reminder = Les toca afinación
# The first line of an email.
due-subject = A su piano le toca una afinación
due-send-text = Enviar como mensaje
due-send-email = Enviar por correo
# $due (Words) - Tuned Dec 1, 2025. Due since Dec 1, 2026.
# $asked (Date) - when the client was last written to
due-asked = { $due } Le escribiste el { $asked }.
due-asked-badge = Avisado
due-not-later = No
# $n (Count) - 1
due-in-months =
    { $n ->
        [one] En un mes
       *[other] En { $n } meses
    }

## Activity: what was done, newest first

activity-everything = Actividad
# $piano (Text) - Hall upright
did-tune = Afinaste { $piano }
# $piano (Text) - Hall upright
did-visit = Visitaste { $piano }
# $piano (Text) - Hall upright
did-self-check = Autorrevisión de { $piano }
# $client (Text) - Ruth Hale
did-client-added = Añadiste a { $client }
# $client (Text) - Ruth Hale
did-client-changed = Cambiaste los datos de { $client }
did-client-deleted = Eliminaste a un cliente
# $piano (Text) - Hall upright
did-piano-added = Añadiste { $piano }
# $piano (Text) - Hall upright
# $client (Text) - Ruth Hale
did-piano-filed = { $piano } es ahora de { $client }
# $piano (Text) - Hall upright
did-piano-changed = Cambiaste los datos de { $piano }
# $piano (Text) - Hall upright
did-note = Escribiste notas de servicio de { $piano }
# $client (Text) - Ruth Hale
did-call = Llamaste a { $client }
# $client (Text) - Ruth Hale
did-write = Escribiste a { $client }
# $client (Text) - Ruth Hale
did-remind = Avisaste a { $client } de una afinación
# $piano (Text) - Hall upright
did-put-off = Aplazaste el aviso de { $piano }
# $client (Text) - Ruth Hale
did-invoice = Enviaste una factura a { $client }
# $client (Text) - Ruth Hale
did-pay = Pago de { $client }
# $piano (Text) - Hall upright
did-inspect = Revisaste { $piano }
# $piano (Text) - Hall upright
did-photo = Hiciste fotos de { $piano }
# $client (Text) - Ruth Hale
did-share = Invitaste a { $client } a ver sus pianos
# $client (Text) - Ruth Hale
did-take-up = { $client } se ha conectado
# In place of a name that is gone.
someone-deleted = un cliente eliminado
