### Every fixed text of the screens in design/screens/, screen by screen. A screen names a text by what stands before the "=".
### Texts about a drawing are read out by a screen reader instead of the picture.

## The tabs, which are also those screens' names. Keep them to one short word if you can. Clients, Pianos and Earnings are tabs too.

tab-today = Today
tab-sweep = Sweep
tab-tune = Tune
tab-check = Check
tab-octave = Octave
tab-client = Client
# The three of a piano's owner.
tab-home = Home
tab-visits = Visits
tab-invoices = Invoices
# The page the app opens with the first time.
tab-welcome = Welcome

# The way out of the tuning, on an arrow back. It leads to the visit that the tuning is part of.
tuning-leave = Leave the tuning

## Today

# Goes back to the piano that is being tuned.
today-go-on = Go on tuning
# The visit's page, which holds these.
today-visit = Notes, photos and invoice
# Above the pianos used last. A tap on one starts a visit there.
today-start = Start tuning
today-all-due = Everyone who is due
# Above the invoices that aren't paid yet.
today-unpaid = Waiting for payment
# Above what was done last.
today-lately = Lately
today-all-activity = Everything you did

## On several screens

shared-test-piano = Test piano
shared-settings = Settings
shared-tuning-plan = Tuning plan
shared-key-down = Key down
shared-key-up = Key up
# Puts a message away.
shared-ok = OK
# Shows where a sound that was left out belongs.
shared-check = Check
shared-done = Done
# Puts every choice on the screen back to what the app starts with.
shared-usual-settings = Usual settings
# Leads to what most people never have to change.
shared-advanced = Advanced
shared-grand = Grand
shared-upright = Upright
# The pitch of the A above middle C. Its number stands beside it.
shared-a4 = { KEY("A4") }
shared-hertz = Hz

## Sweep

sweep-methods = Methods
sweep-restart = Restart
sweep-skip = Skip key
sweep-before = Before tuning
sweep-after = After tuning
sweep-this-key = Strike this key
sweep-tries = Tries
sweep-partials = Partials
sweep-stiffness-label = Stiffness
sweep-last-key = Last key
sweep-level = How loud the microphone hears the room
sweep-keys = Keys
sweep-keys-drawing = Keys read in this pass. Tap a key to go to it, or slide along to the one you want
sweep-time = Time
sweep-strikes-per-key = Strikes per key
sweep-redo-weak = Redo weak keys
sweep-stiffness-title = Stiffness of each string
sweep-stiffness-drawing = Measured stiffness of each string and the line through them
sweep-curve = Tuning curve
sweep-curve-drawing = The tuning curve worked out from this piano so far
sweep-lock = Lock curve
sweep-unlock = Unlock

## Tune

# Stands in place of the note until the piano was swept or its curve is locked.
tune-sweep-first = Sweep the piano first
tune-skip-sweep = Tune without it this visit
tune-previous-step = Previous step
tune-next-step = Next step
tune-stop-following = Stop following
tune-dial = How far off the note is, from flat on the left to sharp on the right
tune-show-trace = Trace
tune-show-beats = Beats
tune-trace-small = Cents of this key over the last six seconds. Tap to enlarge
tune-beats-small = The strings of this key beating against each other. Tap to enlarge
tune-unison = Unison
tune-target = Target
# How long the note rang.
tune-ring = Ring
tune-visit = This visit
tune-keyboard = The keyboard, each key coloured by how close it is. Tap a key to pick it, or slide along to the one you want
tune-graph-curve = Curve
tune-graph-curve-drawing = Each key's latest reading against this piano's curve
tune-graph-key = Key
tune-graph-key-empty = No strikes of this key yet
tune-graph-time = Time
tune-graph-time-drawing = How long each key took
tune-graph-spectrum = Spectrum
tune-graph-spectrum-drawing = How loud the sound is at each pitch, with this key's partials marked
tune-graph-spectrogram = Spectrogram
tune-graph-spectrogram-detail = The last six seconds
tune-graph-spectrogram-drawing = The sound of the last seconds by pitch, beside a keyboard
tune-graph-partials = Partials
tune-graph-partials-drawing = The last strike's partials: how loud each is, and how far above its harmonic
tune-graph-stiffness = Stiffness
tune-graph-stiffness-drawing = Stiffness of each string, and in dashes the tuning curve it leads to
tune-graph-sound = Sound
tune-graph-sound-drawing = The sound the microphone hears now
tune-graph-filtered = One partial
tune-graph-filtered-drawing = The sound around the partial being read, all else left out
tune-graph-rises = Strikes
tune-graph-rises-drawing = How sharply the sound rises, and in dashes the bar that counts as a strike
tune-graph-decisions = Decisions
tune-graph-decisions-empty = Nothing decided yet
tune-graph-trace = Trace
tune-graph-trace-drawing = Cents of this key over the last six seconds
tune-graph-beats = Beats
tune-graph-beats-drawing = The strings of this key beating against each other

