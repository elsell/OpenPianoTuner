account-signed-in = Sesión iniciada
account-not-signed-in = Sin iniciar sesión
account-again = Vuelve a iniciar sesión
account-again-why = La sesión ha caducado. Tus pianos están a salvo en este dispositivo. Vuelve a iniciar sesión para seguir sincronizándolos.
account-failed = No se ha podido iniciar sesión. Inténtalo otra vez.
account-can = Todo funciona sin una cuenta. Inicia sesión para tener tus pianos también en tus otros dispositivos.
account-needs-server = Todo funciona sin una cuenta. Para tener tus pianos también en tus otros dispositivos, escribe la dirección de un servidor de Open Piano Tuner e inicia sesión en él.
sync-waiting-connection =
    { $count ->
        [one] { $count } cambio a la espera de conexión.
       *[other] { $count } cambios a la espera de conexión.
    }
sync-waiting =
    { $count ->
        [one] { $count } cambio por enviar.
       *[other] { $count } cambios por enviar.
    }
sync-fetching = Descargando lo que hay en tus otros dispositivos.
sync-offline = Sin conexión con el servidor.
sync-offline-since =
    { $when ->
        [now] Sin conexión con el servidor. Última sincronización ahora mismo.
        [minutes]
            { $count ->
                [one] Sin conexión con el servidor. Última sincronización hace { $count } minuto.
               *[other] Sin conexión con el servidor. Última sincronización hace { $count } minutos.
            }
        [hours]
            { $count ->
                [one] Sin conexión con el servidor. Última sincronización hace { $count } hora.
               *[other] Sin conexión con el servidor. Última sincronización hace { $count } horas.
            }
       *[day] Sin conexión con el servidor. Última sincronización el { $day }.
    }
sync-arrived = Los cambios de otro dispositivo aparecerán cuando dejes de escuchar.
sync-connecting = Conectando.
sync-in-step =
    { $when ->
        [now] Sincronizado ahora mismo.
        [minutes]
            { $count ->
                [one] Sincronizado hace { $count } minuto.
               *[other] Sincronizado hace { $count } minutos.
            }
        [hours]
            { $count ->
                [one] Sincronizado hace { $count } hora.
               *[other] Sincronizado hace { $count } horas.
            }
       *[day] Sincronizado el { $day }.
    }
sync-in-step-behind =
    { $when ->
        [now] Sincronizado ahora mismo, salvo cambios hechos con una versión más nueva de la app. Actualiza esta para verlos.
        [minutes]
            { $count ->
                [one] Sincronizado hace { $count } minuto, salvo cambios hechos con una versión más nueva de la app. Actualiza esta para verlos.
               *[other] Sincronizado hace { $count } minutos, salvo cambios hechos con una versión más nueva de la app. Actualiza esta para verlos.
            }
        [hours]
            { $count ->
                [one] Sincronizado hace { $count } hora, salvo cambios hechos con una versión más nueva de la app. Actualiza esta para verlos.
               *[other] Sincronizado hace { $count } horas, salvo cambios hechos con una versión más nueva de la app. Actualiza esta para verlos.
            }
       *[day] Sincronizado el { $day }, salvo cambios hechos con una versión más nueva de la app. Actualiza esta para verlos.
    }
sync-refused =
    { $count ->
        [one] El servidor no acepta { $count } cambio. Está a salvo en este dispositivo.
       *[other] El servidor no acepta { $count } cambios. Están a salvo en este dispositivo.
    }
files-all = Todos están en el servidor.
files-sending =
    { $count ->
        [one] Enviando { $count } al servidor.
       *[other] Enviando { $count } al servidor.
    }
files-wait =
    { $count ->
        [one] { $count } por enviar.
       *[other] { $count } por enviar.
    }
files-wait-for-wifi =
    { $count ->
        [one] { $count } a la espera de wifi.
       *[other] { $count } a la espera de wifi.
    }
files-full =
    { $count ->
        [one] En tu servidor no queda espacio para { $count } de ellos. Está a salvo en este dispositivo.
       *[other] En tu servidor no queda espacio para { $count } de ellos. Están a salvo en este dispositivo.
    }
files-not-kept = Este servidor aún no guarda sonidos ni fotos. Están a salvo en este dispositivo.
files-refused =
    { $count ->
        [one] El servidor no acepta { $count } de ellos. Está a salvo en este dispositivo.
       *[other] El servidor no acepta { $count } de ellos. Están a salvo en este dispositivo.
    }
sound-elsewhere = Este sonido está en el dispositivo que lo oyó.
sound-not-sent-yet = Este sonido aún no está en el servidor. Está en el dispositivo que lo oyó.
sound-no-connection = No hay conexión para descargar este sonido.
addresses-offer = Sugerir direcciones mientras escribo
addresses-offer-why = Elige tu estado una vez. También funciona sin conexión.
addresses-coming = Descargando las direcciones de { $state }
addresses-type-on = Mientras tanto puedes seguir escribiendo.
addresses-none = No hay sugerencias para esta dirección
addresses-none-why = Sigue escribiendo, o añade otro estado.
addresses-fetching = Descargando
addresses-failed = No llegó. Revisa tu conexión y toca otra vez.
addresses-some = Faltan muchas direcciones
app-back = Atrás
app-close = Cerrar
app-waiting = Algo nuevo
app-done = Listo
app-choose = Elegir
app-photo-elsewhere = En camino desde tu otro dispositivo
app-clear = Borrar
app-open = Abierto
app-folded = Cerrado
app-controls = Controles
app-screens = Pantallas
app-more = Más
app-larger = Ampliar { $graph }
app-smaller = Reducir { $graph }
app-whole = Mostrar todo
app-larger-short = Ampliar
app-smaller-short = Reducir
app-graphs = Gráficas
app-page = { $screen } - Open Piano Tuner
tuned-on = Afinado el { $date }
never-tuned = Aún sin afinar
tuned-and-due = Afinado el { $date }. Le toca otra vez el { $due }.
tuned-and-overdue = Afinado el { $date }. Le tocaba el { $due }.
tuned-no-next = Afinado el { $date }. Desactivaste los avisos de este piano.
first-due = La próxima afinación es el { $due }.
every-months =
    { $n ->
        [one] Cada mes
       *[other] Cada { $n } meses
    }
every-usual =
    { $n ->
        [one] Lo habitual, cada mes
       *[other] Lo habitual, cada { $n } meses
    }
every-never = No avisarme
months =
    { $n ->
        [one] { $n } mes
       *[other] { $n } meses
    }
client-none = Sin cliente
client-line = { $pianos }. { $tuned }.
client-line-one = { $piano }. { $tuned }.
client-line-none = Aún sin pianos
client-due = Le toca
client-call = Llamar
client-text = Mensaje
client-email = Correo
client-map = Cómo llegar
client-form-new = Cliente nuevo
client-form-edit = Datos del cliente
piano-line = { $client }. { $tuned }.
piano-and-more = { $piano }. { $what }
visit-tuned-badge = Afinado
service-none = Aún no hay notas
tuning-start = Empezar a afinar
tuning-go-on = Seguir afinando
tuning-look = Ver esta afinación
visit-open = Esta visita
visit-start = Empezar una visita sin afinar
piano-and-client = { $piano }, { $client }
service-struck = De { $from } a { $to } tocaste { $keys }.
service-struck-days = Del { $from } al { $to } tocaste { $keys }.
service-not-struck = No se tocó ninguna tecla en esta visita.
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
part-name-photos = { $part } ({ $n })
part-how =
    { $how ->
        [fine] Bien
        [needs] Por arreglar
       *[done] Hecho
    }
part-look = Revisar
part-last-needs = Por arreglar el { $date }.
part-last-needs-note = Por arreglar el { $date }: { $note }
photos =
    { $n ->
        [one] { $n } foto
       *[other] { $n } fotos
    }
photo-no-camera = Open Piano Tuner no tiene permiso para usar la cámara. Puedes cambiarlo en los ajustes de tu dispositivo.
photo-unreadable = Ese archivo no se puede abrir aquí como foto. Uno guardado como JPEG o PNG funciona en todas partes.
inspection-none = Sin empezar
inspection-needs =
    { $n ->
        [one] { $n } parte por arreglar
       *[other] { $n } partes por arreglar
    }
inspection-open =
    { $n ->
        [one] Falta { $n } parte
       *[other] Faltan { $n } partes
    }
inspection-fine = Todo está en orden
inspection-all-fine = Todo está bien
inspection-rest-fine = El resto está bien
measured-pitch = Tono
measured-pitch-is =
    { $way ->
        [flat] { $cents } cents por debajo antes de afinar
        [sharp] { $cents } cents por encima antes de afinar
       *[level] En su tono antes de afinar
    }
measured-in-tune = Afinado ahora
measured-in-tune-are =
    { $keys ->
        [one] { $keys } de { $all } teclas está a menos de { $cents } cents
       *[other] { $keys } de { $all } teclas están a menos de { $cents } cents
    }
measured-unisons = Unísonos
measured-unisons-clean = No se oyen batidos
measured-unisons-beat = Baten en { $keys }
measured-held = Clavijas firmes
measured-held-all = Todas las teclas se quedaron donde las dejaste
measured-held-not = Se movieron más de { $cents } cents después de dejarlas: { $keys }
measured-slow = Llevaron tiempo
measured-slow-are = { $keys }
money =
    { $currency ->
        [EUR] { $amount } { $sign }
       *[USD] { $sign }{ $amount }
    }
money-below = −{ $money }
invoice-tuning = Afinación de piano
invoice-number = Factura { $number }
invoice-not-sent = Sin enviar
invoice-open = Sin pagar todavía
invoice-due = Vence el { $date }
invoice-late = Venció el { $date }
invoice-part-paid = { $money } pagados. El resto vence el { $date }.
invoice-part-paid-no-date = { $money } pagados
invoice-part-paid-late = { $money } pagados. El resto venció el { $date }.
invoice-paid = Pagada
invoice-paid-on = Pagada el { $date }
invoice-some-back = Pagada, con { $money } devueltos
invoice-all-back = Pagada y devuelta por completo
invoice-cancelled = Anulada el { $date }
invoice-line-empty = Algo sin nombre
invoice-line = En la factura
estimate-line = En el presupuesto
invoice-add-own = Otra cosa
invoice-discount = Descuento
line-times = { $n } × { $money }
invoice-send = Enviar
invoice-send-again = Enviar de nuevo
invoice-send-receipt = Enviar recibo
invoice-page = Página { $n } de { $all }. Púlsala para pasar.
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
payments =
    { $n ->
        [one] { $n } pago
       *[other] { $n } pagos
    }
