### Between a piano's owner and the technician who tunes it: what the owner sees, and how the two connect.

## The owner's piano

# What an owner's piano is called until their technician shares it. It is saved as it is here.
own-piano = My piano
# $tuner (Text) - Ruth Hale Piano Service
own-looked-after = Looked after by { $tuner }
# In place of the name of someone who hasn't given one.
own-tuner = Your technician

# One sentence on how the piano is, the largest words on the screen.
# $how (one of good, drifted, off, due, unknown) - how it is
own-state = { $how ->
    [good] Your piano is in tune
    [drifted] Your piano has drifted a little
    [off] Your piano is out of tune
    [due] Your piano is due for a tuning
   *[unknown] How is your piano doing?
}
own-state-unknown = Check nine keys to find out.
own-state-apart = Check nine keys to find out, or connect to your technician to see its history.
# $date (Date) - the last tuning
own-state-tuned = Tuned { $date }
# $day (Day) - when the owner checked it
# $near (Count) - keys in tune
# $of (Count) - keys checked
own-state-checked = On { $day }, { $near } of { $of } keys were in tune.
# How long ago something was, under its day.
# $unit (one of today, yesterday, days, months, years) - which
# $n (Count) - how many
own-ago = { $unit ->
    [today] today
    [yesterday] yesterday
    [days] { $n ->
        [one] { $n } day ago
       *[other] { $n } days ago
    }
    [months] { $n ->
        [one] { $n } month ago
       *[other] { $n } months ago
    }
   *[years] { $n ->
        [one] { $n } year ago
       *[other] { $n } years ago
    }
}
# Under the day of the next visit, when the technician set that day.
own-next-agreed = the day you agreed on
own-next-none = Not planned
# On the large buttons.
own-check-detail = Nine keys, two minutes
# $day (Day) - the last check
own-check-last = Last on { $day }
own-ask-detail = Tuning, repair or a question
own-hear-detail = Before and after tuning

## The owner's visits

# $date (Date) - when
own-visit-tuned = Tuned { $date }
# $date (Date) - when
own-visit-checked = Your check, { $date }
own-check-badge = Check
# $near (Count) - keys in tune
# $of (Count) - keys checked
own-check-line = { $near } of { $of } keys in tune

## What goes to the technician by itself

# $tuner (Text) - Ruth Hale Piano Service
own-check-sent = { $tuner } has this check.
# $tuner (Text) - Ruth Hale Piano Service
own-check-waiting = This check goes to { $tuner } by itself.
own-check-kept = This check stays on this device. Connect to your technician to share it.
# $tuner (Text) - Ruth Hale Piano Service
own-sending = Sending to { $tuner }.
# $tuner (Text) - Ruth Hale Piano Service
own-waiting = No connection. What you sent goes to { $tuner } as soon as there is one.
# $tuner (Text) - Ruth Hale Piano Service
own-sign-in = Sign in again to stay in touch with { $tuner }. Everything on this device is safe.

## Asking for a visit

# Under the button that pays with Venmo.
# $profile (one of business, personal) - the technician's profile there. Venmo wants a payment for work to a personal one to be marked
own-venmo-why = { $profile ->
    [business] Venmo opens with the amount filled in. Your technician marks the invoice as paid.
   *[personal] Venmo opens with the amount filled in. Please mark it as a purchase there. Your technician marks the invoice as paid.
}
# $kind (one of tuning, repair, question) - what it is about
wish-kind = { $kind ->
    [tuning] A tuning
    [repair] A repair
   *[question] A question
}
# $day (Day) - when it was asked
wish-asked = Asked { $day }
wish-waiting = Waiting
wish-sent = Sent
wish-seen = Seen
# $day (Day) - when the technician comes
wish-planned = { $day }

## Connecting

join-none = Not connected
join-paste = Paste the invitation your technician sent you.
join-no-invitation = That isn't an invitation. Copy the whole link and paste it here.
# $tuner (Text) - Ruth Hale Piano Service
# $server (Text) - tuner.example.com, where their app keeps things
join-from = From { $tuner }, at { $server }.
join-connecting = Connecting.
join-refused = This invitation doesn't work. Ask your technician for a new one.
# $tuner (Text) - Ruth Hale Piano Service
join-waiting-for-pages = Connected. { $tuner }'s app sends your piano's history the next time it is open.
# $tuner (Text) - Ruth Hale Piano Service
join-connected = You see what { $tuner } shares with you.
# $tuner (Text) - Ruth Hale Piano Service
join-ended = { $tuner } stopped sharing. What was here stays on this device.

## The technician shares a client's pianos

share-none = Not shared
share-invited = Invited
share-connected = Connected
# $client (Text) - Ruth Hale
share-status-none = Invite { $client } to see their pianos in OpenTuner. Their checks then reach you by themselves.
# $client (Text) - Ruth Hale
share-status-no-account = { $client } can see their pianos in OpenTuner once you're signed in to a server.
share-status-no-portal = Your server can't share pianos yet.
share-status-connecting = This needs a connection to your server.
# $client (Text) - Ruth Hale
# $day (Day) - when they were invited
share-status-invited = You invited { $client } on { $day }. They haven't connected yet.
# $client (Text) - Ruth Hale
# $day (Day) - since when
share-status-connected = { $client } has been connected since { $day }.
# $client (Text) - Ruth Hale
share-status-left = { $client } disconnected. You can invite them again.
share-status-ending = The server hears of it with the next connection.
share-text = Text the invitation
share-email = Email the invitation
share-subject = Your piano in OpenTuner
# The message with an invitation. The link stands on a line of its own under it.
# $client (Text) - Ruth Hale
# $link (Text) - https://…
share-letter = Hello { $client }, you can now see your piano's tunings, photos and invoices in the OpenTuner app, and check how it is doing between visits. Open the app, say that the piano is your own, tap Connect and paste this link: { $link }
# $client (Text) - Ruth Hale
share-took-up = { $client } is connected and sees their pianos now.

## What owners send the technician

# $client (Text) - Ruth Hale
# $piano (Text) - Hall upright
letter-check = { $client } sent a check of { $piano }.
# $client (Text) - Ruth Hale
letter-wish = { $client } asks for a visit.
letter-check-title = Sent a check
# $day (Day) - when it was asked
# $piano (Text) - Hall upright
letter-asked = { $piano }, { $day }
# $day (Date) - the day the owner would like
letter-day-wanted = They would like { $day }.
letter-day-any = Any day suits them.
letter-new = New
# The start of the answer to them, by text or email.
# $client (Text) - Ruth Hale
letter-reply = Hello { $client }, thank you for your message about your piano.
# $client (Text) - Ruth Hale
# $day (Date) - the day of the visit
letter-reply-day = Hello { $client }, thank you for your message about your piano. I'll come on { $day }.