## Check: two keys struck together

check-upper = Upper key
check-upper-drawing = The two keys of this check. Tap a key to make it the upper one, or slide along to the one you want
check-interval-title = Interval
check-interval-detail = Strike both keys together
check-expected = Expected
check-heard = Heard
# How sure the app is of what it heard.
check-sure = Sure
check-beating-drawing = The shared partial of the two keys beating
check-gauge-drawing = Heard beats against expected beats
check-visit = Checks this visit
check-visit-detail = Heard against expected
check-visit-drawing = Every check of this visit
check-saved = Saved checks
check-saved-why = Every check is saved. Tap one to hear it.
check-saved-empty = No checks yet. Strike two keys together here or on Tune.

## Octave

octave-question = Is an octave wide enough?
octave-how = Strike two keys an octave apart, both at once, and let them ring. The app hears which octave it is, so there is nothing to pick first.
octave-start-drawing = A keyboard with { KEY("A3") } and { KEY("A4") } lit, an octave to start with
octave-start = { KEY("A3") } with { KEY("A4") } is a good one to start with.
octave-what = What you'll see
octave-on-tune = On Tune it works too: strike an octave there and this page opens by itself.
octave-width-label = Width
octave-types-drawing = Where this octave sits between the pure octave types
octave-pairs = Matching partials
octave-beats = Beats
octave-beats-drawing = The octave beating
octave-session = Octaves this session
octave-session-empty = None yet

## Client: what a tuning did, for the piano's owner

client-self-check = Self-check
client-show = Show the client
client-empty = Nothing to show yet
client-empty-why = Sweep the piano before and after tuning to see the difference here.
client-before = Before
client-after = After
client-both = Both
client-visit = Visit
client-curve = Each key against this piano's own curve
client-curve-drawing = How far each key was from the curve before and after tuning
client-keyboard = Tap a key to hear it before and after
client-in-tune = In tune
client-clean-unisons = Clean unisons

## Self-check: the owner strikes nine keys on their own

self-check-stop = Stop
self-check-drawing = Where the key is on the piano
self-check-skip = Skip this key
self-check-results = Results
self-check-results-empty = No results
self-check-send = Send it to your tuner
self-check-send-why = This makes a file with the results and the sound of each key, to send by mail or in a chat.

## Pianos

pianos-title = Pianos
pianos-new = New piano
pianos-new-visit = Start a new visit
pianos-new-visit-why = Before and after begin again. The tuning curve carries over.
pianos-start-visit = Start the visit
pianos-keep-visit = Keep this visit
# Drops the new visit, which has nothing in it yet, and goes back to the one before.
pianos-go-on = Go on with the last visit instead
pianos-visit = This visit
pianos-settings = Piano settings
pianos-find = Find
pianos-find-example = Piano or client
# Opens a file that a client sent.
pianos-self-check = Open a client's self-check
pianos-open = Open another piano
pianos-empty = No other pianos yet
pianos-not-found = No piano by that name

## New piano

new-piano-title = New piano
new-piano-plain = The lowest string of bare wire, just above the copper-wound ones. If you aren't sure, the app finds it when you sweep the piano.
new-piano-name = Name
new-piano-name-example = Client, room, model
new-piano-client = Client
new-piano-add = Add piano

## Clients

clients-title = Clients
clients-new = New client
clients-empty = No clients yet
clients-empty-why = Add one with the plus. Their pianos, visits and notes then stay together here.
clients-find = Find
clients-find-example = Name, address or piano
clients-not-found = Nobody by that name

## One client

client-info-edit = Edit
# What the client asked for in their own app.
client-info-sent = From the owner
client-info-no-ways = No phone number, email or address yet
client-info-pianos = Pianos
client-info-no-pianos = No pianos yet
client-info-add-piano = Add a piano
client-info-visits = Visits and notes
client-info-no-visits = No visits yet

## A client's details

