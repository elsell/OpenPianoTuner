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
# Buttons on a piano's page and on a visit's page. They open the tuning: a new one, the one under way, or what was tuned then.
tuning-start = Start tuning
tuning-go-on = Go on tuning
tuning-look = See this tuning
# Two buttons on a piano's page, for a visit where nothing or something else is done: the one going on, or a new one.
visit-open = This visit
visit-start = Start a visit without tuning
# $piano (Text) - Hall upright
# $client (Text) - Ruth Hale
piano-and-client = { $piano }, { $client }
# $keys (Words) - 88 keys
# $from (Time) - when the first key was struck
# $to (Time) - when the last one was
service-struck = { $keys } struck, from { $from } to { $to }.
# $keys (Words) - 88 keys
# $from (Date) - the day the first key was struck
# $to (Date) - the day the last one was
service-struck-days = { $keys } struck, from { $from } to { $to }.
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
photo-no-camera = Open Piano Tuner isn't allowed to use the camera. You can change that in your device's settings.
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

## Invoices and earnings

# An amount of money. A language can write the sign after the number, also for some currencies only.
# $sign (Text) - $
# $amount (Words) - 1,234.50
# $currency (one of USD, EUR, GBP, CAD, AUD, NZD, CHF, SEK, NOK, DKK, ISK, PLN, CZK, HUF, RON, JPY, KRW, CNY, TWD, HKD, SGD, INR, BRL, MXN, ZAR, ILS, TRY) - which, not needed in English
money = { $sign }{ $amount }
# Less than nothing, like a discount.
# $money (Words) - $20.00
money-below = −{ $money }
invoice-tuning = Piano tuning
# $number (Text) - 1001
invoice-number = Invoice { $number }
invoice-not-sent = Not sent
invoice-open = Not paid yet
# $date (Date) - the last day to pay
invoice-due = Due { $date }
# $date (Date) - the last day to pay
invoice-late = Late since { $date }
# $money (Words) - what was paid so far
# $date (Date) - the last day to pay
invoice-part-paid = { $money } paid. The rest is due { $date }.
# $money (Words) - what was paid so far
invoice-part-paid-no-date = { $money } paid
# $money (Words) - what was paid so far
# $date (Date) - the last day to pay
invoice-part-paid-late = { $money } paid. The rest is late since { $date }.
invoice-paid = Paid
# $date (Date) - the day of the last payment
invoice-paid-on = Paid { $date }
# $money (Words) - $20.00
invoice-some-back = Paid, and { $money } given back
invoice-all-back = Paid, and all of it given back
# $date (Date) - when it was cancelled
invoice-cancelled = Cancelled { $date }
invoice-line-empty = Something without a name
invoice-line = On the invoice
estimate-line = On the estimate
invoice-add-own = Something else
invoice-discount = Discount
# So many of one thing at a price each.
# $n (Number) - 1.5
# $money (Words) - $85.00
line-times = { $n } × { $money }
# What the button says that hands an invoice over.
invoice-send = Send
invoice-send-again = Send again
invoice-send-receipt = Send receipt
# Under the picture of a printed invoice that has several pages.
# $n (Count) - 1
# $all (Count) - 2
invoice-page = Page { $n } of { $all }. Tap it to turn.
# How a client paid.
# $how (one of cash, venmo, check, card, transfer, other, none) - which way, or none when nobody wrote it down
paid-how = { $how ->
    [cash] Cash
    [venmo] Venmo
    [check] Check
    [card] Card
    [transfer] Bank transfer
    [none] Not noted
   *[other] Another way
}
# $n (Count) - 3
payments = { $n ->
    [one] { $n } payment
   *[other] { $n } payments
}

## Taking a payment

