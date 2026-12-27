# Running a server

The apps work without one. A server keeps one tuner's pianos the same on all of their devices. This is how to put it on Kubernetes with
Flux or Argo CD. To try it on your own computer instead, see [backend/README.md](../backend/README.md).

## What runs

| Part | Image | Asks for |
|---|---|---|
| The service, and its worker | ours, on scratch | 128 MB |
| The front: accounts | ours, on scratch | 24 MB |
| The web app | ours, on scratch | 24 MB |
| SpiceDB | its makers' own | 96 MB |
| PostgreSQL, 5 GB of disk | CloudNativePG's own | 192 MB |

Two Services are meant to be reached from outside, at one https address: the phone apps take nothing else. `/api`, `/accounts` and `/dex` go to
`opentuner-front`, port 80, and everything else to `open-piano-tuner-web`, port 80. For the phone apps alone, `opentuner-front` is enough. The
cluster needs CloudNativePG and cert-manager, and people sign in at a provider you have already, such as
[Kanidm](https://kanidm.com).

**Our image** is built from `backend/server.Containerfile` by the Server image workflow: with Red Hat's hardened Go, onto an empty image.
Before it counts, the workflow starts all of this and a Kanidm on a Kubernetes of its own and plays two devices against it
(`backend/cluster/try.sh`).

**New versions**: what passed on `main` is published, and the branch `deploy/server` gets the files for Kubernetes with exactly that image in
them. A cluster that follows the branch keeps itself up to date. The branch's history says what ran when, and reverting a commit there
takes a version back, as long as the tables didn't change in between.

## The web app

`apps/web/cluster` is its part of the files, and the Web image workflow builds its image from `apps/web/image.Containerfile`: the built app, and
a small program that hands it out with the headers a browser wants to see before it lets a page listen, take pictures and run the core.
Before an image counts, a browser opens it, listens, gets a newer version while it is open, and starts again without a connection.
It goes to `deploy/server` like the server's image, each without touching the other's.

- **Which server it belongs to**: the app asks its own address for `/.well-known/openid-configuration`. If a sign-in provider's answer is there, that
  address is its server, and nobody has to type it. If not, it works on its own, as everywhere else.
- **Offline**: once it was opened, it is on the device whole.
- **A newer version** is fetched in the background. A window that is open moves to it when the app has just been opened, or when
  nobody touched it for half an hour, it doesn't listen and nothing is open over the tab (`apps/web/src/update.ts`). Everything is saved by then.

## Where things go

- **This repository**, `backend/cluster/base`: everything that is the same everywhere. `backend/deploy/` is Stego's part of it, generated.
  Point Flux or Argo CD at that folder on the branch `deploy/server`.
- **Your own private repository**: the ConfigMap of `backend/cluster/example`, which says where people sign in, how the address reaches
  the cluster, the backups, and the secrets in whatever form your cluster takes them. When the ConfigMap is applied apart from the base,
  give it exactly the name `opentuner-sign-in`.

## Secrets

All are made up at random. In a database address, `<password>` is letters and digits, and every address ends in
`@opentuner-postgres-rw:5432/<database>?sslmode=verify-full&sslrootcert=/run/opentuner/database-ca/ca.crt`.

| Secret | Key | What |
|---|---|---|
| `opentuner-database` | `url` | `postgres://opentuner_runtime:<password>`, database `opentuner` |
| | `worker-url` | the same for `opentuner_worker` |
| `opentuner-database-owner` | `url` | the same for `opentuner_owner` |
| `opentuner-database-relay` | `url` | the same for `opentuner_relay` |
| `opentuner-database-spicedb` | `url` | the same for `spicedb`, database `spicedb` |
| `opentuner-spicedb` | `preshared-key` | 48 letters and digits |
| `opentuner-query-cursor` | `key` | 32 characters or more |
| `opentuner-accounts` | `key.pem` | `openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048`. A new one signs every device out. |

`prepare` sets the passwords in PostgreSQL to what these addresses say, each time SpiceDB's pod starts. After changing one, restart all of
`opentuner-spicedb`, `opentuner`, `opentuner-worker`.

## Signing in

The apps know one address, this server's, and open `/dex/auth` there. The server sends them on to the provider's own sign-in page, so
nobody has a password here. The apps have no secret either: at the provider they are one **public client**, and every sign-in carries a
proof of its own (PKCE, S256).

| At the provider | |
|---|---|
| Scope | `openid` |
| Return address, for the phone apps | `opentuner://signed-in` |
| Return address, for the web app | `https://<your address>/`, if this server has it |
| Who gets in | the people or the group you let use this client |

For **Kanidm**, `backend/cluster/example/kanidm.json` makes the client and a group, `piano_tuners`. Put it in the folder that `migration_path`
names in Kanidm's `server.toml`. By hand it is:

```sh
kanidm group create piano_tuners
kanidm group add-members piano_tuners <person>
kanidm system oauth2 create-public open-piano-tuner "Open Piano Tuner" https://<your address>/
kanidm system oauth2 add-redirect-url open-piano-tuner opentuner://signed-in
kanidm system oauth2 update-scope-map open-piano-tuner piano_tuners openid
```

The issuer is then `https://<Kanidm's address>/oauth2/openid/open-piano-tuner`. Phones and the server's pods both have to reach it, with a
certificate that everybody knows. Another OpenID Connect provider works too when its userinfo answer holds `iss` and `aud`.

Everyone in the group gets an account of their own, empty at first, and sees only their own pianos. The accounts go by the provider's id
for a person, so after a change of provider everyone starts with an empty one.

Taking someone out of the group stops their next sign-in. A device that is signed in already stays so while it is used, and for 180 days
after. Only a new `opentuner-accounts` key ends that, for all devices at once.

## Backups

A device keeps all of its pianos itself, so losing the server loses nothing that is still on a device. What only the server has is what a
lost or replaced device sent. The base sets up no backup: add one to the `opentuner-postgres` cluster in your overlay. PostgreSQL holds
both databases, and the secrets above aren't in it.
