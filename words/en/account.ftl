### Signing in, and keeping devices in step.

account-signed-in = Signed in
account-not-signed-in = Not signed in
account-again = Sign in again
account-again-why = The sign-in ran out. Your pianos are safe on this device. Sign in again to keep them in step.
account-failed = The sign-in didn't work. Try it once more.
account-can = Everything works without an account. Sign in to keep your pianos in step on your other devices.
account-needs-server = Everything works without an account. To keep your pianos in step on your other devices, type the address of an Open Piano Tuner server and sign in there.

# $count (Count) - changes made here
sync-waiting-connection = { $count ->
    [one] { $count } change waiting for a connection.
   *[other] { $count } changes waiting for a connection.
}
# $count (Count) - changes made here
sync-waiting = { $count ->
    [one] { $count } change waiting to be sent.
   *[other] { $count } changes waiting to be sent.
}
sync-fetching = Fetching what your other devices have.
sync-offline = No connection to the server.
# When the devices were last in step.
# $when (one of now, minutes, hours, day) - how long ago
# $count (Count) - how many minutes or hours
# $day (Day) - the day, when it was longer ago
sync-offline-since = { $when ->
    [now] No connection to the server. Last in step just now.
    [minutes] { $count ->
        [one] No connection to the server. Last in step { $count } minute ago.
       *[other] No connection to the server. Last in step { $count } minutes ago.
    }
    [hours] { $count ->
        [one] No connection to the server. Last in step { $count } hour ago.
       *[other] No connection to the server. Last in step { $count } hours ago.
    }
   *[day] No connection to the server. Last in step on { $day }.
}
sync-arrived = Changes from another device show up when you stop listening.
sync-connecting = Connecting.
# $when (one of now, minutes, hours, day) - how long ago
# $count (Count) - how many minutes or hours
# $day (Day) - the day, when it was longer ago
sync-in-step = { $when ->
    [now] In step, just now.
    [minutes] { $count ->
        [one] In step, { $count } minute ago.
       *[other] In step, { $count } minutes ago.
    }
    [hours] { $count ->
        [one] In step, { $count } hour ago.
       *[other] In step, { $count } hours ago.
    }
   *[day] In step, on { $day }.
}
# $when (one of now, minutes, hours, day) - how long ago
# $count (Count) - how many minutes or hours
# $day (Day) - the day, when it was longer ago
sync-in-step-behind = { $when ->
    [now] In step, just now, but for changes from a newer version of the app. Update this one to see them.
    [minutes] { $count ->
        [one] In step, { $count } minute ago, but for changes from a newer version of the app. Update this one to see them.
       *[other] In step, { $count } minutes ago, but for changes from a newer version of the app. Update this one to see them.
    }
    [hours] { $count ->
        [one] In step, { $count } hour ago, but for changes from a newer version of the app. Update this one to see them.
       *[other] In step, { $count } hours ago, but for changes from a newer version of the app. Update this one to see them.
    }
   *[day] In step, on { $day }, but for changes from a newer version of the app. Update this one to see them.
}
# $count (Count) - changes it refused
sync-refused = { $count ->
    [one] The server doesn't take { $count } change. They are safe on this device.
   *[other] The server doesn't take { $count } changes. They are safe on this device.
}

## Sounds and photos on the server, on the account page

files-all = All of them are on the server.
# $count (Count) - sounds and photos still to be sent
files-sending = { $count ->
    [one] Sending { $count } to the server.
   *[other] Sending { $count } to the server.
}
# $count (Count) - sounds and photos still to be sent
files-wait = { $count ->
    [one] { $count } waiting to be sent.
   *[other] { $count } waiting to be sent.
}
# $count (Count) - sounds and photos still to be sent
files-wait-for-wifi = { $count ->
    [one] { $count } waiting for Wi-Fi.
   *[other] { $count } waiting for Wi-Fi.
}
# $count (Count) - sounds and photos still to be sent
files-full = { $count ->
    [one] Your server has no room left for { $count } of them. It is safe on this device.
   *[other] Your server has no room left for { $count } of them. They are safe on this device.
}
files-not-kept = This server doesn't keep sounds and photos yet. They are safe on this device.
# $count (Count) - sounds and photos the server refused
files-refused = { $count ->
    [one] The server doesn't take { $count } of them. It is safe on this device.
   *[other] The server doesn't take { $count } of them. They are safe on this device.
}

## When the sound of a strike should be played and isn't on this device

sound-elsewhere = This sound is on the device that heard it.
sound-not-sent-yet = This sound isn't on the server yet. It is on the device that heard it.
sound-no-connection = There is no connection to fetch this sound.