client-edit-name = Name
client-edit-phone = Phone
client-edit-email = Email
client-edit-address = Address
client-edit-note = Notes
client-edit-note-example = Door code, parking, pets
client-edit-add = Add client
client-edit-delete = Delete this client
client-edit-delete-why = Their details go from all your devices. Their pianos stay, with every visit and strike, and belong to nobody then. Their invoices stay too.
client-edit-delete-yes = Delete the client
client-edit-keep = Keep

## One piano, as the business knows it

card-look = Open it without a new visit
card-client = Client
card-whose = Client
card-open-client = Open this client
card-new-client = New client
card-visits = Visits and notes
card-photos = Photos
card-next = Next tuning
card-next-why = Without a day of its own, the next tuning is due that many months after the last one.
card-every = Tune
card-tuned-before = Last tuned before this app
card-no-day = Not known
card-next-day = Next tuning on
# Stands where a day would, when the months above decide.
card-next-by-months = Goes by the months
card-piano = Piano
card-maker = Make and model
card-maker-example = Yamaha U1
card-serial = Serial number
card-year = Year built
card-place = Where it stands
card-place-example = Living room

## One visit

visit-note = Service notes
visit-note-example = What you found and what you did
visit-tuned = Counts as a tuning
visit-tuned-why = Decided by how many keys you struck, until you say so yourself. The next tuning is counted from here.
visit-parts-label = The parts of the piano. Tap one to say how you found it.
visit-parts-why = Tap a part to say how you found it, or to add a photo.
visit-checklist = Checklist
# What the owner of the piano reads in their own app, beside the technician's private notes.
visit-told = Note for the owner
visit-told-example = What they should know
visit-photos = Photos
visit-photos-none = No photos from this visit yet

inspection-title = Inspection
inspection-measured = What the strikes say
inspection-measured-none = Pitch, unisons and tuning pins are checked by themselves once you have struck a few keys at this visit.
inspection-parts = Part by part

part-note = Note
part-note-example = What you found, and what to do about it
part-photos = Photos
part-photos-none = No photos yet

photo-take = Take a photo
photo-choose = Choose photos
photo-of = What it shows
photo-note = Note
photo-delete = Delete photo
photo-delete-why = It goes from all your devices, and can't be brought back.
photo-delete-yes = Delete photo
photo-keep = Keep it

## Due for a tuning

due-title = Due for a tuning
due-wishes = Asked for a visit
due-empty = Nobody is due yet
due-empty-why = Clients show up here when it is time to tune their pianos again.
due-now = Due now
due-none-now = Nobody
due-soon = In the next two months
due-none-soon = Nobody
due-remind = Remind me on this device
due-remind-why = At 9 in the morning of the day a client is due, also when the app is closed.
due-remind-refused = OpenTuner isn't allowed to show notifications. Allow them in your device's settings, then turn this on again.
due-usual = Usual time between tunings
due-usual-why = A piano can have another time, set on its own page.

## Reminding a client

reminder-letter = Message
reminder-no-ways = No phone number or email for this client yet
reminder-later = Remind me later
reminder-card = Open this piano's page

## Activity

activity-title = Activity
activity-empty = Nothing yet

## Piano settings

piano-settings-title = Piano settings
piano-settings-this = This piano
piano-settings-name = Name
piano-settings-kind = Kind
piano-settings-lowest-plain = Lowest plain string
piano-settings-tuning = Tuning
piano-settings-methods = Tuning methods
piano-settings-plan = Tuning plan
piano-settings-last-tuning = What the last tuner used
piano-settings-strikes = Its strikes
piano-settings-export = Export this piano
piano-settings-move = Move strikes to another piano

## Move strikes

move-strikes-title = Move strikes
move-strikes-empty = Nothing to move
move-strikes-stay = They belong to this piano
move-strikes-to = Move them to
move-strikes-piano = Piano
move-strikes-move = Move strikes

## Tuning methods

methods-title = Tuning methods
methods-drawing = Every tuning curve to choose from, the chosen one heavy
methods-curve = Tuning curve
methods-curve-why = Where every key should be. The methods all read the same saved strikes, so switching changes no measurement and needs no new sweep.
methods-show-sweep = Show this sweep

## How stiffness is worked out

stiffness-title = String stiffness
stiffness-keyboard = Over the keyboard
stiffness-string = Of one string
# How a line is laid through the readings.
stiffness-fit = Fit

## Tuning plan

plan-pitch-raise = Pitch raise
plan-order = Tuning order
plan-temperament = Temperament
steps-empty = Pick a tuning order first, in the tuning plan at the top of Tune

## Pitch raise

