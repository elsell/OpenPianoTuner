### Clients, their pianos, what was done at each visit, and who is due for a tuning.

## Times

# $date (Date) - the last tuning
tuned-on = Tuned { $date }
never-tuned = Not tuned yet
# $date (Date) - the last tuning
# $due (Date) - the next one
tuned-and-due = Tuned { $date }. Due again on { $due }.
# $date (Date) - the last tuning
# $due (Date) - when the next one was due
tuned-and-overdue = Tuned { $date }. Due since { $due }.
# $date (Date) - the last tuning
tuned-no-next = Tuned { $date }. You turned reminders off for this piano.
# Nothing is known of an earlier tuning, but the person set the day of the next.
# $due (Date) - the next one
first-due = The next tuning is on { $due }.
# $n (Count) - 12
every-months = { $n ->
    [one] Every month
   *[other] Every { $n } months
}
# $n (Count) - 12
every-usual = { $n ->
    [one] As usual, every month
   *[other] As usual, every { $n } months
}
every-never = Don't remind me
# $n (Count) - 12
months = { $n ->
    [one] { $n } month
   *[other] { $n } months
}

## Clients

client-none = No client
# $pianos (Words) - 2 pianos
# $tuned (Words) - Tuned Dec 26, 2026
client-line = { $pianos }. { $tuned }.
# $piano (Text) - the name of their only piano
# $tuned (Words) - Tuned Dec 26, 2026
client-line-one = { $piano }. { $tuned }.
client-line-none = No pianos yet
client-due = Due
client-call = Call
client-text = Text
client-email = Email
client-map = Directions
client-form-new = New client
client-form-edit = Client details
# $client (Text) - whose piano it is
# $tuned (Words) - Tuned Dec 26, 2026
piano-line = { $client }. { $tuned }.
# The name of a piano and something about it.
# $piano (Text) - Hall upright
# $what (Words) - the start of the service notes, or when it was tuned
piano-and-more = { $piano }. { $what }
visit-tuned-badge = Tuned

## Visits

service-none = No notes yet
# $piano (Text) - Hall upright
# $client (Text) - Ruth Hale
piano-and-client = { $piano }, { $client }
# $keys (Words) - 88 keys
# $from (Time) - when the first key was struck
# $to (Time) - when the last one was
service-struck = { $keys } struck, from { $from } to { $to }.
service-not-struck = No keys struck at this visit.

## Inspection

