# What we found in Stego

From building OpenTuner's backend with Stego at commit `e0f6bce74377ab2c59d49b697e1d5454b046f58d` (rest-crud 3.356.0, runtime v0.263.3)
on December 26, 2026, with Go 1.27.5 on Linux, PostgreSQL 18.6, SpiceDB 1.57.1 and Dex 2.44.0. Everything here was run
and seen, then checked again against the docs and the code, unless it says "only read". Most important first within each kind.

**Since then**: runtime v0.264.0 takes tokens without a `typ` (B1), so OpenTuner uses the provider's own tokens and its accounts program is
gone. A way to open one's own tenant (M3) is on its way. What we met on the way there, on December 27 with `jwt-auth` 3.0.0 and Kanidm 1.12.4,
is under [The provider's own tokens](#the-providers-own-tokens).

To reproduce the running cases, `./dev.sh up` starts a complete stack around any `service.yaml` named `opentuner`. "Todo" below is
the README's quick-start service with this entity, `upsert_key: [key]`, and every operation:

```yaml
  - name: Todo
    resource_type: todo
    permissions: {create: public, read: view, list: view, update: edit, upsert: edit, delete: edit}
    public_reasons: {create: a new todo has no resource to decide on before it exists}
    relationships: [{relation: owner, subject_source: caller, subject_type: user}]
    fields:
      - { name: key, type: string, min_length: 1, max_length: 64 }
      - { name: title, type: string, max_length: 900000 }
      - { name: updated_at, type: timestamp }
```

## In short

| | Kind | |
|---|---|---|
| B1 | Bug | No one can sign in through Dex: tokens without a `typ` header are refused |
| B2 | Bug | A repeated upsert gets `409` until SpiceDB knows the row |
| B3 | Bug | A body between about 0.5 and 1 MB gets `500` with the default audit level |
| B4 | Bug | `updated_at` never changes after the create |
| B5 | Bug | A child entity, as the docs describe it, can't be declared |
| B6 | Bug | Without `ssh-keygen`, a good signature reads as "SIGNERS does not list its key" |
| B7 | Bug | `validate` passes declarations that `plan` always refuses |
| M1 | Missing | "What changed since I last looked", deletions included |
| M2 | Missing | Rows become readable at about 25 to 40 a second, and out of order |
| M3 | Missing | A tuner can't open their own tenant |
| M4 | Missing | Ids made by the client |
| M5 | Missing | Several rows in one request without a fill |
| M6 | Missing | A public, cacheable file from a `rest-crud` service |
| M7 | Missing | Anything over 1 MB, and binary data |
| M8 | Missing | What client generators and browsers need in the OpenAPI document and CORS |
| F1–F6 | Friction | Below |

## Bugs

### B1. No one can sign in through Dex

**Needed**: `oidc-auth`, described as "sign-in with any OpenID Connect provider", with Dex.

**Happened**: every token gets `401`. Dex leaves the optional `typ` out of its token headers (`{"alg":"RS256","kid":"…"}`; the same in
2.44.0, 2.46.0 and `master`), and `checkHeader` in `registry/runtime/authn/verify.go` refuses a token without one. RFC 7519 section 5.1
makes `typ` optional, and OpenID Connect doesn't require it either. `docs/operations.md` does list the header check.

Dex's *access* token also carries `at_hash` and `nonce`, so Stego takes it for an ID token. "When the provider gives JWT access tokens,
send the access token and keep the setting off" therefore doesn't work with Dex either.

Finding this out was hard: neither the answer nor the log says why, even with `STEGO_LOG_LEVEL=debug`.

**Reproduce**: Dex over HTTPS with a public client `opentuner`; `oidc-auth: {issuer: …, audience: opentuner, accept_id_token: true}`;
sign in, then `GET` any list with either token: `401`. With this one line changed in a copy of the runtime (a `replace` in `go.mod`),
both tokens get `200`:

```go
if _, present := header["typ"]; present && (!ok || !slices.Contains(tokenTypes, typ)) {
```

With `accept_id_token` off, the patched build still answers `401` to both.

**Instead**: `accounts/sign_in.go` asks the provider who the token belongs to, and `main.go` signs a token of its own.

**Fix**: accept a missing `typ` and keep refusing a wrong one. Log which check refused a token; the verifier already names each one.
Add Dex to the tests.

### B2. A repeated upsert gets `409`

**Needed**: sending the same record twice is harmless. On a phone the usual reason for a second try is that the first answer got lost.

**Happened**: `201`, then `409` ("another Todo has the same key, which must be unique"), and `200` only once the row's SpiceDB tuple is
written. The upsert looks its key up in a list that leaves out rows without a tuple, so it tries to insert. The `409` has the same `code`
as any other conflict.

**Reproduce**: `PUT /todos` with `{"key":"k1","title":"one"}` twice in a row, then again after two seconds.

`Authz-Revocation-After` with the value from the first answer avoids it, but not when that answer was lost.

**Instead**: the app treats `409` as "not yet" and sends it again.

**Fix**: when the unique key is taken by a row the caller made and whose tuple is pending, update that row, or wait for the tuple.

### B3. A large body gets `500`

**Needed**: a 250 KB sound clip, and lists of strikes.

**Happened**: with `audit.level: change`, the default, a create with 500,000 characters gets `201`, and 540,000 or 800,000 get `500`
`internal error`. The log says `command.statement.failed … "stego.step":"audit record"`. The request limit is 1 MiB and so is the limit
of the audit message (`MaxSinkMessage`), but the message is about twice the size of the row. Over 1 MiB the answer is a proper `413`.

**Reproduce**: `POST /todos` with a `title` of 540,000 characters.

The level `change` also keeps a large value several times: in the row, the audit event, the outbox, the audit sink's table and, for
24 hours, the idempotency store.

**Instead**: `audit.level: metadata`. Then 890,000 characters work.

**Fix**: answer `413` with the real limit, or leave a value that is too large out of the audit row. Say the limit in the docs.

### B4. `updated_at` never changes

**Needed**: a time to order by that moves when a row changes.

**Happened**: `docs/fills.md` says the server sets each timestamp that isn't `client_set`. A field `updated_at` gets the time of the
create and keeps it: an upsert and a `PUT` both answered the old time with the new title. The generator only treats the name
`updated_time` as one that moves (`populateUpdate` in `internal/generator/restapi/runtime_data.go`), and that name can't be declared:
see B7. So no declared field ever holds the time of the last change, though the table has it in its own column `updated_time`.

**Reproduce**: create a Todo, `PUT` a new title, compare `updated_at`.

**Instead**: we never change a row. See M1.

**Fix**: let a list order by the `updated_time` the table already has, and give it in answers.

### B5. A child entity can't be declared

**Needed**: many small rows that are decided on their parent, without a SpiceDB tuple each.

**Happened**: the docs describe this at length: "A child entity has no resource type of its own and a reference to an entity with one"
(`docs/fills.md`, `docs/commands-queries-workers.md`, `parent: true` in lists). With authorization on, no form of it passes `validate`:

- without `references`: "name its relation and its permission in references"
- with only `permission`: "name the relation that the runtime writes to the referenced row"
- with both: `the schema authz/schema.zed declares no relation "library" on "" for "library"`

`validateReferences` in `internal/declaration/references.go` asks for a relation on the entity's own type, which a child doesn't have.
The tests of child lists don't go through it.

**Reproduce**: an entity with a `ref` field and no `resource_type`, used in the `writes` of a command, and `stego validate`.

**Fix**: for an entity with no resource type, ask only for the permission. Add a child to one of the examples.

### B6. A missing `ssh-keygen` looks like a wrong key

**Happened**: on a computer without OpenSSH, `stego validate` in a copy of `examples/user-management` reports 8 times "is unsigned …
SIGNERS does not list its key". SIGNERS does list the key. `verifySSH` in `internal/fill/signoff.go` runs `ssh-keygen` and turns every
error, "command not found" included, into `ErrUnlistedKey`. The advice in the message, to change SIGNERS, is the wrong one.

**Reproduce**: `stego validate` in the example, with `ssh-keygen` not in `PATH`.

**Fix**: say that `ssh-keygen` is missing, and list it with Go under Prerequisites.

### B7. `validate` passes what `plan` refuses

**Happened**: both of these pass `stego validate` ("No issues found") and then stop `stego plan` and `apply`:

- a field `{ name: updated_time, type: timestamp }`: "the field name updated_time is not a plain column name of its own"
- `permissions: {list: public}` with a reason, on an entity with a resource type: "a query reads a protected entity on a declared permission"

**Fix**: refuse them in `validate`, with the reason. For the first one: that Stego keeps this column itself.

## Missing for an offline-first mobile app

### M1. "What changed since I last looked"

**Needed**: a device that was away for weeks asks once and gets every change, deletions included, in pages.

**Happened**: a list can't do it. `search` takes only `=` and `^=`, there is no field that moves with a change (B4), a deleted row leaves
no trace, and after a delete an old device's upsert creates the row again. The last page has no `next`, so a device has no cursor for
"from here on". Change events go only to Kafka, which a phone can't read (only read).

**Instead**, with no custom code: a log. Each change is a row of its own that `writable: create` keeps from being rewritten, a deletion
is a row too, and devices read it ordered by a server-set `received_at`. This works well, and Stego's cursors help: an old cursor still
works and shows what was added since. It never shrinks, though, and the server can't enforce that a deletion wins.

We also wrote it as two commands with fills (`with-fills.patch`), which number the changes under a lock on the parent row. That is
better in every way except that someone has to write, sign and maintain it. A get query can't be the reading side, because it takes no
parameter but the id, and a list query takes only `cursor` and `limit`. So reading is a `POST` too, with an `Idempotency-Key`.

**Fix**: declare it. For example `sync: true` on a collection: an ordered feed of its rows with a cursor that is always given back, a
tombstone for each delete, and an upsert that refuses to bring one back. This is the piece that would make Stego a natural choice for
mobile apps.

### M2. Rows become readable slowly, and out of order

**Needed**: to know that everything up to some point has been read.

**Happened**: a list leaves out a row until the relay has written its tuple to SpiceDB. The docs say "often in less than one second",
and for single writes that is right. After 3,000 rows in 63 seconds, it took another 70 until all of them were listed. Nothing in the
answer says that rows are missing. Four writers at once also become readable out of order: a reader that followed the list ordered by
`received_at` never saw 2 to 6 of 400 rows (in each of three runs), because its cursor had already passed their place.

**Reproduce**: write 400 rows with 4 connections while another one, already at the end of the list, follows
`?orderBy=received_at&pageSize=5&cursor=…`; compare with a full list a minute later. This was on 4 shared cores.

**Instead**: the bookmark stays ten minutes behind, and devices look at all ids now and then.

**Fix**: let the relay write tuples in batches. Let a list say that rows are still on their way, or offer a cursor that never passes
one. Child entities (B5) would avoid the tuples.

### M3. A tuner can't open their own tenant

**Needed**: someone signs up and starts.

**Happened**: only an operator can provision a tenant, and the operator's first grant is written straight into SpiceDB. The tenant must
come from one string claim, which Dex can't add; `claim: sub` works, but then a shop with two people can't share a tenant.

**Instead**: `accounts/main.go` holds the operator's identity and provisions at the first sign-in.

**Fix**: a declared way for a signed-in person to open one tenant of their own, and a mapping from people to tenants for providers
without custom claims.

### M4. Ids made by the client

**Happened**: an `id` in a create or upsert is accepted and ignored: the row gets another one, and `GET /todos/<own id>` is `404`. The
README says so. Upsert on a unique key of our own works, but references and scoped paths need Stego's id. So a device has to send
the parent, wait for its id, and also send `Authz-Revocation-After` with the first child, or get `404`.

**Instead**: records refer to each other by the app's own ids inside the text, and only the library has a Stego id.

**Fix**: `client_set: true` for the id, or references and paths by a declared unique key.

### M5. Several rows in one request

**Happened**: a collection takes one row a request, about 25 to 50 ms each. The docs show no batch.

**Instead**: we put many strikes in one row. With fills, one command writes a whole batch.

**Fix**: an upsert that takes a list.

### M6. A public, cacheable file

**Happened**: a `rest-crud` service answers `401` to every path it doesn't know. It does serve its own OpenAPI document without sign-in,
but with no `ETag` or `Cache-Control`. The archetype `browser-service` serves assets with an `ETag` and
`public, max-age=0, must-revalidate`; they are embedded when it is built, so new content means a new build (that part only read, in its
generated code).

**Instead**: screen packs stay plain static files. That is fine for us.

### M7. Large and binary data

**Happened**: a JSON body of at most 1 MiB. A 250 KB clip as base64 works (0.3 seconds from one device to the other); a 14 MB recording
doesn't. A body may also hold at most 10,000 JSON values and names, so 100 of our strikes as real JSON in a `jsonb` field were too many
(80 were fine). The error is clear, but neither limit is in the docs; we only found the second in a comment in `component.yaml`.

**Fix**: put both limits in the docs. Later, a declared file field with a link to object storage.

### M8. Clients in Swift, Kotlin and a browser

**Happened**: the generators cover Go and same-origin TypeScript. The OpenAPI 3.0.3 document looks good for others, with clear operation
ids and separate request schemas, but it doesn't describe sign-in (no `securitySchemes`) or the `401` and `404` that a write can answer.
We didn't try a Swift or Kotlin generator.

CORS works for an app on another address. The default allowed headers leave out `Idempotency-Key` and `Authz-Revocation-After`, which
Stego itself asks for, and there is no `Access-Control-Expose-Headers`, so a browser can't read `Authz-Revocation-Location`.

**Fix**: add these to the document and the defaults.

## The provider's own tokens

What works: `jwt-auth` with `algorithms: [ES256]` takes Kanidm's access tokens as they are, with `claim: sub`.

- **T1. `oidc-auth` wants the issuer in `service.yaml`**, so in the image. Ours is public and runs in more than one place, and the issuer is
  the address of somebody's own sign-in. We use `jwt-auth`, which takes the issuer, the audience and the keys' address from the environment,
  and lose the name that says what it is for. **Fix**: let `oidc-auth` take the issuer from the environment, and find the keys itself.
- **T2. An app can't learn from the service where to sign in.** The address of the service is all a person types. RFC 9728 has an answer for
  this, `/.well-known/oauth-protected-resource`, with a pointer in the `401`. **Instead**: the ingress answers
  `/.well-known/openid-configuration` with the provider's. **Fix**: the service answers it from the settings it already has.
- **T3. The issuer is part of every grant in SpiceDB**, so a service that changes its issuer locks everyone out: the tenant is open and its
  admin is someone else. Nothing says so at the start. **Fix**: say it in the docs, and a way to move the grants.
- **T4. `validate` accepts a relation that nothing writes.** With `relation owner: user` in the schema, permissions that lean on it and no
  `relationships` on the entity, it finds no issues, and every row is `404` to the person who made it.
- **T5. Going from "everyone in the tenant" to "whoever made it"** is refused for good (ST-GEN-INV33): rows made before would have no owner. That
  is right, but there is no step that gives them one. We went back to a tenant for each person instead.

## Two people of different tenants

A piano's owner should see what their technician hands over, and nothing else. We built it as a second service, `portal/`.

- **O1. Two tenants can't share a row.** Each technician has a tenant to themselves, so there is no row that an owner could reach too.
  **Instead**: a second service where everyone is in one tenant, by the claim `client_id`, and SpiceDB alone keeps people apart. **Fix**: a
  link that people of two tenants both reach, and rows under it that each of them may read or write.
- **O2. Nobody can say "anyone who signed in may make one of these".** `prepare everyone` opens that one tenant and writes
  `service#anyone@user:*` into SpiceDB itself. **Fix**: a declared tenant that is open from the start, and `public` for one that needs a sign-in.
- **O3. A relation to another person needs their id in SpiceDB**, which is made from the issuer and the subject. The technician's app builds it
  from its own token and puts it in the invitation. **Fix**: an invitation as a thing of Stego's: made by one person, taken up once by whoever
  has it, and it writes the grant. It should work for someone who has no account at the provider yet.
- **O4. One SpiceDB takes one service's schema**, so a second one runs, with 50 to 70 MB. **Fix**: a prefix for each service's types.
- **O5. A row with rows under it can't be deleted, and the answer is a `500`.** The database's foreign key refuses it. The app deletes them one
  by one first, and starts over when the other person adds one meanwhile. **Fix**: a declared cascade, and until then a `409` that says why.
- **O6. A second service in one repository can't be applied** without `--base` and a commit from before the first one.

## Friction and unclear docs

- **F1. Nothing says how to run it.** The quick start ends at `go build`. We found no page that starts PostgreSQL, SpiceDB and a sign-in
  provider, runs `migrate`, writes the operator's grant and sends a first request. `dev.sh` here is that page as a script; you're
  welcome to it.
- **F2. The database roles can't log in.** `roles.sql` makes four roles that "the connection strings name", all `NOLOGIN`. We found no
  step that gives them a login and a password. Running the file again takes the login away again.
- **F3. `stego init` writes the path of your own computer** into `.stego/config.yaml`, which the README says to commit. Pinning the
  public repository needs `path: registry` next to `url` and `ref`; without it the error is `archetype "rest-crud" not found in registry
  (found "rest-crud")`. We found that key only in the code.
- **F4. A service that never ran can't change its mind.** Once the record is on the default branch, removing a field needs schema
  steps, even though nothing was ever deployed. `--base <a commit from before the service>` plus deleting `.stego/state.yaml` gets
  around it, but nothing says so.
- **F5. A command's messages share names with entities.** An entity `Change` and a message `Change` can't both exist. The error is
  clear, and a sentence in the docs would do.
- **F6. Only read, for a small home cluster**: the generated `Containerfile` builds for amd64 only, and expects a module cache mounted by
  Konflux.

## What worked well

- From an empty folder to a running service, with migrations, row-level security, audit and readiness, in under an hour. Generation takes
  about a second, and the service starts in 0.3.
- Error messages usually name the exact field, what is allowed and what to do. The start-up checks refused every wrong setting we gave it
  with a clear reason.
- `writable: create` gave us records that can't be rewritten, with no code, and the other tenant got `404` everywhere we tried.
- `stego test` compiles a fill against code that isn't generated yet, and an unsigned fill really is refused.
- The service itself is small: 55 MB, or 46 MB each for the API and the worker apart.
