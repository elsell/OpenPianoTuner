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
# In place of a name that is gone.
someone-deleted = a deleted client