# The name of one part of a piano, or of all of it.
# $part (one of case, keys, action, hammers, dampers, strings, pins, bridges, soundboard, plate, pedals, legs, room, whole) - which
part-name = { $part ->
    [case] Case and finish
    [keys] Keys
    [action] Action
    [hammers] Hammers
    [dampers] Dampers
    [strings] Strings
    [pins] Tuning pins
    [bridges] Bridges
    [soundboard] Soundboard
    [plate] Plate
    [pedals] Pedals
    [legs] Legs and casters
    [room] Room and humidity
   *[whole] The whole piano
}
# The same on the picture of the piano, where there is little room: one short word if there is one.
# $part (one of case, keys, action, hammers, dampers, strings, pins, bridges, soundboard, plate, pedals, legs, room, whole) - which
part-short = { $part ->
    [case] Case
    [keys] Keys
    [action] Action
    [hammers] Hammers
    [dampers] Dampers
    [strings] Strings
    [pins] Pins
    [bridges] Bridges
    [soundboard] Soundboard
    [plate] Plate
    [pedals] Pedals
    [legs] Legs
    [room] Room
   *[whole] Piano
}
# And with its photos.
# $part (Text) - Hammers
# $n (Count) - how many photos it has
part-name-photos = { $part } ({ $n })
# How a part was found.
# $how (one of fine, needs, done) - as the person said
part-how = { $how ->
    [fine] Fine
    [needs] Needs work
   *[done] Done
}
# Nobody has said how the part is, and something speaks against it.
part-look = Take a look
# $date (Date) - the visit it was found at
part-last-needs = Needed work on { $date }.
# $date (Date) - the visit it was found at
# $note (Text) - Worn in the middle.
part-last-needs-note = Needed work on { $date }: { $note }
# $n (Count) - 2
photos = { $n ->
    [one] { $n } photo
   *[other] { $n } photos
}
photo-no-camera = OpenTuner isn't allowed to use the camera. You can change that in your device's settings.
photo-unreadable = That file can't be opened as a photo here. One saved as JPEG or PNG works everywhere.
inspection-none = Not started
# $n (Count) - 2
inspection-needs = { $n ->
    [one] { $n } part needs work
   *[other] { $n } parts need work
}
# $n (Count) - 4
inspection-open = { $n ->
    [one] { $n } part to go
   *[other] { $n } parts to go
}
inspection-fine = Everything is in order
inspection-all-fine = Everything is fine
inspection-rest-fine = The rest is fine
measured-pitch = Pitch
# $cents (Number) - 8
# $way (one of level, flat, sharp) - where it lies
measured-pitch-is = { $way ->
    [flat] { $cents } cents flat before tuning
    [sharp] { $cents } cents sharp before tuning
   *[level] On pitch before tuning
}
measured-in-tune = In tune now
# $keys (Count) - 82
# $all (Count) - 88
# $cents (Number) - 1.5
measured-in-tune-are = { $keys } of { $all } keys are within { $cents } cents
measured-unisons = Unisons
measured-unisons-clean = No beating heard
# $keys (List) - F2, B3 and C5
measured-unisons-beat = Beating at { $keys }
measured-held = Pins hold
measured-held-all = Every key stayed where you left it
# $cents (Number) - 3
# $keys (List) - F2, B3 and C5
measured-held-not = Moved more than { $cents } cents after you left them: { $keys }
measured-slow = Took long
# $keys (List) - F2, B3 and C5
measured-slow-are = { $keys }

## Due for a tuning

# $piano (Text) - Hall upright
# $date (Date) - the last tuning
due-line = { $piano }. Tuned { $date }.
# $name (Text) - the client's name
# $date (Date) - the last tuning
due-letter = Hello { $name }, your piano was last tuned on { $date }, so it's due again. Would you like to set a time?
# $name (Text) - the client's name
due-letter-no-date = Hello { $name }, your piano is due for a tuning. Would you like to set a time?
# The first line of an email.
due-subject = Your piano is due for a tuning
due-send-text = Send as a text
due-send-email = Send as an email
# $due (Words) - Tuned Dec 1, 2025. Due since Dec 1, 2026.
# $asked (Date) - when the client was last written to
due-asked = { $due } You wrote on { $asked }.
due-asked-badge = Written to
due-not-later = No
# $n (Count) - 1
due-in-months = { $n ->
    [one] In a month
   *[other] In { $n } months
}

## Activity: what was done, newest first

activity-everything = Activity
# $piano (Text) - Hall upright
did-tune = Tuned { $piano }
# $piano (Text) - Hall upright
did-visit = Visited { $piano }
# $piano (Text) - Hall upright
did-self-check = Self-check of { $piano }
# $client (Text) - Ruth Hale
did-client-added = Added { $client }
# $client (Text) - Ruth Hale
did-client-changed = Changed { $client }'s details
did-client-deleted = Deleted a client
# $piano (Text) - Hall upright
did-piano-added = Added { $piano }
# $piano (Text) - Hall upright
# $client (Text) - Ruth Hale
did-piano-filed = { $piano } is now { $client }'s
# $piano (Text) - Hall upright
did-piano-changed = Changed the details of { $piano }
# $piano (Text) - Hall upright
did-note = Wrote service notes for { $piano }
# $client (Text) - Ruth Hale
did-call = Called { $client }
# $client (Text) - Ruth Hale
did-write = Wrote to { $client }
# $client (Text) - Ruth Hale
did-remind = Reminded { $client } of a tuning
# $piano (Text) - Hall upright
did-put-off = Put off the reminder for { $piano }
# $piano (Text) - Hall upright
did-inspect = Looked over { $piano }
# $piano (Text) - Hall upright
did-photo = Took photos of { $piano }
# In place of a name that is gone.
someone-deleted = a deleted client
