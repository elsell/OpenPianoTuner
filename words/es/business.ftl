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
photo-no-camera = Open Piano Tuner no tiene permiso para usar la cámara. Puedes cambiarlo en los ajustes de tu dispositivo.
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
invoice-open = Sin pagar todavía
# $date (Date) - the last day to pay
invoice-due = Vence el { $date }
# $date (Date) - the last day to pay
invoice-late = Venció el { $date }
# $money (Words) - what was paid so far
# $date (Date) - the last day to pay
invoice-part-paid = { $money } pagados. El resto vence el { $date }.
# $money (Words) - what was paid so far
invoice-part-paid-no-date = { $money } pagados
# $money (Words) - what was paid so far
# $date (Date) - the last day to pay
invoice-part-paid-late = { $money } pagados. El resto venció el { $date }.
invoice-paid = Pagada
# $date (Date) - the day of the last payment
invoice-paid-on = Pagada el { $date }
# $money (Words) - $20.00
invoice-some-back = Pagada, con { $money } devueltos
invoice-all-back = Pagada y devuelta por completo
# $date (Date) - when it was cancelled
invoice-cancelled = Anulada el { $date }
invoice-line-empty = Algo sin nombre
invoice-line = En la factura
estimate-line = En el presupuesto
invoice-add-own = Otra cosa
invoice-discount = Descuento
# So many of one thing at a price each.
# $n (Number) - 1.5
# $money (Words) - $85.00
line-times = { $n } × { $money }
# What the button says that hands an invoice over.
invoice-send = Enviar
invoice-send-again = Enviar de nuevo
invoice-send-receipt = Enviar recibo
# Under the picture of a printed invoice that has several pages.
# $n (Count) - 1
# $all (Count) - 2
invoice-page = Página { $n } de { $all }. Púlsala para pasar.
# How a client paid.
# $how (one of cash, venmo, check, card, transfer, other, none) - which way, or none when nobody wrote it down
paid-how =
    { $how ->
        [cash] Efectivo
        [venmo] Venmo
        [check] Cheque
        [card] Tarjeta
        [transfer] Transferencia
        [none] Sin anotar
   *[other] De otra forma
    }
# $n (Count) - 3
payments =
    { $n ->
        [one] { $n } pago
       *[other] { $n } pagos
    }

## Taking a payment

# For work that isn't on the price list and has no name yet.
pay-work = Trabajo de piano
# $money (Words) - $162.00
# $tip (Words) - $30.00
pay-with-tip = { $money } y { $tip } de propina
# $money (Words) - $3.55
pay-with-tax = { $money } son impuestos
# $money (Words) - $62.00
pay-rest = Quedan { $money } por pagar después de esto.
# $money (Words) - $20.00
pay-too-much = Son { $money } más de lo que queda.
tip-none = Sin propina
# A choice that leads to a field for an amount.
tip-own = Otra
tips-off = No preguntar
tips-on = Propinas
# Just as much cash as there is to pay.
cash-exact = Justo
# Change from cash.
# $money (Words) - $8.00
cash-change = Devuelve { $money }
# $name (Text) - your-piano-service
# $money (Words) - $192.00
venmo-to = Venmo @{ $name }, { $money }
venmo-scan = Apunte aquí con la cámara del teléfono, o pulse. Venmo se abre con el importe puesto.
# What someone has to do who pays a personal profile for work. It is a switch in Venmo.
venmo-mark = Por favor, márquelo como compra en Venmo.
# Stands over a link in a message.
venmo-pay = Pagar con Venmo:
venmo-pay-marked = Pagar con Venmo, y por favor márquelo allí como compra:
# $money (Words) - $192.00
pay-mark = Marcar { $money } como pagado
# $money (Words) - $192.00
# $how (Words) - Cash
pay-marked = { $how }, { $money }
pay-all-paid = Esta factura está pagada por completo.
# A line in the list of payments.
# $how (Words) - Cash
given-back = Devolución, { $how }
# $money (Words) - $30.00
with-tip = propina de { $money }
payment-in = Pago
payment-back = Dinero devuelto
# $money (Words) - $162.00
refund-most = Como mucho { $money }.
# $money (Words) - $20.00
refund-mark = Marcar { $money } como devuelto

## Messages to a client. They go out in the tuner's name, and can be changed before.