pay-work = Trabajo de piano
pay-with-tip = { $money } y { $tip } de propina
pay-with-tax = { $money } son impuestos
pay-rest = Quedan { $money } por pagar después de esto.
pay-too-much = Son { $money } más de lo que queda.
tip-none = Sin propina
tip-own = Otra
tips-off = No preguntar
tips-on = Propinas
cash-exact = Justo
cash-change = Devuelve { $money }
venmo-to = Venmo @{ $name }, { $money }
venmo-scan = Apunte aquí con la cámara del teléfono, o pulse. Venmo se abre con el importe puesto.
venmo-mark = Por favor, márquelo como compra en Venmo.
venmo-pay = Pagar con Venmo:
venmo-pay-marked = Pagar con Venmo, y por favor márquelo allí como compra:
pay-mark = Marcar { $money } como pagado
pay-marked = { $how }, { $money }
pay-all-paid = Esta factura está pagada por completo.
given-back = Devolución, { $how }
with-tip = propina de { $money }
payment-in = Pago
payment-back = Dinero devuelto
refund-most = Como mucho { $money }.
refund-mark = Marcar { $money } como devuelto
letter-hello = Hola
letter-hello-name = Hola, { $name }
invoice-letter = { $hello }: aquí tiene la factura { $number } de { $money }, que vence el { $date }. ¡Gracias!
invoice-letter-no-date = { $hello }: aquí tiene la factura { $number } de { $money }. ¡Gracias!
receipt-letter = { $hello }: aquí tiene el recibo de la factura { $number }, { $money } pagados. ¡Gracias!
invoice-subject = Factura { $number } de { $shop }
nudge-letter = { $hello }: le recuerdo que la factura { $number } de { $money } vence el { $date }.
nudge-letter-late = { $hello }: le recuerdo que la factura { $number } de { $money } venció el { $date }.
nudge-letter-no-date = { $hello }: le recuerdo que la factura { $number } de { $money } sigue pendiente.
nudge-asked = { $standing }. Le escribiste el { $asked }.
terms-at-once = En el momento
terms-days =
    { $n ->
        [one] { $n } día
       *[other] { $n } días
    }
earnings-year = { $year }
earnings-of-which-late = { $money } con retraso
earnings-none-open = Todo está pagado
earnings-none-here = Ninguna
earnings-none-found = No se encontró nada
money-reminder = Sin pagar todavía
price-usual-badge = Afinación
report-period =
    { $period ->
        [month] Este mes
        [lastMonth] El mes pasado
        [quarter] Este trimestre
        [year] Este año
        [lastYear] El año pasado
       *[all] Todo
    }
report-month = { $month } { $year }
report-before =
    { $period ->
        [month] { $money } el mes anterior
        [quarter] { $money } el trimestre anterior
       *[year] { $money } el año anterior
    }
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
report-count = { $n } ×
report-invoiced = { $money } antes de impuestos, pagados o no.
earnings-owed = { $money } sin pagar
invoice-word = Factura
receipt-word = Recibo
invoice-word-cancelled = Anulada
invoice-fact-number = Número
invoice-fact-date = Fecha
invoice-fact-due = Vence el
invoice-to = Para
invoice-piano = Piano
invoice-serial = Número de serie { $serial }
invoice-what = Concepto
invoice-amount = Importe
invoice-before-tax = Antes de impuestos
invoice-tax = Impuesto, { $rate }
invoice-total = Total
invoice-paid-so-far = Pagado
invoice-left = Por pagar
invoice-too-much = Pagado de más
invoice-given-back = Devuelto
tip-received = Propina, gracias
invoice-how-to-pay = Cómo pagar
invoice-note = Nota
invoice-file = Factura { $number } { $client }
estimate-number = Presupuesto { $number }
estimate-add = Añadir al presupuesto
estimate-until = Válido hasta el { $date }
estimate-waiting = Esperando respuesta
estimate-over = Sin respuesta al { $date }
estimate-accepted = Aceptado el { $date }
estimate-declined = Rechazado el { $date }
estimates-open =
    { $n ->
        [one] { $n } abierto
       *[other] { $n } abiertos
    }
estimate-word = Presupuesto
estimate-fact-until = Válido hasta
estimate-file = Presupuesto { $number } { $client }
estimate-subject = Presupuesto { $number } de { $shop }
estimate-letter = { $hello }: aquí tiene el presupuesto de { $money }, válido hasta el { $date }. Escríbame si quiere que siga adelante.
estimate-letter-no-date = { $hello }: aquí tiene el presupuesto de { $money }. Escríbame si quiere que siga adelante.
did-estimate = Enviaste un presupuesto a { $client }
did-estimate-accepted = { $client } aceptó un presupuesto
did-estimate-declined = { $client } rechazó un presupuesto
repeat-name = Factura periódica
repeat-this = Repetir esta factura
repeat-open = Abrir la factura periódica
repeat-every =
    { $every ->
        [w1] Cada semana
        [w2] Cada 2 semanas
        [m1] Cada mes
        [m2] Cada 2 meses
        [m3] Cada 3 meses
        [m6] Cada 6 meses
       *[m12] Cada año
    }
repeat-line = { $every }. { $standing }
repeat-next = La próxima, el { $date }
repeat-ready = Lista desde el { $date }
repeat-stopped = Detenida el { $date }
repeat-over = Terminó el { $date }
repeat-reminder = Facturas listas para enviar
payplan-title = Plan de pagos
payplan-whole = Todo de una vez
payplan-deposit = Anticipo y resto
payplan-in-parts =
    { $n ->
        [one] { $n } pago
       *[other] { $n } pagos
    }
payplan-deposit-name = Anticipo
payplan-rest = El resto
payplan-accepted = Al aceptar
payplan-after =
    { $n ->
        [one] { $n } día después de aceptar
       *[other] { $n } días después de aceptar
    }
payplan-part = Pago { $n } de { $all }
invoice-add = Añadir a la factura
invoice-next-part = Próximo pago de { $money }, el { $date }
invoice-next-part-late = { $money } vencidos desde el { $date }
invoice-letter-parts = { $hello }: aquí tiene la factura { $number } de { $money }. El próximo pago es de { $part } y vence el { $date }. ¡Gracias!
invoice-letter-parts-now = { $hello }: aquí tiene la factura { $number } de { $money }. El primer pago, de { $part }, vence ya. ¡Gracias!
nudge-letter-part = { $hello }: le recuerdo que el próximo pago de la factura { $number }, de { $money }, vence el { $date }.
nudge-letter-part-late = { $hello }: le recuerdo que { $money } de la factura { $number } vencieron el { $date }.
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
csv-file = Pagos hasta { $day }
csv-file-span = Pagos del { $first } al { $last }
due-line = { $piano }. Afinado el { $date }.
due-letter = Hola, { $name }: su piano se afinó por última vez el { $date }, así que ya le toca otra vez. ¿Quiere que busquemos un día?
due-letter-no-date = Hola, { $name }: a su piano ya le toca una afinación. ¿Quiere que busquemos un día?
due-reminder = Les toca afinación
due-subject = A su piano le toca una afinación
due-send-text = Enviar como mensaje
due-send-email = Enviar por correo
due-asked = { $due } Le escribiste el { $asked }.
due-asked-badge = Avisado
due-not-later = No
due-in-months =
    { $n ->
        [one] En un mes
       *[other] En { $n } meses
    }
activity-everything = Actividad
did-tune = Afinaste { $piano }
did-visit = Visitaste { $piano }
did-self-check = Autorrevisión de { $piano }
did-client-added = Añadiste a { $client }
did-client-changed = Cambiaste los datos de { $client }
did-client-deleted = Eliminaste a un cliente
did-piano-added = Añadiste { $piano }
did-piano-filed = { $piano } es ahora de { $client }
did-piano-changed = Cambiaste los datos de { $piano }
did-note = Escribiste notas de servicio de { $piano }
did-call = Llamaste a { $client }
did-write = Escribiste a { $client }
did-remind = Avisaste a { $client } de una afinación
did-put-off = Aplazaste el aviso de { $piano }
did-invoice = Enviaste una factura a { $client }
did-pay = Pago de { $client }
did-cancel = Anulaste una factura de { $client }
did-ask-to-pay = Le recordaste un pago a { $client }
did-give-back = Devolviste dinero a { $client }
did-inspect = Revisaste { $piano }
did-photo = Hiciste fotos de { $piano }
someone-deleted = un cliente eliminado
clients-count =
    { $n ->
        [one] { $n } cliente
       *[other] { $n } clientes
    }
past-summary = { $visits } a { $clients }, { $money } en total
past-summary-free = { $visits } a { $clients }
past-known =
    { $n ->
        [one] { $n } de estos clientes ya está en la aplicación, y sus visitas se añaden ahí.
       *[other] { $n } de estos clientes ya están en la aplicación, y sus visitas se añaden ahí.
    }
past-here =
    { $n ->
        [one] { $n } visita ya está en la aplicación y no se añade otra vez.
       *[other] { $n } visitas ya están en la aplicación y no se añaden otra vez.
    }
past-all-here = Todas estas visitas ya están en la aplicación.
past-left-out = Se queda fuera: { $columns }.
past-here-badge = Ya está
past-line = { $date }. { $what }
past-line-number = Línea { $n }
past-no-day = Sin fecha
past-bad-day = «{ $text }» no es una fecha
past-future = { $date } aún no ha llegado
past-no-client = Sin nombre de cliente
past-bad-amount = «{ $text }» no es un importe
past-nothing = No se han encontrado visitas. La lista necesita una columna con la fecha y otra con el nombre del cliente.
past-not-text = Esta aplicación no puede leer ese archivo. Guárdalo como CSV, o copia las celdas y pégalas aquí.
past-add = Añadir { $visits }
past-done =
    { $n ->
        [one] { $n } visita ya está en la aplicación.
       *[other] { $n } visitas ya están en la aplicación.
    }
past-ask-undo = Esto quita { $visits }, con los clientes, pianos, facturas y pagos que llegaron con ellas. Lo que hayas tocado desde entonces se queda.
past-undone = Se ha quitado todo.
past-undone-but =
    { $n ->
        [one] Se ha quitado, salvo { $n } visita en la que has trabajado desde entonces.
       *[other] Se ha quitado, salvo { $n } visitas en las que has trabajado desde entonces.
    }