# For work that isn't on the price list and has no name yet.
pay-work = Piano work
# $money (Words) - $162.00
# $tip (Words) - $30.00
pay-with-tip = { $money } and a tip of { $tip }
# $money (Words) - $3.55
pay-with-tax = { $money } of it is tax
# $money (Words) - $62.00
pay-rest = { $money } is still to pay after this.
# $money (Words) - $20.00
pay-too-much = That is { $money } more than is left.
tip-none = No tip
# A choice that leads to a field for an amount.
tip-own = Other
tips-off = Don't ask
tips-on = Tips
# Just as much cash as there is to pay.
cash-exact = Exact
# Change from cash.
# $money (Words) - $8.00
cash-change = Give back { $money }
# $name (Text) - your-piano-service
# $money (Words) - $192.00
venmo-to = Venmo @{ $name }, { $money }
venmo-scan = Point your phone's camera here, or tap. Venmo opens with the amount filled in.
# What someone has to do who pays a personal profile for work. It is a switch in Venmo.
venmo-mark = Please mark it as a purchase in Venmo.
# Stands over a link in a message.
venmo-pay = Pay with Venmo:
venmo-pay-marked = Pay with Venmo, and please mark it as a purchase there:
# $money (Words) - $192.00
pay-mark = Mark { $money } as paid
# $money (Words) - $192.00
# $how (Words) - Cash
pay-marked = { $how }, { $money }
pay-all-paid = Everything on this invoice is paid.
# A line in the list of payments.
# $how (Words) - Cash
given-back = Given back, { $how }
# $money (Words) - $30.00
with-tip = tip of { $money }
payment-in = Payment
payment-back = Money given back
# $money (Words) - $162.00
refund-most = At most { $money }.
# $money (Words) - $20.00
refund-mark = Mark { $money } as given back

## Messages to a client. They go out in the tuner's name, and can be changed before.

letter-hello = Hello
# $name (Text) - Ruth Hale
letter-hello-name = Hello { $name }
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $162.00
# $date (Date) - the last day to pay
invoice-letter = { $hello }, here is invoice { $number } for { $money }, due on { $date }. Thank you!
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $162.00
invoice-letter-no-date = { $hello }, here is invoice { $number } for { $money }. Thank you!
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $162.00
receipt-letter = { $hello }, here is your receipt for invoice { $number }, { $money } paid. Thank you!
# The first line of an email.
# $number (Text) - 1001
# $shop (Text) - Anna Berg Piano Service
invoice-subject = Invoice { $number } from { $shop }
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $162.00
# $date (Date) - the last day to pay
nudge-letter = { $hello }, a short reminder that invoice { $number } for { $money } is due on { $date }.
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $162.00
# $date (Date) - the last day to pay
nudge-letter-late = { $hello }, a short reminder that invoice { $number } for { $money } was due on { $date }.
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $162.00
nudge-letter-no-date = { $hello }, a short reminder that invoice { $number } for { $money } is still open.
# $standing (Words) - Late since Jan 25, 2027
# $asked (Date) - when the client was last written to
nudge-asked = { $standing }. You wrote on { $asked }.

## Earnings and reports

terms-at-once = At once
# $n (Count) - 30
terms-days = { $n ->
    [one] { $n } day
   *[other] { $n } days
}
# $year (Text) - 2026
earnings-year = { $year }
# $money (Words) - $62.00
earnings-of-which-late = { $money } late
earnings-none-open = Everything is paid
earnings-none-here = None
earnings-none-found = Nothing found
# The title of a reminder on the phone. The clients stand under it.
money-reminder = Not paid yet
price-usual-badge = Tuning
# $period (one of month, lastMonth, quarter, year, lastYear, all) - the time a report is about
report-period = { $period ->
    [month] This month
    [lastMonth] Last month
    [quarter] This quarter
    [year] This year
    [lastYear] Last year
   *[all] All of it
}
# $month (Words) - Oct
# $year (Text) - 2026
report-month = { $month } { $year }
# What came in before, to compare.
# $money (Words) - $360.00
# $period (one of month, quarter, year) - what is compared
report-before = { $period ->
    [month] { $money } the month before
    [quarter] { $money } the quarter before
   *[year] { $money } the year before
}
# The same, while the time isn't over.
# $money (Words) - $360.00
# $period (one of month, quarter, year) - what is compared
report-before-so-far = { $period ->
    [month] { $money } by this day a month before
    [quarter] { $money } by this day a quarter before
   *[year] { $money } by this day a year before
}
report-work = Work
report-tips = Tips
report-fees = Fees
report-kept = Left after fees
report-tax = Tax in it
# $n (Number) - 12
report-count = { $n } ×
# $money (Words) - $450.00
report-invoiced = { $money } before tax, paid or not.
# $money (Words) - $162.00
earnings-owed = { $money } unpaid

