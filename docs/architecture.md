# How OpenTuner is built

## The rule behind it

Anything decided twice will one day be decided differently. So each decision has one home:

- **What the app does** is in `core/`: hearing, maths, saved data, rounding, and the live drawings.
- **What the app says** is in `words/`, in every language ([words/README.md](../words/README.md)).
- **What a screen holds** is in `design/screens/`.
- **What a component is** is in `design/catalogue.yaml`, and **what it looks like** is in `design/tokens.yaml`.
- **How a platform draws a component** is in that app, in its own native controls. That is all an app contains, along with the
  microphone, sound, storage and sharing.

`npm run generate` in `design/` checks all of it and writes Swift, Kotlin, TypeScript and Rust. What it enforces:

- A screen can only use components, state, actions, icons and drawings that exist, with the right types. Otherwise it fails.
- There is no way to write a colour, a font size or a margin in a screen.
- Each app draws components with an exhaustive switch, so one that can't draw a component doesn't compile.
- The core has to fill every value a screen can show, and handle every action, or it doesn't compile.
- App code may not name a colour or size itself, and no code may hold words for people: `npm run check` looks for both.
- A text can only ask for what it is given, in every language.
- Nothing ships that no screen uses.

## A frame

1. The app hands sound to `core.hear` and touches to `core.act`, on a background thread.
2. About 60 times a second it calls `core.tick`. Back come the values that changed, the pictures that are showing, and things only
   the app can do: save a record, start the microphone, play a sound, open a sheet, ask a server.
3. The app puts changed values in its live state. Only the controls that read them are drawn again. Pictures are lists of simple
   strokes (`core/crates/app/src/ink.rs`), drawn on the platform's own canvas.

The core has no clock, files, network or threads. The app stores records by key and gives them all back at the next start, but for
sounds and photos. Those are files, kept under `sound/` and `image/`, and the core asks for one with **Load** when it needs it.

## Languages

The device says which languages the person wants, and Settings can pick another. The core chooses, and sends the texts of the screens
and apps with the first tick, and again when that changes. It keeps what it has to say as a text's name and what goes into it
(`Say`), and words it only when it is shown, so a new language counts at once for everything on screen. How keys are named (C, do, or H
for B) is a setting beside it. Saved records, sync and exports know keys by number and choices by id, and never change with the language.

## Accounts and sync

The app is whole without an account. Signing in keeps a tuner's own devices in step, and all of that is in the core too:
`core/crates/app/src/sync.rs` decides what to ask the server next, `sign_in.rs` signs in, and `store.rs` says what is shared and which
of two versions counts. An app adds four small services:

- **Fetch**: ask a server this and hand back the status and body with `answered`, or no status when nothing came back.
- **SignIn**: show this page in the device's own browser and hand back the address it returns to with `came_back`.
- **SaveSecret** and **DeleteSecret**: keep a text where the device keeps passwords, and give it back at the start with the records.
- `metered`: say whether the connection costs by the amount, on devices that can tell.

Signed in, the server keeps everything a device does. Only what makes no sense elsewhere stays: the sign-in, which piano is open, and what
this one device may do (`LOCAL` in `store.rs`).

- **Records** go through the log of changes. Each setting is a record of its own, so two devices can each change another one.
- **Files** don't, because the log never forgets (`files.rs`). Each sound and photo is a row on the server with one file, written once.
  Deleting a strike or a photo deletes that row, so nothing of it is left there. Files go one by one beside the log, wait for Wi-Fi unless
  the person lets them use mobile data, and are asked for again whenever an answer got lost.
- **On another device** photos and the sounds of the open piano's last two visits come by themselves, all others when they are played or
  exported. So a new phone doesn't have to hold years of sound.
- **Offline** nothing changes: what a device made or fetched is on it, and what waits has a note of its own that survives a restart.
- `cargo run --release -p opentuner-app --example storage` in `core/` plays two devices against a made-up server with a bad line.

The server has to offer this for files, below a library. Without it an app keeps them to itself and says so.

| Request | Answer |
|---|---|
| `GET files?pageSize=1` | 200 when it keeps files at all, else 404 |
| `PUT files` with `{"name": "sound/<id>"}` | 200 or 201 with the row, made if there was none: `{"id": …, "content": {"state": "empty" or "ready"}}` |
| `PUT files/<row>/content` | The file, `audio/flac` or `image/jpeg`. 413 when there is no room left |
| `GET files/<row>/content` | The file |
| `DELETE files/<row>` | The row and its file are gone |

Sounds are FLAC (`flac.rs`), which loses nothing: a strike takes about 45 KB, and a recording for training about 1 MB a minute.

Account, in Settings, has the server's address, since anyone can run one ([backend/README.md](../backend/README.md)). An address for everyone would
go into `SERVER` in `sync.rs`.

What decides where a piano's keys should be (A4, curve, temperament, pitch raise) is in that piano's record. The app's settings hold only
what new pianos start with, so changing them moves no target.

## How the screens hang together

`design/screens/app.yaml` names the **areas** of the app, each with tabs of its own. One shows at a time.

- **business** is where the app opens: Today, Clients, Pianos and Earnings.
- **tuning** is a tool inside it, with the tabs Sweep, Tune, Check, Octave and Client. It opens from Today, a piano or a visit. Its
  `leave` button leads back to the visit that the tuning belongs to, or to Today when nothing was done.