letter-hello = Hola
# $name (Text) - Ruth Hale
letter-hello-name = Hola, { $name }
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $162.00
# $date (Date) - the last day to pay
invoice-letter = { $hello }: aquí tiene la factura { $number } de { $money }, que vence el { $date }. ¡Gracias!
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $162.00
invoice-letter-no-date = { $hello }: aquí tiene la factura { $number } de { $money }. ¡Gracias!
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $162.00
receipt-letter = { $hello }: aquí tiene el recibo de la factura { $number }, { $money } pagados. ¡Gracias!
# The first line of an email.
# $number (Text) - 1001
# $shop (Text) - Anna Berg Piano Service
invoice-subject = Factura { $number } de { $shop }
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $162.00
# $date (Date) - the last day to pay
nudge-letter = { $hello }: le recuerdo que la factura { $number } de { $money } vence el { $date }.
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $162.00
# $date (Date) - the last day to pay
nudge-letter-late = { $hello }: le recuerdo que la factura { $number } de { $money } venció el { $date }.
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $162.00
nudge-letter-no-date = { $hello }: le recuerdo que la factura { $number } de { $money } sigue pendiente.
# $standing (Words) - Late since Jan 25, 2027
# $asked (Date) - when the client was last written to
nudge-asked = { $standing }. Le escribiste el { $asked }.

## Earnings and reports

terms-at-once = En el momento
# $n (Count) - 30
terms-days =
    { $n ->
        [one] { $n } día
       *[other] { $n } días
    }
# $year (Text) - 2026
earnings-year = { $year }
# $money (Words) - $62.00
earnings-of-which-late = { $money } con retraso
earnings-none-open = Todo está pagado
earnings-none-here = Ninguna
earnings-none-found = No se encontró nada
# The title of a reminder on the phone. The clients stand under it.
money-reminder = Sin pagar todavía
price-usual-badge = Afinación
# $period (one of month, lastMonth, quarter, year, lastYear, all) - the time a report is about
report-period =
    { $period ->
        [month] Este mes
        [lastMonth] El mes pasado
        [quarter] Este trimestre
        [year] Este año
        [lastYear] El año pasado
       *[all] Todo
    }
# $month (Words) - Oct
# $year (Text) - 2026
report-month = { $month } { $year }
# What came in before, to compare.
# $money (Words) - $360.00
# $period (one of month, quarter, year) - what is compared
report-before =
    { $period ->
        [month] { $money } el mes anterior
        [quarter] { $money } el trimestre anterior
       *[year] { $money } el año anterior
    }
# The same, while the time isn't over.
# $money (Words) - $360.00
# $period (one of month, quarter, year) - what is compared
report-before-so-far =
    { $period ->
        [month] { $money } a estas alturas del mes anterior
        [quarter] { $money } a estas alturas del trimestre anterior
       *[year] { $money } a estas alturas del año anterior
    }
report-work = Trabajo
report-tips = Propinas
report-fees = Comisiones
report-kept = Queda después de comisiones
report-tax = Impuestos incluidos
# $n (Number) - 12
report-count = { $n } ×
# $money (Words) - $450.00
report-invoiced = { $money } antes de impuestos, pagados o no.
# $money (Words) - $162.00
earnings-owed = { $money } sin pagar

## On the invoice itself, a page for the client

invoice-word = Factura
receipt-word = Recibo
invoice-word-cancelled = Anulada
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
invoice-too-much = Pagado de más
invoice-given-back = Devuelto
tip-received = Propina, gracias
invoice-how-to-pay = Cómo pagar
invoice-note = Nota
# The name of the file.
# $number (Text) - 1001
# $client (Text) - Ruth Hale
invoice-file = Factura { $number } { $client }

## Estimates: what some work would cost

# $number (Text) - 12
estimate-number = Presupuesto { $number }
estimate-add = Añadir al presupuesto
# $date (Date) - the last day it holds
estimate-until = Válido hasta el { $date }
estimate-waiting = Esperando respuesta
# $date (Date) - the last day it held
estimate-over = Sin respuesta al { $date }
# $date (Date) - when the client said yes
estimate-accepted = Aceptado el { $date }
# $date (Date) - when the client said no
estimate-declined = Rechazado el { $date }
# $n (Count) - 2
estimates-open = { $n ->
    [one] { $n } abierto
   *[other] { $n } abiertos
}
# The title of the page that the client gets.
estimate-word = Presupuesto
estimate-fact-until = Válido hasta
# The name of the file.
# $number (Text) - 12
# $client (Text) - Ruth Hale
estimate-file = Presupuesto { $number } { $client }
# The first line of an email.
# $number (Text) - 12
# $shop (Text) - Anna Berg Piano Service
estimate-subject = Presupuesto { $number } de { $shop }
# A message to the client.
# $hello (Words) - Hello Ruth Hale
# $money (Words) - $420.00
# $date (Date) - the last day it holds
estimate-letter = { $hello }: aquí tiene el presupuesto de { $money }, válido hasta el { $date }. Escríbame si quiere que siga adelante.
# A message to the client.
# $hello (Words) - Hello Ruth Hale
# $money (Words) - $420.00
estimate-letter-no-date = { $hello }: aquí tiene el presupuesto de { $money }. Escríbame si quiere que siga adelante.
# $client (Text) - Ruth Hale
did-estimate = Enviaste un presupuesto a { $client }
# $client (Text) - Ruth Hale
did-estimate-accepted = { $client } aceptó un presupuesto
# $client (Text) - Ruth Hale
did-estimate-declined = { $client } rechazó un presupuesto

