# Backend

The optional account side of OpenTuner. The apps do everything without it. With an account, a tuner's own devices keep the same
pianos.

## Run it

You need Docker, Go 1.26.12 or later, OpenSSL and Python 3, and Rust for the check.

```sh
./dev.sh up      # builds and starts everything
./dev.sh check   # plays two devices of one tuner and a stranger against it, first a script and then the app's real core
./dev.sh logs
./dev.sh stop    # keeps the data
./dev.sh reset   # deletes the data and the secrets
```

`end_to_end.txt` is a run of the check. Every secret is made up at the first start and kept in `.dev/`, which git ignores.

`up` prints the addresses to open in a browser and to type into the app as the server address. One address has it all, on
`localhost` and on the local network: the web app at `/` (once `npm install && npm run build` ran in `apps/web`), `/dex/auth`,
which leads to the sign-in page, `/accounts/token`, and the service at `/api/v1`. The parts themselves listen on 127.0.0.1 only, except
Dex, whose sign-in page has to open on a phone too.

**On a phone on the same network**, open the `https` address and accept the warning once: the certificate was made on your computer.
At the `http` address the web app opens, signs in and keeps in step, but it can't listen, because browsers give the microphone only to
`https` and `localhost`.

These are development settings. [docs/server.md](../docs/server.md) is about a real server.

| Part | What it does | Memory |
|---|---|---|
| The service | Made by [Stego](https://github.com/910-software-solutions/stego) from `service.yaml` and `authz/schema.zed`. The API, and the worker that tells SpiceDB who owns new rows. | 55 to 75 MB |
| `accounts/` | Sends the app on to the sign-in page, turns a sign-in into a token the service accepts, opens a tuner's own space the first time, keeps each device signed in, and puts everything at one address. | 11 MB |
| `prepare/` | Makes the roles, the databases and the one grant that Stego leaves to whoever runs it, then ends. | |
| PostgreSQL | The data, and SpiceDB's | 150 to 200 MB |
| SpiceDB | Who may see what | 45 to 70 MB |
| Dex | Sign-in with two test tuners. A real server uses the provider its people have, such as Kanidm. | 10 MB |

## How devices keep in step

The server holds a log and nothing else. A device never edits what is there. It adds a change: "the record `piano/ab12` now looks
like this", or "it is deleted". Records are the ones the app already saves by key, as the same JSON text: `piano/<id>`,
`visit/<id>`, `check/<id>`, `lock/<id>` (a locked curve with its numbers), `times/<visit>`, and `strikes/<change id>` with up to 200 strikes, one a
line. The first lines of `core/crates/app/src/store.rs` list what is shared. Settings, the sound of strikes and recordings for
training stay on their device.

- **Offline**: the device makes up each change's id and keeps the change until it can send it, weeks later if need be.
- **Sending twice**: `PUT` with the same `change_id` stores nothing new. The server refuses to rewrite a change.
- **What's new**: the device reads the log from its bookmark, in the order the changes arrived, only ids first.
- **Conflicts**: a deletion always wins, then the newest edit. This rule is in the app's core, once, for all three apps.
  So an old device's late edit is stored but never brings a deleted piano back. It counts for each strike in a change by itself.
- **Edits that wait**: they are sent before anything that came in is taken over, so none is overwritten unsent.
- **While someone tunes**: nothing about the open piano changes until the microphone is off or they leave Tune and Sweep.
- **Strikes**: a change holds many of them. One request for each of thousands of strikes would be slow. A change can be 900,000
  characters, so a sound clip of 250 KB fits too, as base64. A 14 MB recording doesn't.

`core/crates/app/src/sync.rs` does this in the apps, and `Device` in `end_to_end.py` is the idea of it in about 100 lines. Two things
are easy to miss:

- A new row can only be read once SpiceDB knows it: usually within a second, but after many at once it takes minutes, and not
  strictly in order. So the bookmark stays ten minutes behind, and once a day a device should look at all ids from the start.
- A `409` on a change means "sent a moment ago". Send it again and it answers `200`.

The app opens `/dex/auth` for the code flow with PKCE and asks `/dex/token` for the token, called so after the first provider there
was. `accounts` sends both on to whatever provider the server has. The app then sends the provider's access token to `POST
/accounts/token`. It gets a token for the API that lasts 15 minutes, and a pass that lasts 180 days and gets the next tokens, so how
long a device stays signed in doesn't hang on the provider. Dex, for one, keeps one refresh token for each person and app, so a
second device would sign out the first. One pass can't be taken back alone, only all of them, with a new `accounts.pem`. The API's
OpenAPI document is at `/api/v1/openapi`.

## Change it

Edit `service.yaml` or `authz/schema.zed`, then:

```sh
stego validate && stego apply && stego deps
```

`out/`, `deploy/`, `architecture/`, `Containerfile` and `.stego/state.yaml` are generated and committed. Never edit them. Stego is
pinned in `.stego/config.yaml`; build the same commit with `go build -o stego ./cmd/stego` in a clone of it.

The comment on `record` in `service.yaml` still names the keys as first planned. The list above is right. Correct it with the next real
change, because Stego counts a comment as one too.

Nothing here needs a "fill", which is custom code inside Stego that you have to sign.

## A stronger version, waiting for your signature

`with-fills.patch` moves both rules into the server with two short fills. Many changes go in one request, changes have numbers without
gaps, so a device only remembers the last number, and the server itself drops an edit to something deleted. Its tests pass and it ran
end to end, but Stego won't generate it until the person who owns the project signs it. From the root of the repository:

```sh
git apply backend/with-fills.patch
cd backend
echo "$(git config user.email) $(cat ~/.ssh/id_ed25519.pub)" >> SIGNERS   # the key that git signs with
rm -rf out .stego/state.yaml
stego test
stego fill sign push
stego fill sign pull
stego apply --base <a commit from before backend/ existed>
stego deps
```

Do it before the first real release. After that it is a schema change. `end_to_end.py` then has to use the two new routes,
`changes:push` and `changes:pull`, and so does the core.

What we ran into in Stego is in [STEGO.md](STEGO.md).