did-bring-in = { $visits } añadidas desde una lista
past-headings =
    { $column ->
        [day] fecha, día, dia, fecha de visita, fecha del servicio
        [client] cliente, clienta, nombre, nombre del cliente
        [charge] importe, precio, cobro, cobrado, total, tarifa, coste, costo, monto, pagado
       *[note] notas, nota, comentarios, comentario, descripción, descripcion, servicio, trabajo, detalles, observaciones, concepto
    }
past-paid-words = pago, pagó, pagado, pagada, pagos
past-way-words =
    { $how ->
        [cash] efectivo, metálico, metalico
        [venmo] venmo
        [check] cheque
        [card] tarjeta, crédito, débito, visa, mastercard
       *[transfer] transferencia, bizum
    }
past-tuning-words = afin
interval =
    { $interval ->
        [third] Tercera mayor
        [sixth] Sexta mayor
        [tenth] Décima mayor
        [seventeenth] Decimoséptima mayor
        [fourth] Cuarta
       *[fifth] Quinta
    }
interval-inside =
    { $interval ->
        [third] tercera mayor
        [sixth] sexta mayor
        [tenth] décima mayor
        [seventeenth] decimoséptima mayor
        [fourth] cuarta
       *[fifth] quinta
    }
check-target = objetivo { $cents }
check-interval = { $lower } con { $upper }, { $beats }
check-interval-heard = { $lower } con { $upper }, { $beats }, se oyó { $heard }
check-interval-heard-none = { $lower } con { $upper }, { $beats }, no se oyeron
check-title = { interval } { $lower } con { $upper }
check-none = Ningún intervalo por debajo de esta tecla
check-none-why = Elige una tecla más aguda: estas comprobaciones necesitan otra tecla por debajo.
check-too-fast = Estos batidos son demasiado rápidos para medirlos. Elige otro intervalo.
check-strike = Toca { $lower } y { $upper } a la vez y déjalas sonar 2 segundos.
check-too-short = Ha sido demasiado corto para medirlo. Toca otra vez { $lower } y { $upper } y déjalas sonar.
check-heard-none = ninguno
check-right = Bien. La { interval-inside } bate como pide la curva de este piano.
check-too-slow = Demasiado lento para medirlo, y apenas se esperaban batidos: la { interval-inside } está más o menos bien.
check-no-beat = No se oye un batido claro, aunque se esperaban { $beats }. Toca otra vez las dos teclas, con la misma fuerza.
check-off =
    { $much ->
        [little] Un poco { check-speed }
       *[much] Demasiado { check-speed }
    }. La { interval-inside } es unos { $cents } cents { check-width } que en la curva de este piano.
check-speed =
    { $speed ->
        [fast] rápido
       *[slow] lento
    }
check-width =
    { $width ->
        [wider] más ancha
       *[narrower] más estrecha
    }
check-verdict =
    { $verdict ->
        [right] Bien
        [fast] Rápido
        [slow] Lento
       *[none] Sin batidos
    }
check-pair = { $lower } con { $upper }
check-saved-detail = { interval }, { $at }, oído: { $heard }, esperado: { $expected }
check-rough = Mientras suena caben menos de dos batidos, así que esto es aproximado.
octave-type =
    { $kind ->
        [two-one] 2:1
        [four-two] 4:2
       *[six-three] 6:3
    }
octave-name = { $lower } a { $upper }
octave-heard = Octava { $lower } con { $upper }
octave-heard-why = dos teclas tocadas a la vez, no cuenta como golpe
octave-width =
    { $width ->
        [pure] { $give }, 2:1 pura
        [wide] { $give }, más ancha que la pura
       *[narrow] { $give }, más estrecha que la pura
    }
octave-unsure = No es seguro
octave-first-look = Primera lectura
octave-settled = Estable
octave-pure = Una octava { octave-type } pura
octave-nearest-wide = Lo más cercano es una octava { octave-type } algo ancha ({ $beats })
octave-nearest-narrow = Lo más cercano es una octava { octave-type } algo estrecha ({ $beats })
octave-verdict-right = { $nearest }, justo como pide la curva de este piano.
octave-verdict = { $nearest }, { $cents } cents { check-width } de lo que pide la curva de este piano.
octave-pair = Parcial { octave-pair-lower } de { $lower } con parcial { octave-pair-upper } de { $upper }
octave-pair-lower = { $a }
octave-pair-upper = { $b }
octave-pair-off = { $cents } c, { $beats }
octave-pair-nearest = El más cercano
octave-guide-width = Anchura
    .about = Cuántos cents tiene de más o de menos, y si la curva de este piano pide más o menos
octave-guide-type = Parciales que coinciden
    .about = A qué tipo de octava se parece más, como 2:1 o 4:2
octave-guide-beats = Batidos
    .about = Con qué rapidez baten las dos teclas entre sí, en número y en forma de onda
client-tuned = Afinado el { $date }
client-heard = Escuchado el { $date }
client-visit-check = { $date }, autorrevisión
client-visit-now = { $date }, esta visita
client-average = Distancia media a la curva
client-average-before = antes de afinar
client-average-was = antes { $cents }
client-within = teclas a menos de { $cents } cents
client-within-was = teclas a menos de { $cents } cents, antes { $before }
client-clean = teclas con el unísono limpio
client-clean-was = teclas con el unísono limpio, antes { $before }
client-stop = Parar
client-play-all = Oír todo
client-tap = Pulsa una tecla para oírla
client-key-both = { $key }: { $before } antes, { $after } después
client-key-before = { $key }: { $before } antes
client-key-after = { $key }: { $after } después
client-key-none = { $key } no se grabó
self-check-title = Autorrevisión del piano
self-check-press = Toca esta tecla una vez con firmeza y déjala sonar.
self-check-skipped = Omitida. Toca esta tecla una vez con firmeza y déjala sonar.
self-check-all = Gracias, ya están todas las teclas.
self-check-other-key = Eso ha sonado como { $heard }. Toca la tecla iluminada, { $wanted }.
self-check-not-clear = No se ha oído con claridad. Toca la tecla iluminada una vez, con firmeza, y déjala sonar.
self-check-again = Se ha oído, pero no con suficiente claridad. Tócala otra vez y déjala sonar.
self-check-got = { $key } leída. Ahora la siguiente tecla iluminada.
self-check-listen = Pulsa Escuchar y luego toca la tecla iluminada.
self-check-progress = Tecla { $n } de { $of }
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
self-check-result =
    { $near ->
        [one] Gracias. { $near } de { $of } teclas está a menos de { $cents } cents.
       *[other] Gracias. { $near } de { $of } teclas están a menos de { $cents } cents.
    }
self-check-none-moved = Ninguna tecla se ha movido desde la última afinación.
self-check-moved = Se han movido desde la última afinación: { $keys }.
self-check-off = de su objetivo
self-check-off-moved = de su objetivo, { $cents } desde la última afinación
self-check-moved-badge = Movida
self-check-opened =
    { $near ->
        [one] Autorrevisión de tu cliente del { $day }: { $near } de { $of } teclas está a menos de { $cents } cents.
       *[other] Autorrevisión de tu cliente del { $day }: { $near } de { $of } teclas están a menos de { $cents } cents.
    }
self-check-here-already = Esa autorrevisión ya está aquí.
self-check-no-file = Ese archivo no es una autorrevisión. Pide el que crea la app cuando se termina la última tecla.
drawing-flat = bajo
drawing-sharp = alto
drawing-now = ahora
drawing-seconds-ago = hace { $seconds } s
drawing-quiet = flojo
drawing-good = bien
drawing-loud = muy fuerte
drawing-wound = entorchadas
drawing-plain = lisas
drawing-curve = curva
drawing-expected = esperado
drawing-twice-as-fast = el doble
drawing-half-as-fast = la mitad
drawing-no-beats = 0/s
drawing-milliseconds = { $ms } ms
drawing-thousands = { $k }k
drawing-trace-empty = Aquí aparece cada golpe, y la línea sigue a la clavija
drawing-beats-empty = Toca una tecla para ver batir sus cuerdas
drawing-beats-empty-key = Toca otra vez la tecla para ver sus batidos
drawing-time-empty = Aquí verás el tiempo de cada tecla a medida que afinas
drawing-earnings-empty = Aquí verás los pagos, mes a mes
drawing-checks-empty = Aún no hay comprobaciones
drawing-client-empty = No hay golpes en esta visita
drawing-last-empty = Haz un barrido del piano antes de afinarlo
drawing-spectrum-empty = Aún no hay sonido
drawing-partials-empty = Aquí verás los parciales de cada golpe
drawing-partials-none = No se ha leído ningún parcial
language-name = Español
key-names = syllables
syllable-c = Do
syllable-d = Re
syllable-e = Mi
syllable-f = Fa
syllable-g = Sol
syllable-a = La
syllable-b = Si
syllable-middle-octave = 4
key-names-auto = Según el idioma
key-names-row = { $c } { $d } { $e } { $f } { $g } { $a } { $b }
language-auto = Según el dispositivo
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
curves-from =
    { $count ->
        [one] Con { $count } tecla medida; la línea gruesa es la que se usa.
       *[other] Con { $count } teclas medidas; la línea gruesa es la que se usa.
    }
curves-cannot = Con estas cuerdas no se puede calcular «{ $asked }», así que los objetivos salen de «{ $used }».
curves-differ = Donde más difieren los métodos es en { $key }: { $cents } cents.
curves-nearest = Este barrido se parece más a «{ $title }», a { $cents } cents de media.
curves-sweep-before = { $keys } de la pasada previa de esta visita
curves-sweep-after = { $keys } de la pasada final de esta visita
keyboard-fit-lines = Dos líneas suaves
    .about = Traza una línea suave por las cuerdas entorchadas y otra por las lisas. Basta con pocas teclas, y una mala lectura no la desvía mucho.
keyboard-fit-readings = Seguir las lecturas
    .about = Parte de las dos líneas suaves y luego sigue lo que muestran las cuerdas de este piano a cada lado del cambio de entorchadas a lisas. Lo mejor tras un barrido completo.
keyboard-fit-own = Cada cuerda, la suya
    .about = Cada tecla que has tocado conserva su propia lectura y las demás se rellenan con sus vecinas. Una mala lectura se queda, así que toca con cuidado.