## On the invoice itself, a page for the client

invoice-word = Invoice
receipt-word = Receipt
invoice-word-cancelled = Cancelled
invoice-fact-number = Number
invoice-fact-date = Date
invoice-fact-due = Pay by
invoice-to = For
invoice-piano = Piano
# $serial (Text) - 1234567
invoice-serial = Serial number { $serial }
invoice-what = What
invoice-amount = Amount
invoice-before-tax = Before tax
# A tax the tuner gave no name.
# $rate (Words) - 8%
invoice-tax = Tax, { $rate }
invoice-total = Total
invoice-paid-so-far = Paid
invoice-left = Still to pay
invoice-too-much = Paid too much
invoice-given-back = Given back
tip-received = Tip, thank you
invoice-how-to-pay = How to pay
invoice-note = Note
# The name of the file.
# $number (Text) - 1001
# $client (Text) - Ruth Hale
invoice-file = Invoice { $number } { $client }

## Estimates: what some work would cost

# $number (Text) - 12
estimate-number = Estimate { $number }
estimate-add = Add to the estimate
# $date (Date) - the last day it holds
estimate-until = Good until { $date }
estimate-waiting = Waiting for an answer
# $date (Date) - the last day it held
estimate-over = No answer by { $date }
# $date (Date) - when the client said yes
estimate-accepted = Accepted { $date }
# $date (Date) - when the client said no
estimate-declined = Declined { $date }
# $n (Count) - 2
estimates-open = { $n ->
    [one] { $n } open
   *[other] { $n } open
}
# The title of the page that the client gets.
estimate-word = Estimate
estimate-fact-until = Good until
# The name of the file.
# $number (Text) - 12
# $client (Text) - Ruth Hale
estimate-file = Estimate { $number } { $client }
# The first line of an email.
# $number (Text) - 12
# $shop (Text) - Anna Berg Piano Service
estimate-subject = Estimate { $number } from { $shop }
# A message to the client.
# $hello (Words) - Hello Ruth Hale
# $money (Words) - $420.00
# $date (Date) - the last day it holds
estimate-letter = { $hello }, here is the estimate for { $money }, good until { $date }. Write back if you'd like me to go ahead.
# A message to the client.
# $hello (Words) - Hello Ruth Hale
# $money (Words) - $420.00
estimate-letter-no-date = { $hello }, here is the estimate for { $money }. Write back if you'd like me to go ahead.
# $client (Text) - Ruth Hale
did-estimate = Sent an estimate to { $client }
# $client (Text) - Ruth Hale
did-estimate-accepted = { $client } accepted an estimate
# $client (Text) - Ruth Hale
did-estimate-declined = { $client } declined an estimate

## Repeating invoices

