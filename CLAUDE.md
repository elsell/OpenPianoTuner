# Working on Open Piano Tuner

- The app is called Open Piano Tuner, and `openpianotuner` in code. Never leave the piano out of its name: another app is called that. `node tools/names.mjs` checks it, and lists the few places that have to keep the old name.
- Read docs/architecture.md first. One home for each decision: behaviour and rounding in `core/`, every word people see in `words/`, screens and tokens in `design/`, native drawing in each app.
- Never edit generated files. Change `design/` and run `npm run generate` there.
- No colours, sizes or screen-specific code in the apps. If a screen needs something new, add it to the catalogue and draw it in all three apps.
- Tests only where the maths matters: the core's readings and curves. No snapshot or UI test suites. Look at the apps instead: the Review workflow photographs them. `tools/pictures.sh` lists the pictures, `tools/pictures.sh <branch>/<name> <folder>` fetches a set. They go after three days. Never push pictures to a branch: every clone, the server's included, would download them.
- Never commit recordings of a real piano, anything derived from them, or secrets.
- No words for people in code, and no sentences built from pieces: words/README.md says how a text is added. Add or change it in every language there, not only in English.
- Plain words in the interface, in sentence case. No jargon a tuner wouldn't use.
- Word commits as docs/releases.md asks. They become the version and the changelog, so write the release notes for a tuner.
- Pin every container image and every GitHub action by its SHA, with the readable version beside it: `name:1.2.3@sha256:…`, `uses: owner/action@<commit> # v1.2.3`. Never use or publish `latest`. `node tools/pins.mjs` checks it, and Dependabot offers newer ones.