fit-locked = La curva está fijada, así que esto no mueve ningún objetivo hasta que la liberes.
fit-worth-striking = Conviene tocar estas, porque sus vecinas no bastan para calcularlas: { $keys }.
fit-safe-to-skip = Puedes omitir: { $keys }.
string-fit-weighted = Línea ponderada
    .about = Usa todos los parciales que ha oído, se fía más de los claros y deja fuera los que no encajan con la cuerda.
string-fit-straightest = Línea más recta
    .about = Busca la cuerda en la que coincide la mayoría de los parciales, así que uno o dos falsos apenas importan.
string-fit-longer = Más escucha en los agudos
    .about = Como la línea ponderada, pero desde { KEY("C6") } hacia arriba escucha más tiempo cada sonido. Así, los golpes repetidos en las cuerdas más agudas coinciden mejor.
string-fit-pairs = La mitad de todos los pares
    .about = Calcula la rigidez con cada par de parciales y se queda con la respuesta del medio.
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
temperament-detail =
    Música: { $years }
    { $about }
temperament-any-music = cualquiera, sin una época propia
temperament-text-equal = Todas las tonalidades suenan parecidas. Es la opción habitual.
temperament-text = Va bien con música { $years }.
temperament-text-modern = Moderno, para música de cualquier época.
temperament-in-use-equal = En uso: Igual.
temperament-in-use = En uso: { $title }. Cents respecto al igual, sumados a la curva: { $notes }.
temperament-note = { $note } { $cents }
temperament-graph-equal = La gráfica es la curva de afinación de este piano. Elige otro temperamento para ver qué notas mueve.
temperament-graph = La línea gruesa es la curva de afinación de este piano en { $title }, y la fina es la misma curva en Igual.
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
raise-good-default = { $title } (buena opción para empezar)
raise-start-here =
    ¿No sabes cuál? Empieza por esta: viene de una patente de CyberTuner de 1998.
    { $detail }
raise-detail =
    { $order ->
        [up] Afina: de { KEY("A0") } hacia arriba hasta { KEY("C8") }, con los unísonos sobre la marcha
        [tenor] Afina: del tenor hacia arriba hasta { KEY("C8") } y luego los graves hacia abajo
       *[any] Afina: en cualquier orden
    }
    { $about }
    Si todo está 40 cents por debajo: { $low } cents por encima en { KEY("A1") }, { $middle } en { KEY("A4") } y { $high } en { KEY("A6") }.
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
raise-other-order = Esta subida de tono está pensada para el orden «{ $order }». En otro orden, sus cantidades no son correctas.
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
step-now = Paso { $n } de { $of }, { $key }
step-now-do = Paso { $n } de { $of }, { $key }: { $what }
step-title = { $n }. { $key }
step-both = { $a }; { $b }
step-fork =
    { $at ->
        [start] Ajústala a tu diapasón o a su objetivo
       *[middle] ajústala a tu diapasón o a su objetivo
    }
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
step-wide-4-2 = { $step }, un cent ancha como octava 4:2
step-wide-6-3 = { $step }, un cent ancha como octava 6:3
step-share-out = { $step }. Luego comprueba { $low }–{ $high }: una cuarta parte de su error corresponde a cada una de las cuatro últimas cuartas
step-no-beat = { $step }, sin batidos
step-even = { $step }. Desde aquí las terceras se aceleran por igual
step-circle = { $step }. Luego comprueba { $low }–{ $high }, donde se cierra el círculo
step-check = { $lower } con { $upper } { $beats }
step-check-between = { $lower } con { $upper } { $beats }, más rápido que { $slow-lower } con { $slow-upper } a { $slow-beats } y más lento que { $fast-lower } con { $fast-upper } a { $fast-beats }
last-is =
    { $family ->
        [equal] Temperamento igual, o muy cercano
        [mild] Un temperamento ligeramente desigual
        [strong] Un temperamento muy desigual
       *[meantone] Un temperamento mesotónico
    }
last-is-probably =
    { $family ->
        [equal] Probablemente temperamento igual, o muy cercano
        [mild] Probablemente un temperamento ligeramente desigual
        [strong] Probablemente un temperamento muy desigual
       *[meantone] Probablemente un temperamento mesotónico
    }
last-unknown = No se puede saber qué temperamento es
last-from = Con { $keys } de la pasada previa del { $date }.
last-uneven = Las teclas se han movido de forma demasiado irregular, unos { $cents } cents cada una, para fiarse de ningún patrón.
last-drifted = Las teclas se han movido unos { $cents } cents cada una por su cuenta, tanto como difieren los temperamentos entre sí.
last-stretched = Las octavas se estiraron, como hace un afinador o una app de afinación.
last-not-stretched = Las octavas no se estiraron, como con un afinador cromático sencillo.
last-pitch =
    { $way ->
        [flat] El centro está ahora { $cents } cents por debajo de 440 Hz, así que el último { KEY("A4") } estaba entre { $low } y { $high } Hz.
        [sharp] El centro está ahora { $cents } cents por encima de 440 Hz, así que el último { KEY("A4") } estaba entre { $low } y { $high } Hz.
       *[level] El centro está ahora en 440 Hz, así que el último { KEY("A4") } estaba entre { $low } y { $high } Hz.
    }
last-wetter = Es probable que la sala esté más húmeda que entonces: las notas justo por encima de los bordones han subido más que el resto.
last-drier = Es probable que la sala esté más seca que entonces: las notas justo por encima de los bordones han bajado más que el resto.
last-out-of-line = No van con sus vecinas: { $keys }.
last-more = { $count } más
last-family =
    { $family ->
        [equal] Igual, o casi
        [mild] Ligeramente desigual
        [strong] Muy desigual
       *[meantone] Mesotónico
    }
last-nearest = El más cercano: { $first }, y después { $second }
last-other = Ninguno de estos
cents = { $cents } cents
cents-size = { $cents } cents
cents-short = { $cents } c
give-or-take = ± { $cents } cents
strings-apart = abierto { $cents } cents
beats = { $rate }/s
beats-long = { $rate } por segundo
beats-none = sin batidos
seconds = { $seconds } s
clock = { $minutes }:{ $seconds }
minutes-and-seconds = { $minutes } min { $seconds } s
percent = { $n } %
part-of = { $n } de { $of }
key-range = { $from } a { $to }
day-range = del { $from } al { $to }
key-and-cents = { $key } { $cents }
two-facts = { $a }, { $b }
two-sentences = { $a } { $b }
strikes =
    { $count ->
        [one] { $count } golpe
       *[other] { $count } golpes
    }
keys =
    { $count ->
        [one] { $count } tecla
       *[other] { $count } teclas
    }
partials =
    { $count ->
        [one] { $count } parcial
       *[other] { $count } parciales
    }
strings =
    { $count ->
        [one] { $count } cuerda
       *[other] { $count } cuerdas
    }
flat-or-sharp =
    { $way ->
        [flat] { $cents } cents por debajo
        [sharp] { $cents } cents por encima
       *[level] en su tono
    }
megabytes = { $size } MB
megabytes-few = menos de 1 MB
piano-practice = Piano de práctica
piano-numbered = Piano { $n }
piano-visit = Visita { $n }, { $day }
piano-summary = { $visits }, { $strikes }
piano-summary-locked = { $visits }, { $strikes }, curva fijada
visits =
    { $count ->
        [one] { $count } visita
       *[other] { $count } visitas
    }
piano-of-client = Piano de { $client }
piano-plain-low-auto = Buscarla
piano-plain-low-unknown = No lo sé
piano-visit-info = La visita { $n } empezó el { $day } y tiene { $strikes }.
piano-locked = Curva fijada el { $day } con { $keys }.
piano-not-measured = Aún no hay teclas medidas, así que los objetivos son los de un piano típico.
piano-measured-unlocked = Ya hay medidas de { $keys }. Fija la curva en Barrido para afinar con ella.
piano-measured = Hay medidas de { $keys }.
piano-lowest-plain = La cuerda lisa más grave es { $key }.
wrong-piano = Puede que este piano no sea { $piano }. Sus cuerdas guardadas no coinciden con estas.
wrong-piano-fits = Puede que este piano no sea { $piano }. Sus cuerdas guardadas no coinciden con estas, pero las de { $other } sí.
wrong-piano-mixed = Algunos golpes guardados en { $piano }, de { $days }, pueden ser de otro piano.
move-why-other = Demasiadas de estas cuerdas son distintas de las guardadas para { $piano }. El tono no cuenta, así que esto no se debe a que el piano se haya desafinado ni a una subida de tono. Unas cuerdas nuevas sí pueden causarlo.
move-why-mixed = Los golpes de ahora coinciden con algunos de los guardados para { $piano }, pero no con los marcados aquí.
move-why = Las lecturas y el sonido se mueven juntos y no se pierde nada: se pueden devolver de la misma manera.
moved = Movido a { $piano }: { $strikes }.
moved-open = Ese piano está abierto ahora.
moved-locked = La curva de { $piano } se fijó con ellos dentro: libérala en Barrido y fíjala otra vez.
move-group = { $days }, { $strikes }
move-latest = Lo último
move-new = Un piano nuevo
settings-storage = { $pianos } y { $strikes }, { $size }
settings-new-pianos-now = { $pitch } Hz, { $curve }
pianos =
    { $count ->
        [one] { $count } piano
       *[other] { $count } pianos
    }
settings-screens-own = Las pantallas que venían con esta versión.
settings-screens-newer = Pantallas más nuevas, del { $day }.
news-new = Nuevo
news-version = Versión { $version }
news-about =
    { $n ->
        [one] { $day }, { $n } cambio
       *[other] { $day }, { $n } cambios
    }
news-fixed = Arreglado
news-faster = Más rápido
news-taken-back = Retirado
app-stop = Parar
app-listen = Escuchar
app-no-mic = El micrófono está desactivado para esta app. Actívalo en los ajustes del dispositivo.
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
recording-part-seconds =
    { $count ->
        [one] { $count } segundo. { $about }
       *[other] { $count } segundos. { $about }
    }
recording-part-minutes =
    { $count ->
        [one] { $count } minuto. { $about }
       *[other] { $count } minutos. { $about }
    }