repeat-name = Repeating invoice
repeat-this = Repeat this invoice
repeat-open = Open the repeating invoice
# How often an invoice is made: after so many weeks or months.
# $every (one of w1, w2, m1, m2, m3, m6, m12) - how often
repeat-every = { $every ->
    [w1] Every week
    [w2] Every 2 weeks
    [m1] Every month
    [m2] Every 2 months
    [m3] Every 3 months
    [m6] Every 6 months
   *[m12] Every year
}
# How often, and when the next one is.
# $every (Words) - Every month
# $standing (Words) - Next on Jan 15, 2027
repeat-line = { $every }. { $standing }
# $date (Date) - the day of the next invoice
repeat-next = Next on { $date }
# $date (Date) - the day it was to be made
repeat-ready = Ready since { $date }
# $date (Date) - when the tuner stopped it
repeat-stopped = Stopped { $date }
# $date (Date) - the last day
repeat-over = Ended { $date }
# The title of a reminder on the phone. The clients stand under it.
repeat-reminder = Invoices ready to send

## Payment plans: an invoice that is paid in parts

payplan-title = Payment plan
payplan-whole = All at once
payplan-deposit = Deposit and rest
# $n (Count) - 3
payplan-in-parts = { $n ->
    [one] { $n } part
   *[other] { $n } parts
}
payplan-deposit-name = Deposit
payplan-rest = The rest
# On an estimate, in place of a day.
payplan-accepted = When accepted
# On an estimate, in place of a day.
# $n (Count) - 30
payplan-after = { $n ->
    [one] { $n } day after accepting
   *[other] { $n } days after accepting
}
# $n (Count) - 1
# $all (Count) - 3
payplan-part = Part { $n } of { $all }
invoice-add = Add to the invoice
# What is to be paid next of an invoice that is paid in parts.
# $money (Words) - $81.00
# $date (Date) - the last day to pay it
invoice-next-part = Next { $money } due { $date }
# $money (Words) - $81.00
# $date (Date) - the last day to pay it
invoice-next-part-late = { $money } late since { $date }
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $162.00
# $part (Words) - $81.00
# $date (Date) - the last day to pay that part
invoice-letter-parts = { $hello }, here is invoice { $number } for { $money }. The next payment is { $part }, due on { $date }. Thank you!
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $162.00
# $part (Words) - $81.00
invoice-letter-parts-now = { $hello }, here is invoice { $number } for { $money }. The first payment of { $part } is due now. Thank you!
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $81.00
# $date (Date) - the last day to pay that part
nudge-letter-part = { $hello }, a short reminder that the next payment for invoice { $number }, { $money }, is due on { $date }.
# $hello (Words) - Hello Ruth Hale
# $number (Text) - 1001
# $money (Words) - $81.00
# $date (Date) - the last day to pay that part
nudge-letter-part-late = { $hello }, a short reminder that { $money } for invoice { $number } was due on { $date }.

## The table of payments, for a spreadsheet

csv-day = Date
csv-invoice = Invoice
csv-client = Client
csv-how = Paid by
csv-amount = Amount
csv-tax = Tax in it
csv-currency = Currency
csv-tip = Tip
csv-fee = Fee
csv-what = For
csv-note = Note
# The name of the file.
# $day (Text) - 2026-12-26
csv-file = Payments until { $day }
# The name of the file.
# $first (Text) - 2026-12-01
# $last (Text) - 2026-12-26
csv-file-span = Payments { $first } to { $last }

## Due for a tuning

# $piano (Text) - Hall upright
# $date (Date) - the last tuning
due-line = { $piano }. Tuned { $date }.
# $name (Text) - the client's name
# $date (Date) - the last tuning
due-letter = Hello { $name }, your piano was last tuned on { $date }, so it's due again. Would you like to set a time?
# $name (Text) - the client's name
due-letter-no-date = Hello { $name }, your piano is due for a tuning. Would you like to set a time?
# The title of a reminder on the phone. The clients stand under it.
due-reminder = Due for a tuning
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
# $client (Text) - Ruth Hale
did-invoice = Sent an invoice to { $client }
# $client (Text) - Ruth Hale
did-pay = { $client } paid
# $client (Text) - Ruth Hale
did-cancel = Cancelled an invoice to { $client }
# $client (Text) - Ruth Hale
did-ask-to-pay = Asked { $client } for a payment
# $client (Text) - Ruth Hale
did-give-back = Gave money back to { $client }
# $piano (Text) - Hall upright
did-inspect = Looked over { $piano }
# $piano (Text) - Hall upright
did-photo = Took photos of { $piano }
# In place of a name that is gone.
someone-deleted = a deleted client

