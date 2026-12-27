# Working on OpenTuner

- Read docs/architecture.md first. One home for each decision: behaviour and rounding in `core/`, every word people see in `words/`, screens and tokens in `design/`, native drawing in each app.
- Never edit generated files. Change `design/` and run `npm run generate` there.
- No colours, sizes or screen-specific code in the apps. If a screen needs something new, add it to the catalogue and draw it in all three apps.
- Tests only where the maths matters: the core's readings and curves. No snapshot or UI test suites. Look at the apps instead: the Review workflow photographs them.
- Never commit recordings of a real piano, anything derived from them, or secrets.
- No words for people in code, and no sentences built from pieces: words/README.md says how a text is added. Add or change it in every language there, not only in English.
- Plain words in the interface, in sentence case. No jargon a tuner wouldn't use.
- Word commits as docs/releases.md asks. They become the version and the changelog, so write the release notes for a tuner.