recording-part-done = Hecha
recording-all = { $part }: todo grabado.
recording-quiet = Silencio
recording-talk = Hablar
recording-do-quiet = Mantén la sala en silencio y no toques el piano.
recording-do-talk = Habla con voz normal, sin tocar.
recording-do-one-string = Apaga todas las cuerdas de { $key } menos una, pulsa Listo, toca la tecla una vez y déjala sonar.
recording-do-all-strings = Quita el fieltro, pulsa Listo, toca { $key } una vez y déjala sonar.
recording-do-strike =
    { $how ->
        [softly] Tócala una vez, flojo, y déjala sonar.
        [loudly] Tócala una vez, fuerte, y déjala sonar.
       *[medium] Tócala una vez, a media fuerza, y déjala sonar.
    }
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
recording-do-noise =
    { $noise ->
        [talk] Tócala y, en cuanto suene, habla con voz normal.
        [clap] Tócala y, en cuanto suene, da dos palmadas.
        [knock] Tócala y, en cuanto suene, golpea el mueble con los nudillos.
       *[rustle] Tócala y, en cuanto suene, arruga papel o agita unas llaves.
    }
recording-do-noise-now =
    { $noise ->
        [talk] Ahora habla con voz normal mientras suena.
        [clap] Ahora da dos palmadas mientras suena.
        [knock] Ahora golpea el mueble con los nudillos mientras suena.
       *[rustle] Ahora arruga papel o agita unas llaves mientras suena.
    }
recording-do-pin-ready = Pon la llave de afinar en una clavija de { $key } y pulsa Listo. Luego toca y gira como cuando afinas.
recording-do-pin = Toca y gira como siempre. Pulsa Hecho cuando esté afinada.
recording-listen = Pulsa Escuchar primero.
recording-no-dampers = No se han oído los apagadores. Mantén la tecla hasta que se te diga que la sueltes.
recording-too-loud = Demasiado fuerte para el micrófono. Toca más flojo o aléjate.
recording-too-quiet = Demasiado flojo para medirlo. Toca más fuerte o acércate.
recording-not-clear = { $keys }: no se ha leído con claridad. Toca otra vez y deja sonar.
recording-other-key = Eso ha sonado como { $heard }. Toca { $keys }.
recording-got = Leído: { $keys }.
recording-got-unsure = Leído: { $keys }, marcado como no seguro.
recording-no-session = Aún no hay ninguna sesión
recording-session = Sesión del { $day }, { $n } de { $of } partes hechas
recording-start = Al empezar una parte empieza una sesión. Cada parte se guarda sobre la marcha, así que puedes parar y volver.
takes =
    { $count ->
        [one] { $count } toma
       *[other] { $count } tomas
    }