## A list of earlier work that the person pastes or opens

# $n (Count) - 9
clients-count = { $n ->
    [one] { $n } client
   *[other] { $n } clients
}
# What a list comes to.
# $visits (Words) - 12 visits
# $clients (Words) - 9 clients
# $money (Words) - $1,510.00
past-summary = { $visits } for { $clients }, { $money } in all
# The same for a list without money.
# $visits (Words) - 12 visits
# $clients (Words) - 9 clients
past-summary-free = { $visits } for { $clients }
# $n (Count) - how many of the clients
past-known = { $n ->
    [one] { $n } of these clients is in the app already, and the visits go there.
   *[other] { $n } of these clients are in the app already, and the visits go there.
}
# $n (Count) - how many visits
past-here = { $n ->
    [one] { $n } visit is in the app already and isn't added again.
   *[other] { $n } visits are in the app already and aren't added again.
}
past-all-here = All of these visits are in the app already.
# Columns of the list that the app has no place for.
# $columns (Words) - Phone, Piano
past-left-out = Left out: { $columns }.
past-here-badge = Already here
# A visit in the list, before it is added.
# $date (Words) - Feb 23, 2025
# $what (Words) - the start of the notes, or the piano
past-line = { $date }. { $what }
# A line of the list, when it says no client.
# $n (Count) - 14
past-line-number = Line { $n }
past-no-day = No date
# $text (Text) - what stands in place of a date
past-bad-day = “{ $text }” isn't a date
# $date (Date) - a day that hasn't come yet
past-future = { $date } is still to come
past-no-client = No client's name
# $text (Text) - what stands in place of an amount
past-bad-amount = “{ $text }” isn't an amount
past-nothing = No visits found. The list needs a column with the date and one with the client's name.
past-not-text = This app can't read that file. Save it as CSV, or copy the cells and paste them here.
# On the button.
# $visits (Words) - 12 visits
past-add = Add { $visits }
# $n (Count) - 12
past-done = { $n ->
    [one] { $n } visit is in the app now.
   *[other] { $n } visits are in the app now.
}
# $visits (Words) - 12 visits
past-ask-undo = This takes out { $visits }, with the clients, pianos, invoices and payments that came with them. Whatever you have worked on since stays.
past-undone = It is all out again.
# $n (Count) - how many visits stayed
past-undone-but = { $n ->
    [one] It is out again, but for { $n } visit that you have worked on since.
   *[other] It is out again, but for { $n } visits that you have worked on since.
}
# $visits (Words) - 12 visits
did-bring-in = Added { $visits } from a list

## Words that people use in lists of their own work. They are never shown. The app looks for them, so give every one that is common in
## your language, with commas between them, in small letters. English ones count in every language.

# Headings of columns.
# $column (one of day, client, charge, note) - what is in the column
past-headings = { $column ->
    [day] date, day, visited, service date, visit date
    [client] customer, client, name, customer name, client name, bill to
    [charge] charge, price, amount, fee, total, cost, charged, paid, income
   *[note] notes, note, comments, comment, description, service, work, details, memo
}
# What stands before the way someone paid: "payment with cash", "paid by check".
past-paid-words = payment, paid, pay
# $how (one of cash, venmo, check, card, transfer) - a way to pay
past-way-words = { $how ->
    [cash] cash
    [venmo] venmo
    [check] check, cheque
    [card] card, credit, debit, visa, mastercard, amex
   *[transfer] transfer, zelle, ach, wire
}
# How the words begin that tell a tuning from other work.
past-tuning-words = tun, pitch raise
