### Every fixed text of the screens in design/screens/, screen by screen. A screen names a text by what stands before the "=".
### Texts about a drawing are read out by a screen reader instead of the picture.

## The tabs, which are also those screens' names. Keep them to one short word if you can. Clients, Pianos and Earnings are tabs too.

tab-today = Hoy
tab-sweep = Barrido
tab-tune = Afinar
tab-check = Comprobar
tab-octave = Octava
tab-client = Cliente

# The way out of the tuning, on an arrow back. It leads to the visit that the tuning is part of.
tuning-leave = Salir de la afinación

## Today

# Goes back to the piano that is being tuned.
today-go-on = Seguir afinando
# The visit's page, which holds these.
today-visit = Notas, fotos y factura
# Above the pianos used last. A tap on one starts a visit there.
today-start = Empezar a afinar
today-all-due = Todos a los que les toca
# Above the invoices that aren't paid yet.
today-unpaid = Pendiente de cobro
# Above what was done last.
today-lately = Lo último
today-all-activity = Todo lo que has hecho

## On several screens

shared-test-piano = Piano de prueba
shared-settings = Ajustes
shared-tuning-plan = Plan de afinación
shared-key-down = Tecla anterior
shared-key-up = Tecla siguiente
# Puts a message away.
shared-ok = OK
# Shows where a sound that was left out belongs.
shared-check = Revisar
shared-done = Hecho
# Puts every choice on the screen back to what the app starts with.
shared-usual-settings = Ajustes habituales
# Leads to what most people never have to change.
shared-advanced = Avanzado
shared-grand = De cola
shared-upright = Vertical
# The pitch of the A above middle C. Its number stands beside it.
shared-a4 = { KEY("A4") }
shared-hertz = Hz

## Sweep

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

## Tune

# Stands in place of the note until the piano was swept or its curve is locked.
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
# How long the note rang.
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

## Check: two keys struck together

check-upper = Tecla superior
check-upper-drawing = Las dos teclas de esta comprobación. Pulsa una tecla para que sea la superior, o desliza hasta la que quieras
check-interval-title = Intervalo
check-interval-detail = Toca las dos teclas a la vez
check-expected = Esperado
check-heard = Oído
# How sure the app is of what it heard.
check-sure = Certeza
check-beating-drawing = El parcial común de las dos teclas batiendo
check-gauge-drawing = Batidos oídos frente a los esperados
check-visit = Comprobaciones
check-visit-detail = Oído frente a esperado
check-visit-drawing = Todas las comprobaciones de esta visita
check-saved = Comprobaciones guardadas
check-saved-why = Todas las comprobaciones se guardan. Pulsa una para oírla.
check-saved-empty = Aún no hay comprobaciones. Toca dos teclas a la vez aquí o en Afinar.

## Octave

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

## Client: what a tuning did, for the piano's owner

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

## Self-check: the owner strikes nine keys on their own

self-check-stop = Parar
self-check-drawing = Dónde está la tecla en el piano
self-check-skip = Omitir esta tecla
self-check-results = Resultados
self-check-results-empty = Sin resultados
self-check-send = Enviar a tu afinador
self-check-send-why = Crea un archivo con los resultados y el sonido de cada tecla, para enviarlo por correo o en un chat.

## Pianos

pianos-title = Pianos
pianos-new = Piano nuevo
pianos-new-visit = Empezar otra visita
pianos-new-visit-why = El antes y el después empiezan de nuevo. La curva de afinación se mantiene.
pianos-start-visit = Empezar la visita
pianos-keep-visit = Seguir en esta visita
# Drops the new visit, which has nothing in it yet, and goes back to the one before.
pianos-go-on = Seguir con la última visita
pianos-visit = Esta visita
pianos-settings = Ajustes del piano
pianos-find = Buscar
pianos-find-example = Piano o cliente
# Opens a file that a client sent.
pianos-self-check = Abrir la autorrevisión de un cliente
pianos-open = Abrir otro piano
pianos-empty = Aún no hay otros pianos
pianos-not-found = No hay ningún piano con ese nombre

## New piano

new-piano-title = Piano nuevo
new-piano-plain = La cuerda más grave de alambre liso, justo por encima de las entorchadas en cobre. Si no lo sabes, la app la encuentra al hacer el barrido del piano.
new-piano-name = Nombre
new-piano-name-example = Cliente, sala, modelo
new-piano-client = Cliente
new-piano-add = Añadir piano

## Clients

clients-title = Clientes
clients-new = Cliente nuevo
clients-empty = Aún no hay clientes
clients-empty-why = Añade uno con el signo más. Sus pianos, visitas y notas quedarán juntos aquí.
clients-find = Buscar
clients-find-example = Nombre, dirección o piano
clients-not-found = No hay nadie con ese nombre

## One client

client-info-edit = Editar
client-info-no-ways = Aún sin teléfono, correo ni dirección
client-info-pianos = Pianos
client-info-no-pianos = Aún no hay pianos
client-info-add-piano = Añadir un piano
client-info-visits = Visitas y notas
client-info-no-visits = Aún no hay visitas

## A client's details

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