recording-left-seconds = { $part }, { $n } de { $of }, quedan unos { $seconds } s
recording-left-minutes = { $part }, { $n } de { $of }, quedan unos { $minutes } min
recording-countdown = { $seconds } s
tab-today = Hoy
tab-sweep = Barrido
tab-tune = Afinar
tab-check = Comprobar
tab-octave = Octava
tab-client = Cliente
tuning-leave = Salir de la afinación
today-go-on = Seguir afinando
today-visit = Notas, fotos y factura
today-start = Empezar a afinar
today-all-due = Todos a los que les toca
today-unpaid = Pendiente de cobro
today-lately = Lo último
today-all-activity = Todo lo que has hecho
shared-test-piano = Piano de prueba
shared-settings = Ajustes
shared-tuning-plan = Plan de afinación
shared-key-down = Tecla anterior
shared-key-up = Tecla siguiente
shared-ok = OK
shared-check = Revisar
shared-done = Hecho
shared-usual-settings = Ajustes habituales
shared-advanced = Avanzado
shared-grand = De cola
shared-upright = Vertical
shared-a4 = { KEY("A4") }
shared-hertz = Hz
sweep-methods = Métodos
sweep-restart = Reiniciar
sweep-skip = Omitir tecla
sweep-before = Antes de afinar
sweep-after = Después de afinar
sweep-this-key = Toca esta tecla
sweep-tries = Intentos
sweep-partials = Parciales
sweep-stiffness-label = Rigidez
sweep-last-key = Última tecla
sweep-level = Con qué fuerza oye el micrófono la sala
sweep-keys = Teclas
sweep-keys-drawing = Teclas leídas en esta pasada. Pulsa una para ir a ella, o desliza hasta la que quieras
sweep-time = Tiempo
sweep-strikes-per-key = Golpes por tecla
sweep-redo-weak = Repetir teclas dudosas
sweep-stiffness-title = Rigidez de cada cuerda
sweep-stiffness-drawing = Rigidez medida de cada cuerda y la línea que pasa por ellas
sweep-curve = Curva de afinación
sweep-curve-drawing = La curva de afinación calculada hasta ahora con este piano
sweep-lock = Fijar curva
sweep-unlock = Liberar
tune-sweep-first = Primero, un barrido del piano
tune-skip-sweep = Afinar sin él en esta visita
tune-previous-step = Paso anterior
tune-next-step = Paso siguiente
tune-stop-following = Dejar de seguir
tune-dial = Cuánto se aparta la nota, de baja a la izquierda a alta a la derecha
tune-show-trace = Trazo
tune-show-beats = Batidos
tune-trace-small = Cents de esta tecla en los últimos seis segundos. Pulsa para ampliar
tune-beats-small = Las cuerdas de esta tecla batiendo entre sí. Pulsa para ampliar
tune-unison = Unísono
tune-target = Objetivo
tune-ring = Duración
tune-visit = Esta visita
tune-keyboard = El teclado, con cada tecla coloreada según lo cerca que está. Pulsa una para elegirla, o desliza hasta la que quieras
tune-graph-curve = Curva
tune-graph-curve-drawing = La última lectura de cada tecla frente a la curva de este piano
tune-graph-key = Tecla
tune-graph-key-empty = Aún no hay golpes de esta tecla
tune-graph-time = Tiempo
tune-graph-time-drawing = Cuánto llevó cada tecla
tune-graph-spectrum = Espectro
tune-graph-spectrum-drawing = La fuerza del sonido en cada frecuencia, con los parciales de esta tecla marcados
tune-graph-spectrogram = Espectrograma
tune-graph-spectrogram-detail = Los últimos seis segundos
tune-graph-spectrogram-drawing = El sonido de los últimos segundos por frecuencia, junto a un teclado
tune-graph-partials = Parciales
tune-graph-partials-drawing = Los parciales del último golpe: la fuerza de cada uno y cuánto está por encima de su armónico
tune-graph-stiffness = Rigidez
tune-graph-stiffness-drawing = Rigidez de cada cuerda y, a trazos, la curva de afinación que resulta
tune-graph-sound = Sonido
tune-graph-sound-drawing = El sonido que oye ahora el micrófono
tune-graph-filtered = Un parcial
tune-graph-filtered-drawing = El sonido alrededor del parcial que se está leyendo, sin nada más
tune-graph-rises = Golpes
tune-graph-rises-drawing = Con qué brusquedad sube el sonido y, a trazos, el umbral que cuenta como golpe
tune-graph-decisions = Decisiones
tune-graph-decisions-empty = Aún no se ha decidido nada
tune-graph-trace = Trazo
tune-graph-trace-drawing = Cents de esta tecla en los últimos seis segundos
tune-graph-beats = Batidos
tune-graph-beats-drawing = Las cuerdas de esta tecla batiendo entre sí
check-upper = Tecla superior
check-upper-drawing = Las dos teclas de esta comprobación. Pulsa una tecla para que sea la superior, o desliza hasta la que quieras
check-interval-title = Intervalo
check-interval-detail = Toca las dos teclas a la vez
check-expected = Esperado
check-heard = Oído
check-sure = Certeza
check-beating-drawing = El parcial común de las dos teclas batiendo
check-gauge-drawing = Batidos oídos frente a los esperados
check-visit = Comprobaciones
check-visit-detail = Oído frente a esperado
check-visit-drawing = Todas las comprobaciones de esta visita
check-saved = Comprobaciones guardadas
check-saved-why = Todas las comprobaciones se guardan. Pulsa una para oírla.
check-saved-empty = Aún no hay comprobaciones. Toca dos teclas a la vez aquí o en Afinar.
octave-question = ¿Es la octava lo bastante ancha?
octave-how = Toca dos teclas a una octava de distancia, las dos a la vez, y déjalas sonar. La app reconoce qué octava es, así que no hay que elegir nada antes.
octave-start-drawing = Un teclado con { KEY("A3") } y { KEY("A4") } iluminadas, una octava para empezar
octave-start = { KEY("A3") } con { KEY("A4") } es una buena para empezar.
octave-what = Qué verás
octave-on-tune = También funciona en Afinar: toca allí una octava y esta página se abre sola.
octave-width-label = Anchura
octave-types-drawing = Dónde está esta octava entre los tipos de octava pura
octave-pairs = Parciales que coinciden
octave-beats = Batidos
octave-beats-drawing = La octava batiendo
octave-session = Octavas de esta sesión
octave-session-empty = Aún ninguna
client-self-check = Autorrevisión
client-show = Mostrar al cliente
client-empty = Aún no hay nada que mostrar
client-empty-why = Haz un barrido del piano antes y después de afinar para ver aquí la diferencia.
client-before = Antes
client-after = Después
client-both = Ambos
client-visit = Visita
client-curve = Cada tecla frente a la curva de este piano
client-curve-drawing = Cuánto se apartaba cada tecla de la curva antes y después de afinar
client-keyboard = Pulsa una tecla para oírla antes y después
client-in-tune = Afinadas
client-clean-unisons = Unísonos limpios
self-check-stop = Parar
self-check-drawing = Dónde está la tecla en el piano
self-check-skip = Omitir esta tecla
self-check-results = Resultados
self-check-results-empty = Sin resultados
self-check-send = Enviar a tu afinador
self-check-send-why = Crea un archivo con los resultados y el sonido de cada tecla, para enviarlo por correo o en un chat.
pianos-title = Pianos
pianos-new = Piano nuevo
pianos-new-visit = Empezar otra visita
pianos-new-visit-why = El antes y el después empiezan de nuevo. La curva de afinación se mantiene.
pianos-start-visit = Empezar la visita
pianos-keep-visit = Seguir en esta visita
pianos-go-on = Seguir con la última visita
pianos-visit = Esta visita
pianos-settings = Ajustes del piano
pianos-find = Buscar
pianos-find-example = Piano o cliente
pianos-self-check = Abrir la autorrevisión de un cliente
pianos-open = Abrir otro piano
pianos-empty = Aún no hay otros pianos
pianos-not-found = No hay ningún piano con ese nombre
new-piano-title = Piano nuevo
new-piano-plain = La cuerda más grave de alambre liso, justo por encima de las entorchadas en cobre. Si no lo sabes, la app la encuentra al hacer el barrido del piano.
new-piano-name = Nombre
new-piano-name-example = Cliente, sala, modelo
new-piano-client = Cliente
new-piano-add = Añadir piano
clients-title = Clientes
clients-new = Cliente nuevo
clients-empty = Aún no hay clientes
clients-empty-why = Añade uno con el signo más. Sus pianos, visitas y notas quedarán juntos aquí.
clients-find = Buscar
clients-find-example = Nombre, dirección o piano
clients-not-found = No hay nadie con ese nombre
client-info-edit = Editar
client-info-no-ways = Aún sin teléfono, correo ni dirección
client-info-pianos = Pianos
client-info-no-pianos = Aún no hay pianos
client-info-add-piano = Añadir un piano
client-info-visits = Visitas y notas
client-info-no-visits = Aún no hay visitas
client-edit-name = Nombre
client-edit-phone = Teléfono
client-edit-email = Correo
client-edit-address = Dirección
client-edit-note = Notas
client-edit-note-example = Código de la puerta, estacionamiento, mascotas
client-edit-add = Añadir cliente
client-edit-delete = Eliminar este cliente
client-edit-delete-why = Sus datos se borran de todos tus dispositivos. Sus pianos se quedan, con todas sus visitas y golpes, pero ya sin dueño. Sus facturas también se quedan.
client-edit-delete-yes = Eliminar el cliente
client-edit-keep = Conservar
card-look = Abrirlo sin otra visita
card-client = Cliente
card-whose = Cliente
card-open-client = Abrir este cliente
card-new-client = Cliente nuevo
card-visits = Visitas y notas
card-photos = Fotos
card-next = Próxima afinación
card-next-why = Si no tiene un día propio, la próxima afinación toca ese número de meses después de la última.
card-every = Afinar
card-tuned-before = Última afinación antes de esta app
card-no-day = No se sabe
card-next-day = Próximo día
card-next-by-months = Según los meses
card-piano = Piano
card-maker = Marca y modelo
card-maker-example = Yamaha U1
card-serial = Número de serie
card-year = Año de construcción
card-place = Dónde está
card-place-example = Sala de estar
visit-note = Notas de servicio
visit-note-example = Qué encontraste y qué hiciste
visit-tuned = Cuenta como afinación
visit-tuned-why = Se decide por cuántas teclas has tocado, hasta que lo digas tú. La próxima afinación se cuenta desde aquí.
visit-parts-label = Las partes del piano. Pulsa una para decir cómo la encontraste.
visit-parts-why = Pulsa una parte para decir cómo la encontraste o para añadir una foto.
visit-checklist = Lista de revisión
visit-photos = Fotos
visit-photos-none = Aún no hay fotos de esta visita
inspection-title = Revisión
inspection-measured = Lo que dicen los golpes
inspection-measured-none = El tono, los unísonos y las clavijas se revisan solos cuando has tocado unas cuantas teclas en esta visita.
inspection-parts = Parte por parte
part-note = Nota
part-note-example = Qué encontraste y qué conviene hacer
part-photos = Fotos
part-photos-none = Aún no hay fotos
photo-take = Hacer una foto
photo-choose = Elegir fotos
photo-of = Qué muestra
photo-note = Nota
photo-delete = Eliminar foto
photo-delete-why = Se borra de todos tus dispositivos y no se puede recuperar.
photo-delete-yes = Eliminar foto
photo-keep = Conservarla
due-title = Les toca afinación
due-empty = Aún no le toca a nadie
due-empty-why = Los clientes aparecen aquí cuando llega el momento de volver a afinar sus pianos.
due-now = Les toca ahora
due-none-now = Nadie
due-soon = En los próximos dos meses
due-none-soon = Nadie
due-remind = Avisarme en este dispositivo
due-remind-why = A las 9 de la mañana del día en que le toca a un cliente, también con la app cerrada.
due-remind-refused = Open Piano Tuner no tiene permiso para mostrar notificaciones. Permítelas en los ajustes de tu dispositivo y vuelve a activar esto.
due-usual = Tiempo habitual entre afinaciones
due-usual-why = Un piano puede tener otro, que se pone en su propia página.
reminder-letter = Mensaje
reminder-no-ways = Aún no hay teléfono ni correo de este cliente
reminder-later = Avisarme más tarde
reminder-card = Abrir la página de este piano
activity-title = Actividad
activity-empty = Aún no hay nada
piano-settings-title = Ajustes del piano
piano-settings-this = Este piano
piano-settings-name = Nombre
piano-settings-kind = Tipo
piano-settings-lowest-plain = Cuerda lisa más grave
piano-settings-tuning = Afinación
piano-settings-methods = Métodos de afinación
piano-settings-plan = Plan de afinación
piano-settings-last-tuning = Qué usó el último afinador
piano-settings-strikes = Sus golpes
piano-settings-export = Exportar este piano
piano-settings-move = Mover golpes a otro piano
move-strikes-title = Mover golpes
move-strikes-empty = Nada que mover
move-strikes-stay = Son de este piano
move-strikes-to = Moverlos a
move-strikes-piano = Piano
move-strikes-move = Mover golpes
methods-title = Métodos de afinación
methods-drawing = Todas las curvas de afinación para elegir, con la elegida en trazo grueso
methods-curve = Curva de afinación
methods-curve-why = Dónde debe estar cada tecla. Todos los métodos leen los mismos golpes guardados, así que cambiar de método no altera ninguna medida ni necesita otro barrido.
methods-show-sweep = Mostrar este barrido
stiffness-title = Rigidez de las cuerdas
stiffness-keyboard = En todo el teclado
stiffness-string = De una cuerda
stiffness-fit = Ajuste
plan-pitch-raise = Subida de tono
plan-order = Orden de afinación
plan-temperament = Temperamento
steps-empty = Elige primero un orden de afinación, en el plan de afinación que está arriba en Afinar
pitch-raise-title = Subida de tono
pitch-raise-drawing = Adónde apuntaría cada subida de tono, con la que se usa en trazo grueso, sobre los objetivos
pitch-raise-why = Por qué pasarse del objetivo
pitch-raise-why-text = Cada cuerda que subes añade tensión a todo el piano, así que las que afinaste antes vuelven a bajar. Una subida de tono apunta un poco por encima del objetivo de cada cuerda, para que al bajar quede en su sitio.
pitch-raise-guess = Cómo estimar cuánto
pitch-raise-guess-why = Seis teclas por debajo es un punto de partida, no lo mejor demostrado: no conocemos ninguna prueba publicada que compare estas opciones. Elige otra si va mejor con tu forma de afinar. Por orden, vienen de una patente de CyberTuner de 1998, de los manuales de TuneLab, Verituner y Accu-Tuner, y de un modelo de Hinrichsen y Wick.
pitch-raise-limits = Límites
pitch-raise-limits-why = El límite vale para todas las cuerdas, diga lo que diga la estimación. Elige el más bajo con cuerdas viejas u oxidadas, que se rompen con más facilidad.
pitch-raise-most = Máximo por encima del objetivo
pitch-raise-most-usual = 20 cents en entorchadas, 35 en lisas
pitch-raise-most-careful = 10 cents en entorchadas, 20 en lisas
pitch-raise-kind = Tipo de piano
temperament-title = Temperamento
temperament-drawing = La curva de afinación de este piano en el temperamento en uso, sobre la misma curva en Igual
temperament-what = Qué cambia
temperament-what-text = Doce quintas puras no caben exactamente en siete octavas, así que algunos intervalos tienen que ceder. Igual lo reparte de manera uniforme. Los demás dejan más tranquilas las tonalidades sencillas y dan más tensión a las que tienen muchos sostenidos o bemoles.
temperament-years = Más o menos del más suave al más marcado. Los años son los de la música a la que le va bien, no los de su creación, y son orientativos: los expertos no se ponen de acuerdo sobre qué se usaba y cuándo.
last-tuning-title = Última afinación
last-tuning-empty = Haz un barrido del piano antes de afinarlo
last-tuning-empty-why = Con 40 teclas leídas o más, la app puede saber cómo lo afinó probablemente el último afinador.
last-tuning-drawing = Cuánto se apartaba cada tecla de una afinación igual y estirada
last-tuning-likely = Qué probable es cada temperamento
settings-pianos = Pianos
settings-this-piano = Piano actual
settings-new-pianos = Pianos nuevos
settings-new-pianos-why = Con qué empieza un piano cuando lo añades. Los pianos que ya tienes conservan sus propios ajustes.
settings-curve = Curva de afinación
settings-temperament = Temperamento
settings-look = Pantalla
settings-theme = Tema
settings-theme-device = Según el dispositivo
settings-theme-light = Claro
settings-theme-dark = Oscuro
settings-language = Idioma
settings-key-names = Nombres de teclas
settings-news = Novedades
account-title = Cuenta
account-server = Dirección del servidor
account-server-example = tuning.example.com
account-sign-in = Iniciar sesión
account-sync = Sincronizar ahora
account-here = En este dispositivo
account-what-goes = Este dispositivo guarda lo que creas y lo que abres aquí, así que todo funciona sin conexión. Con una cuenta se guarda también en tu servidor, con los ajustes y las grabaciones, para tus otros dispositivos.
account-files = Sonidos y fotos
account-mobile-data = Enviar con datos móviles
account-sign-out = Cerrar sesión
account-sign-out-why = Tus pianos se quedan en este dispositivo.
advanced-detector = Nuevo detector de golpes
advanced-detector-why = Oye más golpes suaves y más teclas agudas que el anterior, y confunde menos un tarareo con un golpe. Desactívalo si no detecta teclas en tu piano.
advanced-test-piano-why = Añade un botón que toca golpes inventados, para probar la app sin un piano.
advanced-record = Grabar para entrenar
advanced-record-why = Graba tu piano tecla a tecla para enseñar al detector de golpes. Las grabaciones las envías tú.
advanced-version = Versión
news-title = Novedades
news-empty = Esta versión no se publicó de la forma habitual, así que nadie anotó qué hay de nuevo en ella.
recording-title = Grabaciones
recording-tuned = El piano ahora
recording-tuned-unknown = No lo sé
recording-tuned-before = Antes de afinar
recording-tuned-after = Recién afinado
recording-new = Sesión nueva
recording-export = Exportar grabaciones
recording-parts = Partes
recording-level = Con qué fuerza oye el micrófono el piano
recording-ready = Listo
recording-skip = Omitir
recording-pause = Pausa
test-piano-why = Los golpes inventados siguen el mismo camino que los del micrófono.
test-piano-key = Tecla
test-piano-strike = Tocar
test-piano-closer = Más cerca
test-piano-next = Siguiente
test-piano-tuned = Cómo está afinado
test-piano-strings = Cuerdas
test-piano-one = 1
test-piano-two = 2
test-piano-three = 3
test-piano-off = Se aparta
test-piano-spread = Apertura del unísono
test-piano-together = Dos teclas a la vez
test-piano-upper-off = La superior se aparta
test-piano-strike-check = Tocar la comprobación
test-piano-octave-from = Octava desde
test-piano-octave-width = Anchura de la octava
test-piano-strike-octave = Tocar la octava
test-piano-sounds = Sonidos que no son de un piano
test-piano-sounds-why = La app debería ignorarlos todos.
test-piano-hum = Tarareo
test-piano-whistle = Silbido
test-piano-knock = Golpe seco
test-piano-voice = Voz
test-piano-quiet = Parar todo el sonido
client-info-invoices = Facturas
client-info-no-invoices = Aún no hay facturas
client-info-new-invoice = Factura nueva
visit-invoice = Factura
visit-make-invoice = Crear una factura
earnings-title = Ingresos
earnings-empty = Aún no hay facturas
earnings-empty-why = Crea una desde una visita o aquí. Lo cobrado aparece mes a mes.
earnings-month = Este mes
earnings-owed-now = Sin pagar
earnings-chart = Lo cobrado cada mes
earnings-chart-why = Pulsa un mes para ver su informe.
earnings-invoices = Facturas
earnings-open = Sin pagar
earnings-drafts = Sin enviar
earnings-paid = Pagadas
earnings-all = Todas
earnings-search = Cliente o número
earnings-export = Exportar pagos
earnings-export-why = Una tabla con todos los pagos de este periodo, para una hoja de cálculo o para quien lleve tus impuestos.
earnings-remind = Avisarme de las facturas
earnings-remind-why = En este dispositivo, la mañana después del último día de pago y cuando una periódica esté lista.
earnings-remind-refused = Esta app no tiene permiso para avisarte. Activa sus notificaciones en los ajustes del dispositivo.
estimates-title = Presupuestos
estimate-new = Nuevo presupuesto
estimates-empty = Aún no hay presupuestos
estimates-empty-why = Di cuánto costaría un trabajo antes de hacerlo. Cuando tu cliente diga que sí, la factura sale con un toque.
estimates-none-open = Ningún presupuesto abierto
estimates-over = Terminados
estimate-send = Enviar
estimate-send-again = Enviar de nuevo
estimate-total = Total
estimate-until-title = Válido hasta
estimate-yes = El cliente dijo que sí
estimate-no = El cliente dijo que no
estimate-reopen = Quitar la respuesta
estimate-make-invoice = Crear la factura
estimate-note = Nota en el presupuesto
estimate-note-example = Qué incluye y qué podría añadirse
estimate-copy = Nuevo presupuesto como este
estimate-delete = Eliminar presupuesto
estimate-delete-yes = Eliminar presupuesto
visit-make-estimate = Crear un presupuesto
repeats-title = Facturas periódicas
repeat-new = Nueva factura periódica
repeats-empty = Aún no hay facturas periódicas
repeats-empty-why = Para trabajos que se repiten, como los pianos de una escuela cada mes. Cada factura te espera aquí en su día.
repeats-ready = Listas para enviar
repeats-ready-why = Pulsa una para crear su factura y envíala.
repeats-all = Todas
repeat-title = Factura periódica
repeat-total = Cada vez
repeat-why = Nada se envía solo. En su día, la factura te espera en Ingresos.
repeat-make = Crear la factura
repeat-make-early = Crear ya la próxima
repeat-skip = Saltar esta
repeat-go-on = Reanudarla
repeat-stop = Detenerla
repeat-when = Cuándo
repeat-how-often = Con qué frecuencia
repeat-next-title = La próxima
repeat-until = Último día
repeat-no-end = Sin final
repeat-made = Creadas hasta ahora
repeat-delete = Eliminar factura periódica
repeat-delete-why = Las facturas creadas a partir de ella se quedan.
repeat-delete-yes = Eliminar factura periódica
payplan-heading = Plan de pagos
payplan-at-once = De inmediato
payplan-why = Cada pago tiene su día, y te avisamos cuando uno se retrasa.
payplan-parts = Pagos
payplan-parts-why = Pulsa uno para cambiarlo. El último es siempre lo que queda.
payplan-estimate-why = En un presupuesto los días se cuentan desde que tu cliente dice que sí. Se ajustan al día en que creas la factura.
payplan-over = Los pagos suman más que el total.
payplan-add = Añadir un pago
payplan-how-much = Cuánto
payplan-share = Parte del total
payplan-rest-why = El último pago es lo que dejan los demás.
payplan-remove = Quitar este pago
report-title = Informe
report-period-title = Periodo
report-taken = Cobrado
report-ways = Cómo pagaron los clientes
report-items = Lo que facturaste
report-nothing = No entró nada
invoice-nameless = Aún faltan tu nombre y tu dirección.
invoice-nameless-button = Añadirlos
invoice-changed = Ha cambiado desde que la enviaste. Envíala de nuevo.
invoice-work = Trabajo
invoice-no-lines = Aún no hay nada en ella
invoice-payments = Pagos
invoice-paid-why = Pulsa un pago para corregirlo o para devolver dinero.
invoice-details = Detalles
invoice-page-title = Como la recibe tu cliente
invoice-client = Cliente
invoice-number-title = Número
invoice-on = Fecha
invoice-due-title = Vence el
invoice-no-day = Sin fecha
invoice-note-title = Nota en la factura
invoice-note-example = Gracias. Hasta el año que viene.
invoice-copy = Factura nueva como esta
invoice-cancel = Anular factura
invoice-cancel-why = Ya nadie debe nada por ella. Sigue en tu lista con su número y sus pagos.
invoice-cancel-yes = Anular factura
invoice-restore = Sí que cuenta
invoice-delete = Eliminar factura
invoice-delete-why = Se borra de todos tus dispositivos y no se puede recuperar.
invoice-delete-yes = Eliminar factura
invoice-keep = Conservarla
items-search = Buscar
items-own = Otra cosa
items-off = Descuento
line-comes-to = Son
line-text = Concepto
line-text-example = Afinación de piano
line-each = Precio
line-count = Cuántos
line-amount = Importe
line-off-kind = Descontar
line-off = Descuento
line-taxed = Con impuesto
line-keep = Añadir a tus precios
line-remove = Quitarlo
nudge-title = Pedir el pago
nudge-share = Enviarlo con la factura
pay-title = Cobrar
pay-what = Por qué trabajo
pay-open-invoices = O por una de estas
pay-total = A pagar
pay-now = Paga ahora
pay-tip = Propina
pay-way = Forma de pago
pay-note = Nota, como el número del cheque
pay-given = Efectivo que te dieron
pay-code = Código que abre Venmo con el importe puesto
pay-code-how = Tu cliente apunta aquí con la cámara de su teléfono. Venmo se abre con el importe puesto.
pay-venmo-why = Esta app no puede ver tu cuenta de Venmo. Comprueba allí que el dinero ha llegado antes de marcarlo como pagado.
pay-send-link = Enviar un enlace
pay-undo = Deshacer
pay-receipt = Enviar recibo
pay-close = Listo
payment-fee = Comisión
payment-fee-why = Lo que se quedó Venmo o tu lector de tarjetas, para tus informes.
payment-remove = Quitar este pago
payment-remove-why = Quita uno que nunca llegó, como un cheque sin fondos. La factura vuelve a estar sin pagar.
refund-title = Devolver dinero
refund-way = Devuelto por
refund-why = Esto solo lo anota. Devuelve el dinero tú, en mano o en la app por la que llegó.
refund-note = Por qué
refund-note-example = La cuerda se rompió otra vez
prices-title = Tus precios
prices-why = Con un toque pasan a una factura.
paying-title = Cómo cobras
shop-title = Tu negocio
shop-no-prices = Aún no hay precios
shop-add-price = Añadir un precio
shop-currency = Moneda
shop-you = En tus facturas
shop-you-why = Esto aparece arriba en cada factura.
shop-name = Nombre
shop-address = Dirección
shop-phone = Teléfono
shop-email = Correo
shop-venmo-title = Venmo
shop-venmo = Tu nombre en Venmo
shop-venmo-example = @your-piano-service
shop-venmo-why = Tus facturas llevan un código y un enlace que abren Venmo con el importe puesto. Venmo se queda una comisión de los pagos por trabajo.
shop-venmo-wrong = Los nombres de Venmo solo llevan letras, cifras, guiones y guiones bajos.
shop-venmo-business = Es un perfil de negocio
shop-venmo-business-why = Venmo acepta pagos por trabajo en un perfil de negocio. En uno personal, tu cliente tiene que marcarlo como compra, así que tus facturas se lo piden.
shop-venmo-try = Comprobar que abre tu perfil
shop-tips-title = Propinas
shop-tips = Ofrecer
shop-tips-why = Aparecen cuando cobras. Se calculan antes de impuestos y no forman parte de la factura.
shop-paying = En tus facturas
shop-terms = Plazo de pago
shop-how-to-pay = Otras formas de pagar
shop-how-to-pay-example = Por transferencia, o en efectivo en la visita
shop-how-to-pay-why = Aparece en cada factura con tus palabras.
shop-tax = Impuesto
shop-tax-why = Déjalo en 0 si no cobras impuestos. Se suma a tus precios, y un cambio vale para las facturas nuevas.
shop-tax-rate = Porcentaje
shop-percent = %
shop-tax-name = Cómo se llama
shop-tax-name-example = IVA
shop-tax-number = Tu número fiscal
price-title = Precio
price-usual = Esto es lo que cuesta una afinación
price-usual-why = La factura de una afinación empieza con este precio.
price-remove = Quitar este precio
address-lists-title = Sugerencias de direcciones
address-lists-why = Elige los estados donde trabajas. Sus direcciones se guardan en este dispositivo, así que las sugerencias funcionan sin conexión y nadie ve lo que escribes. Toca un estado otra vez para quitarlo.
address-lists-sources = Datos públicos de Overture Maps, la National Address Database y OpenAddresses. Pueden faltar casas nuevas.
past-title = Añadir visitas anteriores
past-why = ¿Tienes una lista de trabajos anteriores, en una hoja de cálculo o en tus notas? Cópiala con sus encabezados y pégala aquí. Verás en qué se convierte antes de que se añada nada.
past-text = Tu lista
past-text-example = Fecha, Cliente, Importe, Notas
past-file = Abrir un archivo CSV
past-found = Lo que se añadirá
past-found-why = Cada importe cuenta como pagado en su día, con una factura que no se envía a nadie. Un cliente sin piano recibe uno, para que la visita tenga su sitio.
past-change = Cambiar la lista
past-trouble = No se puede añadir
past-before = Añadido desde una lista
past-before-why = Toca una para volver a quitarla.
past-undo = Quitarla
past-keep = Dejarla
sweep-first = Toca cada tecla una vez desde { KEY("A0") } hacia arriba, con firmeza, y déjala sonar unos 2 segundos.
sweep-first-after = Toca otra vez cada tecla desde { KEY("A0") } hacia arriba, ahora que el piano está afinado.
sweep-go-on = Sigue con { $key }.
sweep-pass-done = Esta pasada está completa.
sweep-strike = Toca { $key }.
sweep-skipped = { $key } omitida.
sweep-redo = Otra vez las teclas dudosas y las omitidas, desde { $key }.
sweep-next = { $said } Ahora { $key }.
sweep-done = Hecho en { $time }: { $keys }. Fija la curva y luego afina.
sweep-done-after = Hecho en { $time }: { $keys }. La pantalla Cliente muestra qué ha cambiado.
sweep-count-good =
    { $count ->
        [one] { $count } buena
       *[other] { $count } buenas
    }
