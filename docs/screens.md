# Newer screens without a new version

Most screens and every word can change on people's phones without a new version of the app. Nobody has to do anything for it, and
nobody has to wait for Apple or Google.

## What can change

| | With a pack | Needs a new version |
|---|---|---|
| Wording, everywhere, in every language, and new languages | yes | |
| Order, grouping, controls and layout of the screens without `live: true` | yes | |
| Sweep, Tune, Check, Octave, Client, Self-check and Recording, other than their words | | yes |
| A new screen, a new kind of control, a new icon or drawing | | yes |
| What a button does, how strikes are heard, the tuning math | | yes |

A pack can only say what the app already knows. So it can move a setting, explain it better or take it away, and it can't add one
that the app has never had.

## How to change a screen

Change `design/screens/` or `words/`, run `npm run generate` in `design/`, and push to `main` with a commit as docs/releases.md asks. The
Screens workflow signs a pack and puts it on the branch `screens`, a minute or two after the push, for every app it fits. When that is
all there is to send, the Deliver workflow builds no app. Otherwise everything goes out in a new version too, as always.

Taking a change back is a change too: `git revert`, and push.

## What the app does with it

`core/crates/app/src/packs.rs` decides all of this, for the three apps alike.

1. It looks for a newer pack at the start and every six hours, in the background and never while it listens. No screen waits for that.
2. A pack is one file with every screen that isn't live and all words. It is taken whole or not at all.
3. It counts only when
   - it is signed with our key,
   - it `fits`: it was made for exactly the components, values, actions, icons, live screens and texts that this app has,
   - it isn't older than the app, or than a pack the app had before.
4. It takes over between jobs: no strike for an hour, no microphone, nothing open, and nothing touched since the start or for half an hour.
5. Then it is there for good, also without a connection, until a newer pack or a new version of the app replaces it.

**When something is wrong with a pack,** the app goes back to the screens it came with, and never takes that pack again. That happens when
an app can't read a screen, and when the app closes twice while a pack is being shown for the first time.

**What it says about people:** nothing. The app asks GitHub for a file, without an account, a name or a cookie. Like every web server,
GitHub sees the address the question comes from.

## The stores

A pack is a description and holds no code, which is what both stores ask for: Apple's guideline 2.5.2, and Google's policy on
device and network abuse. Apple also wants no hidden features (2.5.19) and wants to be told what changes (2.3.1). So a pack can't switch on
anything that the reviewed app doesn't show somewhere, and the notes for App Review should say:

> Screen layouts and texts can be updated as signed data files. They contain no code, and can only arrange controls and features that are already
> in the reviewed app.

A pack must never change what the app is for, what it costs or what it collects.

## The key

Packs count only when they are signed. The key is a secret of the repository, `SCREENS_SIGNING_KEY`. Without it no packs are made, the apps
ask for none, and every change goes out as a new version. How to make it is in [accounts.md](accounts.md).

Whoever has the key and can write to the branch `screens` can change what the apps show. If it gets into the wrong hands or is lost, make a new one and
send out a new version: apps trust only the key they were built with.
