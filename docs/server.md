# Running a server

The apps work without one. A server keeps one tuner's pianos the same on all of their devices. This is how to put it on Kubernetes with
Flux or Argo CD. To try it on your own computer instead, see [backend/README.md](../backend/README.md).

## What runs

| Part | Image | Asks for |
|---|---|---|
| The service, and its worker | ours, on scratch | 128 MB |
| SpiceDB | its makers' own | 96 MB |
| PostgreSQL, 5 GB of disk | CloudNativePG's own | 192 MB |

It needs one https address, because the phone apps take nothing else, with two paths: `/api` goes to the Service `opentuner`, port 8080, and
`/.well-known/openid-configuration` to the sign-in provider's own answer at that path. `backend/cluster/example/ingress.yaml` does both with
ingress-nginx. The cluster needs CloudNativePG and cert-manager, and people sign in at a provider you have already, such as
[Kanidm](https://kanidm.com).

The portal, through which a client sees their own piano, runs on your computer with `backend/dev.sh` but isn't in the files for Kubernetes yet
([backend/README.md](../backend/README.md#where-an-owner-and-their-technician-meet)).

**Our image** is built from `backend/server.Containerfile` by the Server image workflow: with Red Hat's hardened Go, onto an empty image.
Before it counts, the workflow starts all of this and a Kanidm on a Kubernetes of its own and plays two devices against it
(`backend/cluster/try.sh`).

**New versions**: what passed on `main` is published, and the branch `deploy/server` gets the files for Kubernetes with exactly that image in
them. A cluster that follows the branch keeps itself up to date. The branch's history says what ran when, and reverting a commit there
takes a version back, as long as the tables didn't change in between.

## Where things go

- **This repository**, `backend/cluster/base`: everything that is the same everywhere. `backend/deploy/` is Stego's part of it, generated.
  Point Flux or Argo CD at that folder on the branch `deploy/server`.
- **Your own private repository**: the ConfigMap of `backend/cluster/example`, which says who signs people in, the address and its ingress,
  the backups, and the secrets in whatever form your cluster takes them. When the ConfigMap is applied apart from the base,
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

`prepare` sets the passwords in PostgreSQL to what these addresses say, each time SpiceDB's pod starts. After changing one, restart all of
`opentuner-spicedb`, `opentuner`, `opentuner-worker`.

## Signing in

The apps know one address, this server's. It tells them the provider, and from there on they deal with the provider itself, so nobody
has a password here. The service takes the provider's own tokens. The apps have no secret either: at the provider they are one **public
client** named `open-piano-tuner`, and every sign-in carries a proof of its own (PKCE, S256).

| At the provider | |
|---|---|
| Scope | `pianos`, a name of our own |
| Access tokens | JWTs as RFC 9068 describes them, signed with ES256 or RS256, with the client's name as `aud` |
| Return address, for the phone apps | `opentuner://signed-in` |
| Return address, for the web app | `https://<your address>/`, if this server has it |
| Who gets in | the people or the group you let use this client |

For **Kanidm**, `backend/cluster/example/kanidm.json` makes the client and a group, `piano_tuners`. Put it in the folder that `migration_path`
names in Kanidm's `server.toml`. By hand it is:

```sh
kanidm group create piano_tuners
kanidm group add-members piano_tuners <person>
kanidm system oauth2 create-public open-piano-tuner OpenTuner https://<your address>/
kanidm system oauth2 add-redirect-url open-piano-tuner opentuner://signed-in
kanidm system oauth2 update-scope-map open-piano-tuner piano_tuners pianos
```

The three lines of the ConfigMap are then the issuer, `https://<Kanidm's address>/oauth2/openid/open-piano-tuner`, the client's name, and the
keys, which are at the issuer's address with `/public_key.jwk`. Phones and the server's pods both have to reach them, with a certificate that
everybody knows. Don't give the client the scope `openid`: later versions of Kanidm then hand out access tokens that only Kanidm can read.

Everyone sees only their own pianos. They are kept under the issuer and the provider's id for a person, so after a change of provider, or of
the client's name in Kanidm, everyone starts with an empty account. The devices send what they have again.

**Someone new** needs a tenant of their own on the server. Stego will let the app open it; until it does, an operator has to.
`/prepare operator <the person's id at the provider>` in the service's pod makes someone an operator, and `open_tenant` in
`backend/end_to_end.py` is what an operator then sends.

**How long a device stays signed in** is the provider's decision. Kanidm's default is 16 hours without use, which means signing in again on
most days. Two weeks, for example: `kanidm system oauth2 set-refresh-token-expiry open-piano-tuner 1209600`. A device that has to sign in
again keeps everything, and sends what waits right after.

**When someone leaves**: closing their account in Kanidm ends their access within 15 minutes, once the last token has run out. Taking them
out of the group only stops the next sign-in.

## Backups

A device keeps all of its pianos itself, so losing the server loses nothing that is still on a device. What only the server has is what a
lost or replaced device sent. The base sets up no backup: add one to the `opentuner-postgres` cluster in your overlay. PostgreSQL holds
both databases, and the secrets above aren't in it.
