# How OpenTuner is built

## The rule behind it

Anything decided twice will one day be decided differently. So each decision has one home:

- **What the app does** is in `core/`: hearing, maths, saved data, wording, rounding, and the live drawings.
- **What a screen holds** is in `design/screens/`.
- **What a component is** is in `design/catalogue.yaml`, and **what it looks like** is in `design/tokens.yaml`.
- **How a platform draws a component** is in that app, in its own native controls. That is all an app contains, along with the
  microphone, sound, storage and sharing.

`npm run generate` in `design/` checks all of it and writes Swift, Kotlin, TypeScript and Rust. What it enforces:

- A screen can only use components, state, actions, icons and drawings that exist, with the right types. Otherwise it fails.
- There is no way to write a colour, a font size or a margin in a screen.
- Each app draws components with an exhaustive switch, so one that can't draw a component doesn't compile.
- The core has to fill every value a screen can show, and handle every action, or it doesn't compile.
- App code may not name a colour or size itself: `npm run check` looks for it.
- Nothing ships that no screen uses.

## A frame

1. The app hands sound to `core.hear` and touches to `core.act`, on a background thread.
2. About 60 times a second it calls `core.tick`. Back come the values that changed, the pictures that are showing, and things only
   the app can do: save a record, start the microphone, play a sound, open a sheet.
3. The app puts changed values in its live state. Only the controls that read them are drawn again. Pictures are lists of simple
   strokes (`core/crates/app/src/ink.rs`), drawn on the platform's own canvas.

The core has no clock, files, network or threads. The app stores records by key and gives them all back at the next start.

## Screens from a server

All screens ship inside the app and work offline from the first launch. The settings, methods, help and report screens can later be
updated by a downloaded pack that is checked and applied between jobs. Screens marked `live: true` never can: they listen to the
piano, so they only change with an app release.

## Layout

A screen never asks what device it is on. `split` puts its two parts side by side when the window is at least 700 points wide, or
when it is wider than it is tall and under 500 points tall; otherwise one above the other. `layout: fixed` fits the window without
scrolling, `form` is the platform's grouped form, and `scroll` scrolls. In a `fixed` screen, `grow` shares out the spare height.