sweep-count-weak =
    { $count ->
        [one] { $count } dudosa
       *[other] { $count } dudosas
    }
sweep-count-pitch-only = { $count } con solo el tono
sweep-count-skipped =
    { $count ->
        [one] { $count } omitida
       *[other] { $count } omitidas
    }
sweep-no-strike = No se ha oído un golpe claro. Toca { $key }.
sweep-waiting-for = esperando { $key }
sweep-other-key = Eso ha sonado como { $heard }, no como { $wanted }. Toca { $wanted }, o pulsa { $heard } en el teclado para ir a ella.
sweep-not-clear = No se ha oído con claridad. Toca { $key } otra vez.
sweep-not = No es { $key }
sweep-heard = se ha oído { $key }, certeza { $sure }
sweep-weak =
    { $count ->
        [one] { $key } sigue sin ser precisa tras { $count } golpe, así que queda como dudosa.
       *[other] { $key } sigue sin ser precisa tras { $count } golpes, así que queda como dudosa.
    }
sweep-pitch-only = { $key } leída, pero tiene muy pocos parciales para medir su rigidez.
sweep-read = { $key } leída.
sweep-again-partials = Toca { $key } otra vez: se han oído muy pocos parciales.
sweep-again-loose = Toca { $key } otra vez: sus golpes aún no coinciden lo suficiente.
sweep-locked = Curva fijada con { $keys }. Los objetivos de Afinar salen ahora de ella.
sweep-unlocked = Curva liberada. Los objetivos siguen los golpes que haya hasta ahora.
sweep-state-ring = Déjala sonar
sweep-state-again = Una vez más
sweep-state-all = Todas leídas
sweep-state-listen = Pulsa Escuchar y luego tócala
sweep-state-waiting = Esperando un golpe
sweep-stiffness = { $cents } ± { $give } cents
sweep-fit =
    { $quality ->
        [good] { $key }, buena
        [weak] { $key }, dudosa
        [pitch-only] { $key }, solo el tono
       *[again] { $key }, otra vez
    }