pitch-raise-title = Pitch raise
pitch-raise-drawing = Where every pitch raise would aim, the one in use heavy, over the targets
pitch-raise-why = Why pull past the target
pitch-raise-why-text = Each string you pull up adds tension to the whole piano, so the strings you tuned before it sink again. A pitch raise aims each string a little past its target, so that it sinks to the right place.
pitch-raise-guess = How to guess how far
pitch-raise-guess-why = Six keys below is a place to start, not a proven best: we know of no published test that compares these. Pick another if it fits how you like to tune. In this order, they come from a CyberTuner patent of 1998, the manuals of TuneLab, Verituner and Accu-Tuner, and a model by Hinrichsen and Wick.
pitch-raise-limits = Limits
pitch-raise-limits-why = The limit holds for every string, whatever the guess says. Pick the lower one for old or rusty strings, which break more easily.
pitch-raise-most = Largest pull past the target
pitch-raise-most-usual = 20 cents wound, 35 plain
pitch-raise-most-careful = 10 cents wound, 20 plain
pitch-raise-kind = Kind of piano

## Temperament

temperament-title = Temperament
temperament-drawing = This piano's tuning curve in the temperament in use, over the same curve in Equal
temperament-what = What it changes
temperament-what-text = Twelve pure fifths don't quite fit seven octaves, so some intervals have to give. Equal spreads that evenly. The others keep the plain keys calmer, and give keys with many sharps or flats more edge.
temperament-years = Roughly from the mildest to the strongest. The years are those of the music it suits, not when it was made, and they are a guide: experts disagree about what was used when.

## Last tuning

last-tuning-title = Last tuning
last-tuning-empty = Sweep the piano before you tune it
last-tuning-empty-why = With 40 or more keys read, the app can tell how the last tuner most likely tuned it.
last-tuning-drawing = How far each key was from an even, stretched tuning
last-tuning-likely = How likely each temperament is

## Settings

settings-pianos = Pianos
# The open piano. Its name stands beside it, and its own settings are behind it.
settings-this-piano = Current piano
# What a piano starts with when it is added. Also the name of the screen with those settings.
settings-new-pianos = New pianos
settings-new-pianos-why = What a piano starts with when you add it. The pianos you already have keep their own settings.
settings-curve = Tuning curve
settings-temperament = Temperament
settings-look = Display
settings-theme = Theme
settings-theme-device = Follow the device
settings-theme-light = Light
settings-theme-dark = Dark
settings-language = Language
# How the keys of the piano are called: C D E, or do re mi.
settings-key-names = Key names
settings-news = What's new

## Account

account-title = Account
account-server = Server address
account-server-example = tuning.example.com
account-sign-in = Sign in
account-sync = Sync now
# Over how many pianos and strikes there are.
account-here = On this device
account-what-goes = This device keeps what you make here and what you open, so all of it works offline. An account keeps it on your server too, settings and recordings included, for your other devices.
account-files = Sounds and photos
account-mobile-data = Send over mobile data
account-sign-out = Sign out
account-sign-out-why = Your pianos stay on this device.

## Advanced settings

advanced-detector = New strike detector
advanced-detector-why = Hears more soft strikes and more of the top keys than the old one, and takes humming for a strike less often. Turn it off if it misses keys on your piano.
advanced-test-piano-why = Adds a button that plays made-up strikes, so you can try the app without a piano.
advanced-record = Record for training
advanced-record-why = Records your piano key by key, to teach the strike detector. You send the recordings yourself.
advanced-version = Version

## What's new

news-title = What's new
news-empty = This version was not made by a release, so nobody wrote down what is new in it.

## Training recordings

recording-title = Training recordings
recording-tuned = Piano right now
recording-tuned-unknown = Not sure
recording-tuned-before = Before tuning
recording-tuned-after = Just tuned
recording-new = New session
recording-export = Export recordings
recording-parts = Parts
recording-level = How loud the microphone hears the piano
recording-ready = Ready
recording-skip = Skip
recording-pause = Pause

## Test piano: strikes made up by the app, to try it without a piano

test-piano-why = Made-up strikes go through the same path as the microphone.
test-piano-key = Key
test-piano-strike = Strike
# Turns the pin a little, so that the key is nearer its target.
test-piano-closer = Closer
test-piano-next = Next key
test-piano-tuned = How it is tuned
test-piano-strings = Strings
test-piano-one = 1
test-piano-two = 2
test-piano-three = 3
test-piano-off = Off by
test-piano-spread = Unison spread
test-piano-together = Two keys together
test-piano-upper-off = Upper key off by
test-piano-strike-check = Strike the check
test-piano-octave-from = Octave from
test-piano-octave-width = Octave width
test-piano-strike-octave = Strike the octave
test-piano-sounds = Sounds that aren't a piano
test-piano-sounds-why = The app should ignore all of these.
test-piano-hum = Hum
test-piano-whistle = Whistle
test-piano-knock = Knock
test-piano-voice = Voice
test-piano-quiet = Stop all sound

