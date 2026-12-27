# Running a server

The apps work without one. A server keeps one tuner's pianos the same on all of their devices. This is how to put it on Kubernetes with
Flux or Argo CD. To try it on your own computer instead, see [backend/README.md](../backend/README.md).

## What runs

| Part | Image | Asks for |
|---|---|---|
| The service, and its worker | ours, on scratch | 128 MB |
| The front: accounts, and Dex for the sign-in | ours, and Red Hat's hardened Dex | 48 MB |
| SpiceDB | its makers' own | 96 MB |
| PostgreSQL, 5 GB of disk | CloudNativePG's own | 192 MB |

One Service is meant to be reached from outside, `opentuner-front`, port 80. It needs an https address in front of it: the phone apps take
nothing else. The cluster needs CloudNativePG and cert-manager.

**Our image** is built from `backend/server.Containerfile` by the Server image workflow: with Red Hat's hardened Go, onto an empty image.
Before it counts, the workflow starts all of this on a Kubernetes of its own and plays two devices against it
(`backend/cluster/try.sh`).

**New versions**: what passed on `main` is published, and the branch `deploy/server` gets the files for Kubernetes with exactly that image in
them. A cluster that follows the branch keeps itself up to date. The branch's history says what ran when, and reverting a commit there
takes a version back, as long as the tables didn't change in between.

## Where things go

- **This repository**, `backend/cluster/base`: everything that is the same everywhere. `backend/deploy/` is Stego's part of it, generated.
  Point Flux or Argo CD at that folder on the branch `deploy/server`.
- **Your own private repository**: the two ConfigMaps of `backend/cluster/example`, with your address and sign-in provider in them, how the
  address reaches the cluster, the backups, and the secrets in whatever form your cluster takes them. When they are applied apart from the
  base, give the ConfigMaps exactly the names `opentuner-address` and `opentuner-dex`.

## Secrets

All are made up at random except the last. In a database address, `<password>` is letters and digits, and every address ends in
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
| `opentuner-sign-in` | `SIGN_IN_CLIENT_ID`, `SIGN_IN_CLIENT_SECRET` | from the sign-in provider |

`prepare` sets the passwords in PostgreSQL to what these addresses say, each time SpiceDB's pod starts. After changing one, restart all of
`opentuner-spicedb`, `opentuner`, `opentuner-worker`.

## Signing in

The apps know one address and open `/dex` there. Dex hands the person straight on to the real provider, so nobody has a password here. The
example is for Tailscale's [tsidp](https://github.com/tailscale/tsidp), where a person is in as soon as their phone is on the tailnet.

At the provider, make one client with the return address `https://<your address>/dex/callback`. The apps' own return address,
`opentuner://signed-in`, is in Dex's file and doesn't go there.

Everyone the provider lets through gets an account of their own, empty at first, and sees only their own pianos. To let fewer people in,
say so at the provider.

## Backups

A device keeps all of its pianos itself, so losing the server loses nothing that is still on a device. What only the server has is what a
lost or replaced device sent. The base sets up no backup: add one to the `opentuner-postgres` cluster in your overlay. PostgreSQL holds
both databases, and the secrets above aren't in it.
