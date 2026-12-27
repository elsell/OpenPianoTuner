# Words

Every word people see is in this folder, one folder for each language, in [Fluent](https://projectfluent.org) files. The core words
what it says itself and sends the screens and the apps the rest, so a language is added here once and is there on the web, iPhone,
iPad and Android, with no connection needed.

Fluent, because each language decides by itself how a sentence bends: how many plural forms it has, where the number goes, whether
two texts become one. The newer standard, MessageFormat 2, has no Rust version yet. Translation tools such as Weblate, Pontoon and
Crowdin read these files as they are.

## Add a language

1. Make a folder named after its [tag](https://www.w3.org/International/questions/qa-choosing-language-tags): `de`, `pt-BR`, `zh-Hant`.
2. Copy the files of `en/` into it and translate what stands after each `=`. Start with `language.ftl`: it has the language's name and
   how it names keys (C, or do; B, or H).
3. Run `npm run generate` in `design/`. It says what can't be right, such as a text that asks for something it isn't given, and how much
   is still missing. A missing text shows in English.
4. Look at it. Set your device to the language, or pick it under Language in Settings.
   Numbers and dates follow the person's own country, so 1,5 in Spain is 1.5 in Mexico.
5. Have someone who tunes pianos in that language read it. Words like *unison*, *stretch* and *setting the pin* have their own names in
   every trade, and a dictionary doesn't know them. Until then the language isn't ready for others.

Spanish (`es`) was written with the words of Spain's training standard for piano tuners (INCUAL, ART635) and of tuners' own pages. No tuner
who speaks it has read it yet.

Nothing else has to change. Numbers, decimal marks, dates and lists follow the language's own rules
([Unicode's](https://cldr.unicode.org)), and a language written from right to left turns the screens around. Drawings, the
keyboard and the arrows for the next key run from low to high, left to right, in every language, as on a piano.

App stores have texts of their own, which aren't here, and What's new comes from the commits and is in English.

## How a file is written

```
# How many strikes were kept.
# $n (Count) - 3
strikes-kept = { $n ->
    [one] { $n } strike kept
   *[other] { $n } strikes kept
}
```

- The comment says where the text stands, and what it is given: its name, its type and an example.
- `{ $n -> ... }` picks by plural form. `one` and `other` are the forms English has. Use those of your language: Polish has `one`, `few` and
  `many`, Japanese only `other`.
- What a text is given can go anywhere in the sentence, or be left out.
- `{ KEY("A4") }` is a key named by a text itself. It comes out as La4 or A4, whichever the person picked. Never write a key out.
- A space at the start or end of a line is dropped. Write `{ " " }` for one that has to stay.

| Type | What it is |
|---|---|
| Key, Note | A key with its octave, or without. Named the way the person picked. |
| Count | A whole number, which can decide the plural form |
| Number | A number, written already with as many decimals as it needs |
| Text | A name someone typed, or a word that is the same in every language |
| Words | Another text |
| List, Series | Several, joined as the language joins them: with "and", or with commas only |
| Day, Date, Time | A moment, written the way the language writes it |
| one of a, b | Which of these it is, to pick the sentence by |

## Add a text

1. Add it to `en/`, in the file of its screen, with a comment for someone who can't see the app.
2. Run `npm run generate` in `design/`. Then
   - a screen names it: `title: sweep-skip`
   - the core says it: `say::sweep_skipped(key)`
   - an app asks for it, when it is in `apps.ftl`: `.words(.close)`

Then add it to the other languages too, and change it in all of them when the English changes. Until then a new text shows in English there,
and a changed one still says the old thing.

Write whole sentences. Never build one from pieces, and never pick a word by its number in code: other languages order and bend them
differently. `npm run check` looks for words left in code.

`screens.ftl` and `apps.ftl` hold what is shown as it stands. `device.ftl` is for the few places the core doesn't reach, such as the
question iPhone asks about the microphone. The core words everything in the other files.

What is saved, synced and exported is the same in every language. A key is a number there, and a choice is its id.

## Two languages that aren't

`en-XA` is English with accents and a third longer, and `ar-XB` is English written from right to left. The generator makes both. A
device that asks for one of them gets it, and nobody else sees them: `navigator.languages` in a browser, `-AppleLanguages "(ar-XB)"` in
Xcode, `--es language ar-XB` on Android. The Review workflows photograph the apps in both. In `en-XA` every text stands between
brackets, so a missing bracket is a text that was cut off, and one without any was written in code.
