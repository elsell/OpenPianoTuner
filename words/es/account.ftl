### Signing in, and keeping devices in step.

account-signed-in = Sesión iniciada
account-not-signed-in = Sin iniciar sesión
account-again = Vuelve a iniciar sesión
account-again-why = La sesión ha caducado. Tus pianos están a salvo en este dispositivo. Vuelve a iniciar sesión para seguir sincronizándolos.
account-failed = No se ha podido iniciar sesión. Inténtalo otra vez.
account-can = Todo funciona sin una cuenta. Inicia sesión para tener tus pianos también en tus otros dispositivos.
account-needs-server = Todo funciona sin una cuenta. Para tener tus pianos también en tus otros dispositivos, escribe la dirección de un servidor de Open Piano Tuner e inicia sesión en él.

# $count (Count) - changes made here
sync-waiting-connection =
    { $count ->
        [one] { $count } cambio a la espera de conexión.
       *[other] { $count } cambios a la espera de conexión.
    }
# $count (Count) - changes made here
sync-waiting =
    { $count ->
        [one] { $count } cambio por enviar.
       *[other] { $count } cambios por enviar.
    }
sync-fetching = Descargando lo que hay en tus otros dispositivos.
sync-offline = Sin conexión con el servidor.
# When the devices were last in step.
# $when (one of now, minutes, hours, day) - how long ago
# $count (Count) - how many minutes or hours
# $day (Day) - the day, when it was longer ago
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
# $when (one of now, minutes, hours, day) - how long ago
# $count (Count) - how many minutes or hours
# $day (Day) - the day, when it was longer ago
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
# $when (one of now, minutes, hours, day) - how long ago
# $count (Count) - how many minutes or hours
# $day (Day) - the day, when it was longer ago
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
# $count (Count) - changes it refused
sync-refused =
    { $count ->
        [one] El servidor no acepta { $count } cambio. Está a salvo en este dispositivo.
       *[other] El servidor no acepta { $count } cambios. Están a salvo en este dispositivo.
    }

## Sounds and photos on the server, on the account page

files-all = Todos están en el servidor.
# $count (Count) - sounds and photos still to be sent
files-sending = { $count ->
    [one] Enviando { $count } al servidor.
   *[other] Enviando { $count } al servidor.
}
# $count (Count) - sounds and photos still to be sent
files-wait = { $count ->
    [one] { $count } por enviar.
   *[other] { $count } por enviar.
}
# $count (Count) - sounds and photos still to be sent
files-wait-for-wifi = { $count ->
    [one] { $count } a la espera de wifi.
   *[other] { $count } a la espera de wifi.
}
# $count (Count) - sounds and photos still to be sent
files-full = { $count ->
    [one] En tu servidor no queda espacio para { $count } de ellos. Está a salvo en este dispositivo.
   *[other] En tu servidor no queda espacio para { $count } de ellos. Están a salvo en este dispositivo.
}
files-not-kept = Este servidor aún no guarda sonidos ni fotos. Están a salvo en este dispositivo.
# $count (Count) - sounds and photos the server refused
files-refused = { $count ->
    [one] El servidor no acepta { $count } de ellos. Está a salvo en este dispositivo.
   *[other] El servidor no acepta { $count } de ellos. Están a salvo en este dispositivo.
}

## When the sound of a strike should be played and isn't on this device

sound-elsewhere = Este sonido está en el dispositivo que lo oyó.
sound-not-sent-yet = Este sonido aún no está en el servidor. Está en el dispositivo que lo oyó.
sound-no-connection = No hay conexión para descargar este sonido.