## Repeating invoices

repeat-name = Factura periódica
repeat-this = Repetir esta factura
repeat-open = Abrir la factura periódica
# How often an invoice is made: after so many weeks or months.
# $every (one of w1, w2, m1, m2, m3, m6, m12) - how often
repeat-every = { $every ->
    [w1] Cada semana
    [w2] Cada 2 semanas
    [m1] Cada mes
    [m2] Cada 2 meses
    [m3] Cada 3 meses
    [m6] Cada 6 meses
   *[m12] Cada año
}
# How often, and when the next one is.
# $every (Words) - Every month
# $standing (Words) - Next on Jan 15, 2027
repeat-line = { $every }. { $standing }
# $date (Date) - the day of the next invoice
repeat-next = La próxima, el { $date }
# $date (Date) - the day it was to be made
repeat-ready = Lista desde el { $date }
# $date (Date) - when the tuner stopped it
repeat-stopped = Detenida el { $date }
# $date (Date) - the last day
repeat-over = Terminó el { $date }
# The title of a reminder on the phone. The clients stand under it.
repeat-reminder = Facturas listas para enviar

## Payment plans: an invoice that is paid in parts

payplan-title = Plan de pagos
payplan-whole = Todo de una vez
payplan-deposit = Anticipo y resto
# $n (Count) - 3
payplan-in-parts = { $n ->
    [one] { $n } pago
   *[other] { $n } pagos
}
payplan-deposit-name = Anticipo
payplan-rest = El resto
# On an estimate, in place of a day.
payplan-accepted = Al aceptar
# On an estimate, in place of a day.
# $n (Count) - 30
payplan-after = { $n ->
    [one] { $n } día después de aceptar
   *[other] { $n } días después de aceptar
}
# $n (Count) - 1
# $all (Count) - 3
payplan-part = Pago { $n } de { $all }
invoice-add = Añadir a la factura
# What is to be paid next of an invoice that is paid in parts.
# $money (Words) - $81.00
# $date (Date) - the last day to pay it
invoice-next-part = Próximo pago de { $money }, el { $date }
# $money (Words) - $81.00
# $date (Date) - the last day to pay it
invoice-next-part-late = { $money } vencidos desde el { $date }
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $162.00
# $part (Words) - $81.00
# $date (Date) - the last day to pay that part
invoice-letter-parts = { $hello }: aquí tiene la factura { $number } de { $money }. El próximo pago es de { $part } y vence el { $date }. ¡Gracias!
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $162.00
# $part (Words) - $81.00
invoice-letter-parts-now = { $hello }: aquí tiene la factura { $number } de { $money }. El primer pago, de { $part }, vence ya. ¡Gracias!
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $81.00
# $date (Date) - the last day to pay that part
nudge-letter-part = { $hello }: le recuerdo que el próximo pago de la factura { $number }, de { $money }, vence el { $date }.
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $81.00
# $date (Date) - the last day to pay that part
nudge-letter-part-late = { $hello }: le recuerdo que { $money } de la factura { $number } vencieron el { $date }.

## The table of payments, for a spreadsheet

csv-day = Fecha
csv-invoice = Factura
csv-client = Cliente
csv-how = Forma de pago
csv-amount = Importe
csv-tax = Impuesto incluido
csv-currency = Moneda
csv-tip = Propina
csv-fee = Comisión
csv-what = Concepto
csv-note = Nota
# The name of the file.
# $day (Text) - 2026-12-26
csv-file = Pagos hasta { $day }
# The name of the file.
# $first (Text) - 2026-12-01
# $last (Text) - 2026-12-26
csv-file-span = Pagos del { $first } al { $last }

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
# $client (Text) - Ruth Hale
did-cancel = Anulaste una factura de { $client }
# $client (Text) - Ruth Hale
did-ask-to-pay = Le recordaste un pago a { $client }
# $client (Text) - Ruth Hale
did-give-back = Devolviste dinero a { $client }
# $piano (Text) - Hall upright
did-inspect = Revisaste { $piano }
# $piano (Text) - Hall upright
did-photo = Hiciste fotos de { $piano }
# In place of a name that is gone.
someone-deleted = un cliente eliminado

