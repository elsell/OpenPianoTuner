# Backend

The optional account side of OpenTuner. The apps do everything without it. With an account, a tuner's own devices keep the same
pianos.

## Run it

You need Docker, Go 1.26.12 or later, OpenSSL and Python 3, and Rust for the check.

```sh
./dev.sh up      # builds and starts everything
./dev.sh check   # plays two devices of one tuner, an owner and a stranger against it, first with scripts and then with the app's real core
./dev.sh logs
./dev.sh stop    # keeps the data
./dev.sh reset   # deletes the data and the secrets
```

`end_to_end.txt` is a run of the check. Every secret is made up at the first start and kept in `.dev/`, which git ignores.

`up` prints the addresses to open in a browser and to type into the app as the server address. One address has it all, on
`localhost` and on the local network: the web app at `/` (once `npm install && npm run build` ran in `apps/web`), the service at
`/api/v1`, and where to sign in at `/.well-known/openid-configuration`. The parts themselves listen on 127.0.0.1 only.

**Signing in** works on this computer only, because Kanidm has one address and here that is `localhost`. The web app has to be at
`https://localhost:8443` for it. **On a phone on the same network** the web app works without signing in: open the `https` address and
accept the warning once, since the certificate was made on your computer.

These are development settings. [docs/server.md](../docs/server.md) is about a real server.

| Part | What it does | Memory |
|---|---|---|
| The service | Made by [Stego](https://github.com/910-software-solutions/stego) from `service.yaml` and `authz/schema.zed`. The API, and the worker that tells SpiceDB who owns new rows. | 55 to 75 MB |
| `prepare/` | Makes the roles, the databases and an operator's grant, which Stego leaves to whoever runs it, then ends. | |
| `dev/` | Puts all of it at one address, as the ingress of a real server does. Only for development. | |
| PostgreSQL | The data, and SpiceDB's | 150 to 200 MB |
| SpiceDB | Who may see what | 45 to 70 MB |
| Kanidm | Sign-in, with two test tuners, someone who isn't let in, and an operator. A real server uses the provider its people have. | |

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

**Signing in**: the app reads `/.well-known/openid-configuration` at the server's address, which is the provider's own answer, and then
deals with the provider itself: the code flow with PKCE, as the client `open-piano-tuner`, for the scope `pianos`. The service takes the
provider's access token as it is. The refresh token gets the next one, once each time, and how long that goes on is up to the provider.
When it ends, the app asks for a sign-in, and what wasn't sent yet waits on the device until then.

**Each tuner's tenant** in Stego has the id that the provider gives them, the token's `sub`. For someone new, `PUT /libraries` answers `403`
and the app asks for their tenant with `POST /stego/my-tenants`. Stego doesn't have that route yet, so for now an operator opens the
tenant, as `open_tenant` in `end_to_end.py` does.

The API's OpenAPI document is at `/api/v1/openapi`.

## Where an owner and their technician meet

In the service above everyone has a tenant to themselves, and nothing in one can be seen from another. So what a piano's owner and their
technician have for each other goes through a second service, `portal/`, at `/portal/v1`. Everyone who signs in with the app is in one tenant
there, and SpiceDB alone decides who sees what. It never holds a technician's own records.

- **A link** joins two people. The owner makes it, with the technician and the code from the invitation. Both see it, and either ends it.
- **Pages** are what the technician's app made for this owner: `home`, `strikes/<visit>`, `sound/<strike>` and `image/<photo>`, each with a
  `rev` to tell whether it changed. Only the technician writes them.
- **Letters** are what the owner sent: `check/<visit>` with its parts, and `wish/<id>`. Only the owner writes them. The technician's app
  takes them in and then deletes them.

Both apps look once a minute while they are open. A link is taken as ended when it has been gone for two minutes. Whoever ends one deletes
what is under it first, because Stego leaves the children of a deleted row.

`portal/meeting.py` plays an owner, a technician and a stranger against it, and the core's `owner` example does the same with two real apps.
It has its own SpiceDB, since one SpiceDB takes one service's schema. `prepare everyone` opens the tenant and lets everyone who signed in make
links in it, which Stego has no way to declare. The files for Kubernetes don't have the portal yet.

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