client-info-invoices = Invoices
client-info-no-invoices = No invoices yet
client-info-new-invoice = New invoice
visit-invoice = Invoice
visit-make-invoice = Make an invoice

earnings-title = Earnings
earnings-empty = No invoices yet
earnings-empty-why = Make one from a visit, or here. What was paid shows up month by month.
earnings-month = This month
earnings-owed-now = Unpaid
earnings-chart = What came in each month
earnings-chart-why = Tap a month for its report.
earnings-invoices = Invoices
earnings-open = Unpaid
earnings-drafts = Not sent
earnings-paid = Paid
earnings-all = All
earnings-search = Client or number
earnings-export = Export payments
earnings-export-why = A table of every payment in this time, for a spreadsheet or whoever does your taxes.
earnings-remind = Remind me of unpaid invoices
earnings-remind-why = On this device, on the morning after the last day to pay.
earnings-remind-refused = This app isn't allowed to remind you. Turn on notifications for it in the device's settings.

report-title = Report
report-period-title = Time
report-taken = Came in
report-ways = How clients paid
report-items = What you invoiced
report-nothing = Nothing came in

invoice-nameless = Your own name and address aren't on it yet.
invoice-nameless-button = Add them
invoice-changed = It has changed since you sent it. Send it again.
invoice-work = Work
invoice-no-lines = Nothing on it yet
invoice-add-title = Add to the invoice
invoice-payments = Payments
invoice-paid-why = Tap a payment to correct it or to give money back.
invoice-details = Details
invoice-page-title = As your client gets it
invoice-client = Client
invoice-number-title = Number
invoice-on = Date
invoice-due-title = Pay by
invoice-no-day = No day
invoice-note-title = Note on the invoice
invoice-note-example = Thank you. See you next year.
invoice-copy = New invoice like this one
invoice-cancel = Cancel invoice
invoice-cancel-why = Nobody owes anything for it any more. It stays in your list with its number and its payments.
invoice-cancel-yes = Cancel invoice
invoice-restore = It counts after all
invoice-delete = Delete invoice
invoice-delete-why = It goes from all your devices, and can't be brought back.
invoice-delete-yes = Delete invoice
invoice-keep = Keep it

items-search = Find
items-own = Something else
items-off = Discount

line-title = On the invoice
line-comes-to = Comes to
line-text = What it is for
line-text-example = Piano tuning
line-each = Price
line-count = How many
line-amount = Amount
line-off-kind = Take off
line-off = Discount
line-taxed = Taxed
line-keep = Add to your prices
line-remove = Take it off

nudge-title = Ask for the payment
nudge-share = Send it with the invoice

pay-title = Take payment
pay-what = What for
pay-open-invoices = Or for one of these
pay-total = To pay
pay-now = Paying now
pay-tip = Tip
pay-way = Paid by
pay-note = Note, like the check's number
pay-given = Cash you were given
pay-code = Code that opens Venmo with the amount filled in
pay-code-how = Your client points their phone's camera at this. Venmo opens with the amount filled in.
pay-venmo-why = This app can't see your Venmo account. Look there that the money has come before you mark it as paid.
pay-send-link = Send a link instead
pay-undo = Undo
pay-receipt = Send receipt
pay-close = Done

payment-fee = Fee
payment-fee-why = What Venmo or your card reader kept of it, for your reports.
payment-remove = Remove this payment
payment-remove-why = Remove one that never came, like a check that wasn't good. The invoice is unpaid again.

refund-title = Give money back
refund-way = Given back by
refund-why = This only notes it. Hand the money back yourself, or send it in the app it came through.
refund-note = Why
refund-note-example = The string broke again

prices-title = Your prices
prices-why = One tap puts them on an invoice.
paying-title = Getting paid