- **owner** is all that someone sees whose piano is tuned by a technician: Home, Visits and Invoices. They see none of the other areas,
  and a technician never sees this one (`Whose` in `business/portal.rs`).
- **welcome** is the question a new app asks first. An area with one tab shows no row of tabs.

A visit is what everything hangs on: the tuning, the notes, the inspection, photos and the invoice. So its page leads to all of them.

A screen `opensAs` a `page`, which stands in its tab's place with a way back, or a `sheet` over it. A page is a place to be in, such as a
client or a visit; a sheet is something to finish or put away, such as a form. Over an area with a `leave`, pages open as sheets
too, so the instrument stays where it is. The apps keep one line of open screens for all tabs, and picking a tab ends it, because the
core looks at one client, one piano and one visit at a time (`Desk` in `business/mod.rs`).

The core decides where each step leads (`business/today.rs`). Leaving the tuning turns the microphone off, and coming back to the same visit
soon turns it on again. Whoever closed the app in the middle of a tuning is there again when it opens.

A new part of the app is a new area: name its tabs in `app.yaml`, and let the core show one of them with `show_tab`.

## Clients, visits and money

All of it is in `core/crates/app/src/business/`, one kind of record for each thing: a client, a piano's card, a visit's inspection, a
photo, an invoice, its lines, a payment. They are shared between a person's devices like pianos are, and the activity log is a list of
records too, so nothing is only counted.

- **Photos**: the app hands in a small JPEG without the place it was taken at. Its pixels are a file of their own under `image/`.
- **Money** is whole coins, never a number with a fraction. An invoice keeps the prices and the tax it was made with. The app only keeps
  track, and moves none.
- **Invoices** are PDFs that `pdf.rs` writes itself, so all apps make the same one, without a connection. The page on the screen is drawn
  from the same marks (`page.rs`).
- **Payments** are noted by the person (`pay.rs`), money given back too, as one of its own below nothing. For Venmo the app only writes a
  link with the amount in it, as a code and in messages. It never hears whether money came, so it never says so.
- **Reminders**: `due.rs` says who is due when, and tells the device all of the coming year's reminders with **Remind**. The phone shows
  them by itself. A web page can't once it is closed, so it shows no switch for them.

## Owners

A new app asks who it is for, a technician or a piano's owner, and keeps the answer in `role`. Whoever has records from before is a
technician and isn't asked. `design/screens/app.yaml` has the tabs of each side, and the core turns an app to its side with **ShowTab**.

An owner's app is the same core with other screens. It holds a copy of what their technician's app hands over, in the same records, so it
all works without a connection: the drawings, the sound and the PDF are made on their own device.

- **What an owner sees** is decided in one place, `core/crates/app/src/business/pages.rs`: their own details without the note, their
  pianos, tunings and checks, the note and the photos meant for them, and invoices that were handed over. Service notes, inspections,
  prices, times, other clients and earnings are never put on a page, and so never leave the technician's devices.
- **How they connect**: `sharing.rs` makes an invitation, a link with the server, the technician and a code that nobody can guess. The
  owner takes it up and signs in once (`own.rs`). The technician's app answers only a link with a code it gave out.
- **What goes back**: a check with its strikes and sounds, and a wish for a visit. Both wait on the owner's device until there is a
  connection and go by themselves. `portal.rs` is that line between the two, and says what to ask next, at most one thing at a time.

## The maths

What a string is off by, and where it should be, comes from `core/crates/math`: whole numbers only, and proven in Lean about that very
code. `core/proofs/README.md` says in plain words what is proven, what isn't, and how to check it again. So nothing in
`core/crates/math/src` changes, not even a comment, without the proofs.

- `core/crates/find` proposes the best-fit curves and says how loud each partial is, in ordinary decimals. It isn't proven; `math` checks
  or finishes what it proposes, and does the searching for Least roughness and Tightest partials itself.
- `core/crates/tuning` is the only door to both. It also works out how stiff the strings are, hears octaves and reads the last tuning.
- `core/crates/dsp` hears strikes and `core/crates/app` is everything a screen shows.

While the curve isn't locked, it is worked out from the strikes, one method at a time. Locking finishes every method's curve and saves
the numbers with the piano. A locked curve is never worked out again, so no later strike, setting or version of the app can move it.
A method that can't be worked out for a piano's strings gives way to the usual one, and the Methods screen says so.

## Screens from a server

All screens ship inside the app and work offline from the first launch. The words, and the screens without `live: true`, can also
change later, by a signed pack that the core fetches, checks and applies between jobs ([screens.md](screens.md)). Screens marked
`live: true` listen to the piano, so their layout only changes with an app release.

## Layout

A screen never asks what device it is on. `split` puts its two parts side by side when the window is at least 700 points wide, or
when it is wider than it is tall and under 500 points tall; otherwise one above the other. `layout: fixed` fits the window without
scrolling, `form` is the platform's grouped form, and `scroll` scrolls. In a `fixed` screen, `grow` shares out the spare height. What a
`form` or `scroll` screen lists under `top` stays in sight while the rest scrolls under it.