## A list of earlier work that the person pastes or opens

# $n (Count) - 9
clients-count = { $n ->
    [one] { $n } cliente
   *[other] { $n } clientes
}
# What a list comes to.
# $visits (Words) - 12 visits
# $clients (Words) - 9 clients
# $money (Words) - $1,510.00
past-summary = { $visits } a { $clients }, { $money } en total
# The same for a list without money.
# $visits (Words) - 12 visits
# $clients (Words) - 9 clients
past-summary-free = { $visits } a { $clients }
# $n (Count) - how many of the clients
past-known = { $n ->
    [one] { $n } de estos clientes ya está en la aplicación, y sus visitas se añaden ahí.
   *[other] { $n } de estos clientes ya están en la aplicación, y sus visitas se añaden ahí.
}
# $n (Count) - how many visits
past-here = { $n ->
    [one] { $n } visita ya está en la aplicación y no se añade otra vez.
   *[other] { $n } visitas ya están en la aplicación y no se añaden otra vez.
}
past-all-here = Todas estas visitas ya están en la aplicación.
# Columns of the list that the app has no place for.
# $columns (Words) - Phone, Piano
past-left-out = Se queda fuera: { $columns }.
past-here-badge = Ya está
# A visit in the list, before it is added.
# $date (Words) - Feb 23, 2025
# $what (Words) - the start of the notes, or the piano
past-line = { $date }. { $what }
# A line of the list, when it says no client.
# $n (Count) - 14
past-line-number = Línea { $n }
past-no-day = Sin fecha
# $text (Text) - what stands in place of a date
past-bad-day = «{ $text }» no es una fecha
# $date (Date) - a day that hasn't come yet
past-future = { $date } aún no ha llegado
past-no-client = Sin nombre de cliente
# $text (Text) - what stands in place of an amount
past-bad-amount = «{ $text }» no es un importe
past-nothing = No se han encontrado visitas. La lista necesita una columna con la fecha y otra con el nombre del cliente.
past-not-text = Esta aplicación no puede leer ese archivo. Guárdalo como CSV, o copia las celdas y pégalas aquí.
# On the button.
# $visits (Words) - 12 visits
past-add = Añadir { $visits }
# $n (Count) - 12
past-done = { $n ->
    [one] { $n } visita ya está en la aplicación.
   *[other] { $n } visitas ya están en la aplicación.
}
# $visits (Words) - 12 visits
past-ask-undo = Esto quita { $visits }, con los clientes, pianos, facturas y pagos que llegaron con ellas. Lo que hayas tocado desde entonces se queda.
past-undone = Se ha quitado todo.
# $n (Count) - how many visits stayed
past-undone-but = { $n ->
    [one] Se ha quitado, salvo { $n } visita en la que has trabajado desde entonces.
   *[other] Se ha quitado, salvo { $n } visitas en las que has trabajado desde entonces.
}
# $visits (Words) - 12 visits
did-bring-in = { $visits } añadidas desde una lista

## Words that people use in lists of their own work. They are never shown. The app looks for them, so give every one that is common in
## your language, with commas between them, in small letters. English ones count in every language.

# Headings of columns.
# $column (one of day, client, charge, note) - what is in the column
past-headings = { $column ->
    [day] fecha, día, dia, fecha de visita, fecha del servicio
    [client] cliente, clienta, nombre, nombre del cliente
    [charge] importe, precio, cobro, cobrado, total, tarifa, coste, costo, monto, pagado
   *[note] notas, nota, comentarios, comentario, descripción, descripcion, servicio, trabajo, detalles, observaciones, concepto
}
# What stands before the way someone paid: "payment with cash", "paid by check".
past-paid-words = pago, pagó, pagado, pagada, pagos
# $how (one of cash, venmo, check, card, transfer) - a way to pay
past-way-words = { $how ->
    [cash] efectivo, metálico, metalico
    [venmo] venmo
    [check] cheque
    [card] tarjeta, crédito, débito, visa, mastercard
   *[transfer] transferencia, bizum
}
# How the words begin that tell a tuning from other work.
past-tuning-words = afin