shop-title = Your business
shop-no-prices = No prices yet
shop-add-price = Add a price
shop-currency = Currency
shop-you = On your invoices
shop-you-why = This stands at the top of each invoice.
shop-name = Name
shop-address = Address
shop-phone = Phone
shop-email = Email
shop-venmo-title = Venmo
shop-venmo = Your name on Venmo
shop-venmo-example = @your-piano-service
shop-venmo-why = Your invoices get a code and a link that open Venmo with the amount filled in. Venmo keeps a fee from payments for work.
shop-venmo-wrong = Names on Venmo have only letters, digits, hyphens and underscores.
shop-venmo-business = This is a business profile
shop-venmo-business-why = Venmo takes payments for work on a business profile. On a personal one your client has to mark it as a purchase, so your invoices ask them to.
shop-venmo-try = See that it opens your profile
shop-tips-title = Tips
shop-tips = Offer
shop-tips-why = Shown when you take a payment. They are worked out before tax, and aren't part of the invoice.
shop-paying = On your invoices
shop-terms = Time to pay
shop-how-to-pay = Other ways to pay
shop-how-to-pay-example = By check to my name, or cash at the visit
shop-how-to-pay-why = Stands on each invoice in your own words.
shop-tax = Tax
shop-tax-why = Leave it at 0 if you don't charge tax. It is added to your prices, and a change counts for new invoices.
shop-tax-rate = Rate
shop-percent = %
shop-tax-name = What it is called
shop-tax-name-example = Sales tax
shop-tax-number = Your tax number

price-title = Price
price-usual = This is what a tuning costs
price-usual-why = The invoice of a tuning starts with it.
price-remove = Remove this price

## The first question: who the app is for

welcome-question = How will you use OpenTuner?
welcome-why = Piano owners and technicians each get an app of their own.
welcome-owner = I own a piano
welcome-owner-why = See how your piano is doing, check it yourself and reach your technician.
welcome-tuner = I'm a technician
welcome-tuner-why = Tune pianos, keep their history and run your business.
# Buttons in Settings, while nothing is saved yet.
role-owner = I own a piano
role-owner-why = For someone whose piano is tuned by a technician. You can change it while nothing is saved here.
role-tuner = I tune pianos
role-tuner-why = For technicians. You can change it while nothing is saved here.

## The owner's side: their piano as their technician shares it. "Technician" is the person who tunes it

home-piano = Piano
home-join = Connect
home-join-why = To the technician who tunes your piano
home-check = Check my piano
home-ask = Ask for a visit
home-hear = Hear the difference
home-call = Call
home-to-pay = To pay
# Above the day of the last tuning, and above that of the next.
home-last = Last tuned
home-next = Next visit
home-news = From your technician
home-no-ways = They haven't shared a number or an address
own-visits-empty = Your tunings and checks will be here
own-invoices-empty = No invoices
own-visit-told = From your technician
own-visit-tuning = The tuning
own-invoice-venmo = Pay with Venmo
own-invoice-pdf = Save as PDF
own-invoice-how = How to pay
hear-curve = Every key, before and after
photo-shared = Show it to the owner
photo-shared-why = The owner sees this photo in their own app.

## An owner asks for a visit

ask-why = Your technician sees this in their app. They'll call or write to agree on a time.
# What the visit is for. One short word each, they stand beside each other.
ask-tuning = Tuning
ask-repair = Repair
ask-question = Question
ask-day = A day that suits you
ask-any-day = Any day
ask-text = What should they know?
ask-text-example = A sticking key, a move, new humidity
ask-send = Send
ask-before = Asked before

## An owner takes up an invitation

join-link = Invitation
# Shows what an invitation looks like.
join-link-example = https://…/#join=…
join-why = Your technician sends it by text or email. Copy the whole link and paste it here. You'll sign in once, so that only you can see your piano.
join-go = Connect
join-leave = Disconnect
join-leave-why = Your technician can't share anything new with you then, and gets no more checks. What is on this device stays.
join-leave-yes = Yes, disconnect
join-stay = Stay connected

## A technician shares a client's pianos with them

sharing-title = Share with the owner
sharing-what = They see their pianos, the tunings, photos and notes you share, and invoices you handed over. They never see your own notes, your inspections, other clients or your earnings.
sharing-details = Add a phone number or email
sharing-link = The invitation
sharing-link-why = It works once, for one person. Send it only to them.
sharing-end = Stop sharing
sharing-end-why = They won't see anything new, and their checks don't reach you any more. What is on their device stays there.
sharing-end-yes = Yes, stop sharing
sharing-keep = Keep sharing

## What an owner sent, for the technician

letter-day = Day of the visit
letter-done = Done with it
letter-answer = Answer them
letter-answer-why = Once you set a day, they see it in their app.