sweep-measured-none = Aún no hay nada medido
sweep-measured = Medidas de { $strings }
sweep-curve-locked = Fijada el { $date }
sweep-curve-settled = Estable
sweep-curve-settling-by = Ajustándose, último cambio { $cents } cents
sweep-curve-settling = Ajustándose
sweep-curve-typical = La de un piano típico hasta que se lean teclas
sweep-lock-state = Fijada con { $keys }
sweep-lock-state-none = Sin fijar
tune-sweep-why = No hay dos pianos con las mismas cuerdas. La app mide primero las del tuyo y con ellas calcula dónde va cada tecla. Son unos cuatro minutos.
tune-sweep-why-some = Ya hay medidas de { $keys }. Sigue hasta que la curva esté estable y fíjala: los objetivos de aquí saldrán de ella.
tune-sweep-start = Empezar el barrido
tune-sweep-go-on = Seguir con el barrido
tune-ready = Listo
tune-ready-why = pulsa Escuchar para empezar
tune-ready-why-test = pulsa Escuchar o usa el piano de prueba
tune-listening = Escuchando
tune-listening-why = toca una tecla y déjala sonar
tune-listening-for = Escuchando { $key }
tune-listening-for-why = cada golpe se lee como esta tecla
tune-measuring = Midiendo
tune-measuring-ring = déjala sonar
tune-measuring-rest = escuchando el resto del sonido
tune-measuring-unsure = podría ser { $key }, esperando el sonido completo
tune-again = Toca otra vez
tune-ignored = Ignorado
tune-settled = Estable
tune-settled-first = primera lectura, certeza { $sure }, { $give }
tune-settled-first-only = primera lectura, certeza { $sure }
tune-settled-full = sonido completo { $ring }, certeza { $sure }, { $give }
tune-settled-full-only = sonido completo { $ring }, certeza { $sure }
tune-strings-apart = Unísono abierto
tune-strings-apart-why = { $cents } cents, afina primero el unísono
tune-following = Siguiendo { $key }
tune-following-live = el número se mueve con la clavija
tune-following-wait = tócala, o gira la clavija mientras suena
tune-following-strike = último golpe { $cents } { $give }, leído en { $seconds } s
slow-times = { $key } llevó { $times }× más de lo normal la última vez
slow-goes =
    { $times ->
        [one] la última vez volviste a { $key } una vez
       *[other] la última vez volviste a { $key } { $times } veces
    }
slow-left = la última vez { $key } quedó { $off }
tune-check-with = Comprobar con { $key }
tune-checking = Comprobando
tune-checking-why = { $lower } con { $upper }, déjalas sonar
tune-checked =
    { $verdict ->
        [right] Bien con { $key }
        [fast] Rápido con { $key }
        [slow] Lento con { $key }
        [none] Sin batidos con { $key }
       *[short] Demasiado corto
    }
tune-checked-why = la { interval-inside } bate { $heard }, lo esperado es { $expected }
tune-checked-slow = la { interval-inside } apenas bate, y apenas se esperaban batidos
tune-checked-again = toca otra vez las dos, con la misma fuerza, y déjalas sonar
tune-probably = Probablemente { $key }, { $sure } % de certeza. Tócala otra vez.
tune-pitch-moved = El tono se ha movido { $cents } cents desde el último golpe. Toca { $key } otra vez.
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
tune-cents = cents
tune-cents-apart = cents, unísono abierto
tune-cents-moving = cents, aún se mueve
unison-listening = escuchando
unison-clean = limpio
unison-beating = bate { $rate }
unison-beating-slowly = bate despacio
unison-beating-plain = bate
unison-open = { $open } de { $all } cuerdas
target-equal = igual
target-from-equal = { $cents } del igual
trace-steady = quieto
trace-rising = sube { $cents } cents por segundo
trace-falling = baja { $cents } cents por segundo
tune-any-key = Cualquier tecla
tune-only-key = Solo { $key }
tune-picked = Elegida { $key }
tune-no-keys = Aún no hay teclas
tune-keys-summary = { $count } de 88 teclas, { $good } en su tono
graph-curve = { $keys }, { $key } { $cents }
graph-key = { $key }, { $hertz } Hz
graph-time = { $total }, { $keys }
graph-spectrum = parciales de { $key }, los amarillos no encajan
graph-spectrum-expected = dónde van los parciales de { $key }
graph-partials = { $key }, encajan { $fit } de { $of }, { $hertz } Hz, rigidez { $stiffness } cents
graph-stiffness = { $strings }, a trazos la curva, de { $low } a { $high } cents
graph-stiffness-typical = un piano típico
graph-sound = { $hertz } Hz, { $peak }
graph-sound-peak = pico { $level } dB
graph-sound-silent = silencio
graph-filtered = parcial { $partial } de { $key }, { $hertz } Hz
graph-filtered-around = alrededor de { $hertz } Hz
graph-rises = ahora { $now }, umbral { $bar }
graph-decisions = certeza { $sure }
strike-detail = { $time }, { $unison }
strike-partial = { $partial }.º
strike-before = Antes
strike-after = Después
decision-ignored = Sonido ignorado
decision-unsure = ¿{ $key }?
decision-unsure-why = certeza { $sure }, esperando un segundo golpe
decision-again = { $key } otra vez
decision-again-why = mismo golpe, se mantiene la primera lectura
decision-taken = { $key } aceptada
decision-taken-both = { $key } aceptada, los dos golpes
decision-taken-why = certeza { $sure }, { $partials }
decision-weighed = { $why }. Necesitaba { $needed } %
decision-weighed-others = { $why }. Necesitaba { $needed } %, también { $others }
decision-other = { $key } { $share } %
banner-table =
    { $table ->
        [none] Los objetivos salen del temperamento igual sin estiramiento, no de las cuerdas de este piano.
        [light] Los objetivos salen de la tabla de estiramiento ligero, no de las cuerdas de este piano.
       *[medium] Los objetivos salen de la tabla de estiramiento medio, no de las cuerdas de este piano.
    }
banner-table-button = Usar su curva
banner-raise-needs-sweep = La subida de tono necesita una pasada previa de esta visita. Haz primero el barrido del piano.
banner-raise = Subida de tono: el cero de { $key } está { $over } de su objetivo. Estaba { $before }.
banner-raise-most = Subida de tono: el cero de { $key } está { $over } de su objetivo, el máximo permitido. Estaba { $before }.
banner-raise-none = Subida de tono: el cero de { $key } es su objetivo. Estaba { $before }.
banner-raise-none-most = Subida de tono: el cero de { $key } es su objetivo, el máximo permitido. Estaba { $before }.
banner-plan-button = Plan
banner-lock = La curva de afinación no está fijada. Fíjala en Barrido para que los objetivos salgan de las cuerdas que has medido.
banner-sweep = La curva de afinación no está fijada. Haz primero el barrido del piano para que los objetivos salgan de sus propias cuerdas.
banner-sweep-button = Barrido
