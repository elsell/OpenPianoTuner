### Between a piano's owner and the technician who tunes it: what the owner sees, and how the two connect.

# What an owner's piano is called until their technician shares it. It is saved as it is here.
own-piano = Mi piano
# $tuner (Text) - Ruth Hale Piano Service
own-looked-after = Lo cuida { $tuner }
# In place of the name of someone who hasn't given one.
own-tuner = Tu afinador
# One sentence on how the piano is, the largest words on the screen.
# $how (one of good, drifted, off, due, unknown) - how it is
own-state =
    { $how ->
        [good] Tu piano está afinado
        [drifted] Tu piano se ha movido un poco
        [off] Tu piano está desafinado
        [due] A tu piano le toca una afinación
       *[unknown] ¿Cómo está tu piano?
    }
own-state-unknown = Comprueba nueve teclas para saberlo.
own-state-apart = Comprueba nueve teclas para saberlo, o conéctate con tu afinador para ver su historial.
# $date (Date) - the last tuning
own-state-tuned = Afinado el { $date }
# $day (Day) - when the owner checked it
# $near (Count) - keys in tune
# $of (Count) - keys checked
own-state-checked =
    { $near ->
        [one] El { $day }, { $near } de { $of } teclas estaba afinada.
       *[other] El { $day }, { $near } de { $of } teclas estaban afinadas.
    }
# How long ago something was, under its day.
# $unit (one of today, yesterday, days, months, years) - which
# $n (Count) - how many
own-ago =
    { $unit ->
        [today] hoy
        [yesterday] ayer
        [days] { $n ->
            [one] hace { $n } día
           *[other] hace { $n } días
        }
        [months] { $n ->
            [one] hace { $n } mes
           *[other] hace { $n } meses
        }
       *[years] { $n ->
            [one] hace { $n } año
           *[other] hace { $n } años
        }
    }
# Under the day of the next visit, when the technician set that day.
own-next-agreed = el día que acordasteis
own-next-none = Sin fecha
# On the large buttons.
own-check-detail = Nueve teclas, dos minutos
# $day (Day) - the last check
own-check-last = La última, el { $day }
own-ask-detail = Afinación, reparación o una pregunta
own-hear-detail = Antes y después de afinar
# $date (Date) - when
own-visit-tuned = Afinado el { $date }
# $date (Date) - when
own-visit-checked = Tu autorrevisión del { $date }
own-check-badge = Revisión
# $near (Count) - keys in tune
# $of (Count) - keys checked
own-check-line =
    { $near ->
        [one] { $near } de { $of } teclas afinada
       *[other] { $near } de { $of } teclas afinadas
    }
# $tuner (Text) - Ruth Hale Piano Service
own-check-sent = { $tuner } ya tiene esta autorrevisión.
# $tuner (Text) - Ruth Hale Piano Service
own-check-waiting = Esta autorrevisión le llega sola a { $tuner }.
own-check-kept = Esta autorrevisión se queda en este dispositivo. Conéctate con tu afinador para compartirla.
# $tuner (Text) - Ruth Hale Piano Service
own-sending = Enviando a { $tuner }.
# $tuner (Text) - Ruth Hale Piano Service
own-waiting = Sin conexión. Lo que has enviado le llegará a { $tuner } en cuanto la haya.
# $tuner (Text) - Ruth Hale Piano Service
own-sign-in = Vuelve a iniciar sesión para seguir en contacto con { $tuner }. Todo lo que hay en este dispositivo está a salvo.
# Under the button that pays with Venmo.
# $profile (one of business, personal) - the technician's profile there. Venmo wants a payment for work to a personal one to be marked
own-venmo-why =
    { $profile ->
        [business] Venmo se abre con el importe puesto. Tu afinador marca la factura como pagada.
       *[personal] Venmo se abre con el importe puesto. Márcalo allí como compra, por favor. Tu afinador marca la factura como pagada.
    }
