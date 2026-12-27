# Open Piano Tuner

A piano tuning instrument for the web, iPhone, iPad and Android. It listens to a piano, measures how stiff each of its strings
is, works out a tuning curve for that piano, and guides every string onto it. It works with no account and no connection.

This is early work. [Releases](https://github.com/elsell/OpenPianoTuner/releases) says what each version brought.

## How it fits together

| Folder | What it is |
|---|---|
| `design/` | Every colour, component and screen, written once. The code the apps are compiled from is generated here. |
| `words/` | Every word people see. A [new language](words/README.md) is added here, once for all three apps. |
| `core/` | Everything the app does, in Rust: hearing strikes, tuning maths, saved pianos and drawings. |
| `piano-years/` | Serial numbers of pianos and the years they were built, for more than 200 makers. |
| `apps/web` | Vue |
| `apps/ios` | SwiftUI, for iPhone and iPad |
| `apps/android` | Kotlin and Jetpack Compose, for phones and tablets |
| `backend/` | Optional accounts and sync, built with [Stego](https://github.com/910-software-solutions/stego) |

One core does the thinking for all three apps, one set of screen files says what is on every screen, and each app draws them with
its own platform's controls. An app has no screens or styles of its own, so the three can't drift apart. More in
[docs/architecture.md](docs/architecture.md).

## Run the web app

You need Node 22.18 or later and Rust.

```sh
cd apps/web
npm install
npm run dev
```

It prints an address for this computer and one for your local network.
