# Releases

Nobody picks a version or writes a changelog by hand. Both come from the commits, each time main moves.

## How to word a commit

Every commit follows [Conventional Commits](https://www.conventionalcommits.org): a kind, a colon, and what it does.

| Kind | For | Next version |
|---|---|---|
| `feat` | something new | 0.**2**.0 |
| `fix`, `perf`, `revert` | something mended, faster or taken back | 0.1.**1** |
| `refactor`, `docs`, `test`, `build`, `ci`, `chore` | what nobody using the app would notice | no release |

The first four say under `Release notes:` what changed, in the words of someone using the app. Those lines, not the subject,
are what the changelog shows.

```
feat(tune): Draw every signal graph and let two fingers zoom it

Release notes:
- Every graph is back on Tune. Swipe from one to the next, and tap one to make it larger.
- Pinch a graph to look closer, and drag to move around in it.
```

A change that breaks something for people gets a `!` before the colon. While the app is at 0.x that counts like something new. It
becomes 1.0 when a person decides so, with a line `Release-As: 1.0.0` at the end of a commit.

The Commits workflow checks this on every branch, and Deliver stops rather than let a badly worded change go out unannounced.
To hear about it before you commit: `git config core.hooksPath tools/hooks`.

## What happens on main

When only screens that aren't live, or words, changed since the last release, no app is built: the change goes to the apps people have as a
signed pack ([screens.md](screens.md)). Its notes stand in What's new under the version they have, and in the changelog of the next
release. Everything else is a release:

`tools/release/plan.mjs` reads the commits since the last tag. If one of them calls for a release, the Deliver workflow

1. builds the apps with the new version and sends them to TestFlight and, once it is set up, Google Play's internal testing,
2. tags the commit and publishes the changelog under [Releases](https://github.com/elsell/OpenPianoTuner/releases),
3. waits until Apple has processed the build, and puts the same changelog under "What to Test" in TestFlight.

The app shows the same notes itself under What's new: behind the gift on Today, and in Settings.

A build made anywhere else calls itself 0.0.0. Running Deliver by hand sends the newest version again, as a new build. If only the
changelog in TestFlight failed, run that one job again.

`node tools/release/plan.mjs` shows what the next release would be.