# $kind (one of tuning, repair, question) - what it is about
wish-kind =
    { $kind ->
        [tuning] Una afinación
        [repair] Una reparación
       *[question] Una pregunta
    }
# $day (Day) - when it was asked
wish-asked = Pedido el { $day }
wish-waiting = En espera
wish-sent = Enviado
wish-seen = Visto
# $day (Day) - when the technician comes
wish-planned = { $day }
join-none = Sin conectar
join-paste = Pega la invitación que te ha enviado tu afinador.
join-no-invitation = Eso no es una invitación. Copia el enlace entero y pégalo aquí.
# $tuner (Text) - Ruth Hale Piano Service
# $server (Text) - tuner.example.com, where their app keeps things
join-from = De { $tuner }, en { $server }.
join-connecting = Conectando.
join-refused = Esta invitación no funciona. Pide otra a tu afinador.
# $tuner (Text) - Ruth Hale Piano Service
join-waiting-for-pages = Conectado. La app de { $tuner } enviará el historial de tu piano la próxima vez que se abra.
# $tuner (Text) - Ruth Hale Piano Service
join-connected = Ves lo que { $tuner } comparte contigo.
# $tuner (Text) - Ruth Hale Piano Service
join-ended = { $tuner } ha dejado de compartir. Lo que ya había aquí se queda en este dispositivo.
share-none = Sin compartir
share-invited = Invitación enviada
share-connected = Conectado
# $client (Text) - Ruth Hale
share-status-none = Invita a { $client } a ver sus pianos en OpenTuner. Así sus autorrevisiones te llegan solas.
# $client (Text) - Ruth Hale
share-status-no-account = { $client } podrá ver sus pianos en OpenTuner cuando hayas iniciado sesión en un servidor.
share-status-no-portal = Tu servidor aún no puede compartir pianos.
share-status-connecting = Para esto hace falta conexión con tu servidor.
# $client (Text) - Ruth Hale
# $day (Day) - when they were invited
share-status-invited = Invitaste a { $client } el { $day }. Todavía no se ha conectado.
# $client (Text) - Ruth Hale
# $day (Day) - since when
share-status-connected = { $client } tiene conexión contigo desde el { $day }.
# $client (Text) - Ruth Hale
share-status-left = { $client } se ha desconectado. Puedes volver a enviarle una invitación.
share-status-ending = El servidor lo sabrá en cuanto haya conexión.
share-text = Enviar la invitación por mensaje
share-email = Enviar la invitación por correo
share-subject = Tu piano en OpenTuner
# The message with an invitation. The link stands on a line of its own under it.
# $client (Text) - Ruth Hale
# $link (Text) - https://…
share-letter = Hola, { $client }: ya puedes ver las afinaciones, fotos y facturas de tu piano en la app OpenTuner, y comprobar cómo está entre una visita y otra. Abre la app, di que tienes un piano, pulsa Conectar y pega este enlace: { $link }
# $client (Text) - Ruth Hale
share-took-up = { $client } ya tiene conexión y ve sus pianos.
# $client (Text) - Ruth Hale
# $piano (Text) - Hall upright
letter-check = { $client } ha enviado una autorrevisión de { $piano }.
# $client (Text) - Ruth Hale
letter-wish = { $client } pide una visita.
letter-check-title = Envió una autorrevisión
# $day (Day) - when it was asked
# $piano (Text) - Hall upright
letter-asked = { $piano }, { $day }
# $day (Date) - the day the owner would like
letter-day-wanted = Le gustaría el { $day }.
letter-day-any = Le viene bien cualquier día.
letter-new = Nuevo
# The start of the answer to them, by text or email.
# $client (Text) - Ruth Hale
letter-reply = Hola, { $client }: gracias por tu mensaje sobre tu piano.
# $client (Text) - Ruth Hale
# $day (Date) - the day of the visit
letter-reply-day = Hola, { $client }: gracias por tu mensaje sobre tu piano. Iré el { $day }.
