# Backend

The optional account side of OpenTuner. The apps do everything without it. With an account, a tuner's own devices keep the same
pianos.

## Run it

You need Docker, Go 1.26.12 or later, OpenSSL and Python 3.

```sh
./dev.sh up      # builds and starts everything
./dev.sh check   # plays two devices of one tuner and a stranger against it; end_to_end.txt is a run of it
./dev.sh logs
./dev.sh stop    # keeps the data
./dev.sh reset   # deletes the data and the secrets
```

Every secret is made up at the first start and kept in `.dev/`, which git ignores. Everything listens on 127.0.0.1 only. These are
development settings: there is no TLS and Dex forgets sign-ins when it stops.

| Part | What it does | Memory |
|---|---|---|
| The service | Made by [Stego](https://github.com/910-software-solutions/stego) from `service.yaml` and `authz/schema.zed`. The API, and the worker that tells SpiceDB who owns new rows. | 55 to 75 MB |
| `accounts/` | Turns a sign-in at Dex into a token the service accepts, and opens a tuner's own space the first time. | 11 MB |
| PostgreSQL | The data, and SpiceDB's | 150 to 200 MB |
| SpiceDB | Who may see what | 45 to 70 MB |
| Dex | Sign-in | 10 MB |

## How devices keep in step

The server holds a log and nothing else. A device never edits what is there. It adds a change: "the record `piano/ab12` now looks
like this", or "it is deleted". Records are the ones the app already saves by key, as the same JSON text.

- **Offline**: the device makes up each change's id and keeps the change until it can send it, weeks later if need be.
- **Sending twice**: `PUT` with the same `change_id` stores nothing new. The server refuses to rewrite a change.
- **What's new**: the device reads the log from its bookmark, in the order the changes arrived, only ids first.
- **Conflicts**: a deletion always wins, then the newest edit. This rule belongs in the app's core, once, for all three apps.
  So an old device's late edit is stored but never brings a deleted piano back.
- **Strikes**: a change holds many of them. One request for each of thousands of strikes would be slow. A change can be 900,000
  characters, so a sound clip of 250 KB fits too, as base64. A 14 MB recording doesn't.

`Device` in `end_to_end.py` is the whole of it in about 100 lines. Two things in there are easy to miss:

- A new row can only be read once SpiceDB knows it: usually within a second, but after many at once it takes minutes, and not
  strictly in order. So the bookmark stays ten minutes behind, and once a day a device should look at all ids from the start.
- A `409` on a change means "sent a moment ago". Send it again and it answers `200`.

The app signs in at Dex with the code flow and PKCE, sends Dex's access token to `POST /token` of `accounts`, and gets a token for the
API that lasts 15 minutes. The API's OpenAPI document is at `/api/v1/openapi`.

## Change it

Edit `service.yaml` or `authz/schema.zed`, then:

```sh
stego validate && stego apply && stego deps
```

`out/`, `deploy/`, `architecture/`, `Containerfile` and `.stego/state.yaml` are generated and committed. Never edit them. Stego is
pinned in `.stego/config.yaml`; build the same commit with `go build -o stego ./cmd/stego` in a clone of it.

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
`changes:push` and `changes:pull`.

What we ran into in Stego is in [STEGO.md](STEGO.md).