## One piano, as the business knows it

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
# Stands where a day would, when the months above decide.
card-next-by-months = Según los meses
card-piano = Piano
card-maker = Marca y modelo
card-maker-example = Yamaha U1
card-serial = Número de serie
card-year = Año de construcción
card-place = Dónde está
card-place-example = Sala de estar

## One visit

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

## Due for a tuning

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

## Reminding a client

reminder-letter = Mensaje
reminder-no-ways = Aún no hay teléfono ni correo de este cliente
reminder-later = Avisarme más tarde
reminder-card = Abrir la página de este piano

## Activity

activity-title = Actividad
activity-empty = Aún no hay nada

## Piano settings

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

## Move strikes

move-strikes-title = Mover golpes
move-strikes-empty = Nada que mover
move-strikes-stay = Son de este piano
move-strikes-to = Moverlos a
move-strikes-piano = Piano
move-strikes-move = Mover golpes

## Tuning methods

methods-title = Métodos de afinación
methods-drawing = Todas las curvas de afinación para elegir, con la elegida en trazo grueso
methods-curve = Curva de afinación
methods-curve-why = Dónde debe estar cada tecla. Todos los métodos leen los mismos golpes guardados, así que cambiar de método no altera ninguna medida ni necesita otro barrido.
methods-show-sweep = Mostrar este barrido

## How stiffness is worked out

stiffness-title = Rigidez de las cuerdas
stiffness-keyboard = En todo el teclado
stiffness-string = De una cuerda
# How a line is laid through the readings.
stiffness-fit = Ajuste

## Tuning plan

plan-pitch-raise = Subida de tono
plan-order = Orden de afinación
plan-temperament = Temperamento
steps-empty = Elige primero un orden de afinación, en el plan de afinación que está arriba en Afinar

## Pitch raise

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

## Temperament

temperament-title = Temperamento
temperament-drawing = La curva de afinación de este piano en el temperamento en uso, sobre la misma curva en Igual
temperament-what = Qué cambia
temperament-what-text = Doce quintas puras no caben exactamente en siete octavas, así que algunos intervalos tienen que ceder. Igual lo reparte de manera uniforme. Los demás dejan más tranquilas las tonalidades sencillas y dan más tensión a las que tienen muchos sostenidos o bemoles.
temperament-years = Más o menos del más suave al más marcado. Los años son los de la música a la que le va bien, no los de su creación, y son orientativos: los expertos no se ponen de acuerdo sobre qué se usaba y cuándo.

## Last tuning

last-tuning-title = Última afinación
last-tuning-empty = Haz un barrido del piano antes de afinarlo
last-tuning-empty-why = Con 40 teclas leídas o más, la app puede saber cómo lo afinó probablemente el último afinador.
last-tuning-drawing = Cuánto se apartaba cada tecla de una afinación igual y estirada
last-tuning-likely = Qué probable es cada temperamento

## Settings

settings-pianos = Pianos
# The open piano. Its name stands beside it, and its own settings are behind it.
settings-this-piano = Piano actual
# What a piano starts with when it is added. Also the name of the screen with those settings.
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
# How the keys of the piano are called: C D E, or do re mi.
settings-key-names = Nombres de teclas
settings-news = Novedades

## Account

account-title = Cuenta
account-server = Dirección del servidor
account-server-example = tuning.example.com
account-sign-in = Iniciar sesión
account-sync = Sincronizar ahora
# Over how many pianos and strikes there are.
account-here = En este dispositivo
account-what-goes = Este dispositivo guarda lo que creas y lo que abres aquí, así que todo funciona sin conexión. Con una cuenta se guarda también en tu servidor, con los ajustes y las grabaciones, para tus otros dispositivos.
account-files = Sonidos y fotos
account-mobile-data = Enviar con datos móviles
account-sign-out = Cerrar sesión
account-sign-out-why = Tus pianos se quedan en este dispositivo.

## Advanced settings

advanced-detector = Nuevo detector de golpes
advanced-detector-why = Oye más golpes suaves y más teclas agudas que el anterior, y confunde menos un tarareo con un golpe. Desactívalo si no detecta teclas en tu piano.
advanced-test-piano-why = Añade un botón que toca golpes inventados, para probar la app sin un piano.
advanced-record = Grabar para entrenar
advanced-record-why = Graba tu piano tecla a tecla para enseñar al detector de golpes. Las grabaciones las envías tú.
advanced-version = Versión

## What's new

news-title = Novedades
news-empty = Esta versión no se publicó de la forma habitual, así que nadie anotó qué hay de nuevo en ella.

## Training recordings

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

## Test piano: strikes made up by the app, to try it without a piano

test-piano-why = Los golpes inventados siguen el mismo camino que los del micrófono.
test-piano-key = Tecla
test-piano-strike = Tocar
# Turns the pin a little, so that the key is nearer its target.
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

## The states whose addresses are suggested while one is typed

address-lists-title = Sugerencias de direcciones
address-lists-why = Elige los estados donde trabajas. Sus direcciones se guardan en este dispositivo, así que las sugerencias funcionan sin conexión y nadie ve lo que escribes. Toca un estado otra vez para quitarlo.
# The people who collect the addresses, as they call themselves.
address-lists-sources = Datos públicos de Overture Maps, la National Address Database y OpenAddresses. Pueden faltar casas nuevas.

## Adding a list of earlier visits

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
