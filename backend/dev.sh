#!/usr/bin/env bash
# Runs the whole backend on this computer: ./dev.sh up | stop | reset | logs | check
# Everything secret is made up at the first start and kept in .dev/, which git ignores.
set -euo pipefail
cd "$(dirname "$0")"

dev=$PWD/.dev
postgres_port=${POSTGRES_PORT:-55432} spicedb_port=${SPICEDB_PORT:-50051} spicedb_http_port=${SPICEDB_HTTP_PORT:-58443}
port=${PORT:-8080} kanidm_port=${KANIDM_PORT:-8444}
portal_port=${PORTAL_PORT:-8081} portal_spicedb_port=${PORTAL_SPICEDB_PORT:-50052} portal_spicedb_http_port=${PORTAL_SPICEDB_HTTP_PORT:-58444}
# Everything at one address, on this computer and on the local network. Browsers want https for the microphone.
front_port=${FRONT_PORT:-8000} front_tls_port=${FRONT_TLS_PORT:-8443}
web=$PWD/../apps/web/dist
kanidm=https://localhost:$kanidm_port
issuer=$kanidm/oauth2/openid/open-piano-tuner
origins=${CORS_ALLOWED_ORIGINS:-http://localhost:5173}
base=http://127.0.0.1:$port/api/v1

secret() { openssl rand -hex 24; }
# This computer's names and addresses, as another device on the local network types them.
names() {
  echo localhost
  { hostname -I 2>/dev/null || ipconfig getifaddr en0 2>/dev/null || true; } | tr ' ' '\n' | grep -E '^[0-9]+(\.[0-9]+){3}$' || true
}
sql() { docker compose exec -T postgres psql -v ON_ERROR_STOP=1 -qAt -U postgres "$@"; }
until_ok() { # until_ok <what> <command...>
  local what=$1 i; shift
  for i in $(seq 90); do "$@" >/dev/null 2>&1 && return; sleep 1; done
  echo "$what did not start in time. See ./dev.sh logs" >&2; exit 1
}

# One line for each secret, made once.
secrets() {
  mkdir -p "$dev"/postgres "$dev"/kanidm/migrations.d
  chmod 700 "$dev"
  local name
  if [ ! -f "$dev/secrets.env" ]; then
    for name in POSTGRES OWNER RUNTIME WORKER RELAY SPICEDB_DB SPICEDB ANNA BEN EVE OLGA; do echo "$name=$(secret)"; done >"$dev/secrets.env"
    secret >"$dev/cursor-key"
  fi
  if ! grep -q ^PORTAL_ "$dev/secrets.env"; then
    for name in PORTAL_OWNER PORTAL_RUNTIME PORTAL_WORKER PORTAL_RELAY PORTAL_SPICEDB_DB; do echo "$name=$(secret)"; done >>"$dev/secrets.env"
  fi
  # shellcheck disable=SC1091
  . "$dev/secrets.env"
  printf %s "$POSTGRES" >"$dev/postgres/postgres-password"
  printf %s "$SPICEDB" >"$dev/spicedb-key"
  cat >"$dev/spicedb.env" <<EOF
SPICEDB_GRPC_PRESHARED_KEY=$SPICEDB
SPICEDB_DATASTORE_ENGINE=postgres
SPICEDB_DATASTORE_CONN_URI=postgres://spicedb:$SPICEDB_DB@postgres:5432/spicedb?sslmode=disable
EOF
  sed "s#/spicedb:$SPICEDB_DB@#/portal_spicedb:$PORTAL_SPICEDB_DB@#; s#5432/spicedb#5432/portal_spicedb#" "$dev/spicedb.env" >"$dev/portal-spicedb.env"
  [ -f "$dev/kanidm/key.pem" ] || openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -days 365 -subj /CN=localhost \
    -addext subjectAltName=DNS:localhost -keyout "$dev/kanidm/key.pem" -out "$dev/kanidm/chain.pem" 2>/dev/null
  # A certificate made here, so a browser warns about it once. It holds this computer's addresses, so it is made at each start.
  openssl req -x509 -newkey rsa:2048 -nodes -days 30 -subj /CN=opentuner -keyout "$dev/front.key" -out "$dev/front.crt" \
    -addext "subjectAltName=$(names | awk '{ print (/^[0-9.]+$/ ? "IP:" : "DNS:") $0 }' | paste -sd, -)" 2>/dev/null
  chmod 600 "$dev"/*.env "$dev"/*-key "$dev"/*.key
  # The containers run as users of their own, so what is mounted has to be readable. .dev itself is not.
  chmod 755 "$dev"/postgres; chmod 644 "$dev"/postgres/*
}

database() {
  docker compose up -d postgres
  until_ok PostgreSQL docker compose exec -T postgres pg_isready -h 127.0.0.1 -U postgres
  # The roles, their passwords and the databases, just as on a real server.
  (run "$dev/service.env" "$dev/migrate.env" "$dev/prepare.env" -- "$dev/prepare" database)
  (run "$dev/portal.env" "$dev/portal-migrate.env" "$dev/portal-prepare.env" -- "$dev/prepare" database)
}

# Kanidm, with two tuners who have nothing to do with each other, Olga, who opens tenants, and Eve, who isn't let in. The web app may come back to this computer.
sign_in() {
  sed "s#kanidm.sign-in.svc:8443#localhost:$kanidm_port#; s#kanidm.sign-in.svc#localhost#; s#/etc/kanidm#/data#; s#\"/people#\"/data/migrations.d#" trial/server.toml >"$dev/kanidm/server.toml"
  cp trial/50-people.json "$dev/kanidm/migrations.d/"
  sed "s#https://opentuner.example.com/#https://localhost:$front_tls_port/#; s#\"anna\", \"ben\"#\"anna\", \"ben\", \"olga\"#" cluster/example/kanidm.json >"$dev/kanidm/migrations.d/60-opentuner.json"
  docker compose up -d --force-recreate kanidm
  until_ok Kanidm curl -fsS --cacert "$dev/kanidm/chain.pem" "$kanidm/status"
  local admin
  admin=$(docker compose exec -T kanidm /sbin/kanidmd scripting recover-account idm_admin | grep -o '"output":"[^"]*"' | cut -d'"' -f4)
  { grep -v ^KANIDM "$dev/secrets.env"; echo "KANIDM=$kanidm"; echo "KANIDM_ADMIN=$admin"; } >"$dev/secrets.new"
  mv "$dev/secrets.new" "$dev/secrets.env"
  SSL_CERT_FILE=$dev/kanidm/chain.pem python3 trial/people.py "$kanidm" "$admin" "anna=$ANNA" "ben=$BEN" "eve=$EVE" "olga=$OLGA"
}

settings() {
  local at=127.0.0.1:$postgres_port/opentuner?sslmode=disable
  cat >"$dev/service.env" <<EOF
PORT=$port
DATABASE_URL=postgres://opentuner_runtime:$RUNTIME@$at
STEGO_WORKER_DATABASE_URL=postgres://opentuner_worker:$WORKER@$at
STEGO_RELAY_DATABASE_URL=postgres://opentuner_relay:$RELAY@$at
STEGO_DATABASE_ALLOW_INSECURE_LOOPBACK=1
STEGO_SPICEDB_ENDPOINT=127.0.0.1:$spicedb_port
STEGO_SPICEDB_KEY_FILE=$dev/spicedb-key
STEGO_SPICEDB_INSECURE_LOOPBACK=1
STEGO_AUTHN_ISSUER=$issuer
STEGO_AUTHN_AUDIENCE=open-piano-tuner
STEGO_AUTHN_KEYS_URL=$issuer/public_key.jwk
STEGO_AUTHN_CA_FILE=$dev/kanidm/chain.pem
STEGO_QUERY_CURSOR_KEY_FILE=$dev/cursor-key
STEGO_SERVICE_VERSION=dev
CORS_ALLOWED_ORIGINS=$origins
CORS_ALLOWED_HEADERS=Content-Type,Authorization,Idempotency-Key,Authz-Revocation-After
EOF
  echo "STEGO_MIGRATION_DATABASE_URL=postgres://opentuner_owner:$OWNER@$at" >"$dev/migrate.env"
  cat >"$dev/prepare.env" <<EOF
PGHOST=127.0.0.1
PGPORT=$postgres_port
PGUSER=postgres
PGPASSWORD=$POSTGRES
PGSSLMODE=disable
SPICEDB_DATABASE_URL=postgres://spicedb:$SPICEDB_DB@postgres:5432/spicedb
ROLES_FILE=$PWD/out/internal/tenancy/migrations/roles.sql
EOF
  # The portal's are the same, but for its own database, permissions and door.
  sed -e "s/^PORT=.*/PORT=$portal_port/; s#opentuner_runtime:$RUNTIME@#opentuner_portal_runtime:$PORTAL_RUNTIME@#; s#opentuner_worker:$WORKER@#opentuner_portal_worker:$PORTAL_WORKER@#" \
    -e "s#opentuner_relay:$RELAY@#opentuner_portal_relay:$PORTAL_RELAY@#; s#/opentuner?#/opentuner_portal?#; s/:$spicedb_port\$/:$portal_spicedb_port/" "$dev/service.env" >"$dev/portal.env"
  echo "STEGO_MIGRATION_DATABASE_URL=postgres://opentuner_portal_owner:$PORTAL_OWNER@${at/\/opentuner/\/opentuner_portal}" >"$dev/portal-migrate.env"
  sed "s#^SPICEDB_DATABASE_URL=.*#SPICEDB_DATABASE_URL=postgres://portal_spicedb:$PORTAL_SPICEDB_DB@postgres:5432/portal_spicedb#; s#$PWD/out/#$PWD/portal/out/#" "$dev/prepare.env" >"$dev/portal-prepare.env"
  cat >"$dev/front.env" <<EOF
DEV_ADDRESS=:$front_port
DEV_TLS_ADDRESS=:$front_tls_port
DEV_CERTIFICATE_FILE=$dev/front.crt
DEV_KEY_FILE=$dev/front.key
DEV_CA_FILE=$dev/kanidm/chain.pem
DEV_ISSUER=$issuer
DEV_API=${base%/api/v1}
DEV_PORTAL=http://127.0.0.1:$portal_port
DEV_WEB=$web
EOF
  chmod 600 "$dev"/*.env
}

run() { # run <env files...> -- <program> <arguments>
  local files=()
  while [ "$1" != -- ]; do files+=("$1"); shift; done; shift
  # A clean environment: Stego refuses to start when it finds one of many variables, such as SSL_CERT_FILE.
  # shellcheck disable=SC2046
  exec env -i $(cat "${files[@]}") "$@"
}

stop_service() {
  local file
  for file in "$dev"/*.pid; do [ -f "$file" ] && kill "$(cat "$file")" 2>/dev/null; rm -f "$file"; done || true
}

up() {
  secrets; settings
  go build -o "$dev/opentuner" ./out
  (cd portal && go build -o "$dev/opentuner-portal" ./out)
  go build -o "$dev/front" ./dev
  go build -o "$dev/prepare" ./prepare
  database
  docker compose up -d spicedb portal-spicedb
  sign_in
  stop_service
  until_ok SpiceDB curl -fsS "http://127.0.0.1:$spicedb_http_port/healthz"
  until_ok "SpiceDB of the portal" curl -fsS "http://127.0.0.1:$portal_spicedb_http_port/healthz"
  (run "$dev/service.env" "$dev/migrate.env" -- "$dev/opentuner" migrate) >"$dev/migrate.log" 2>&1 || { tail -5 "$dev/migrate.log" >&2; exit 1; }
  (run "$dev/portal.env" "$dev/portal-migrate.env" -- "$dev/opentuner-portal" migrate) >"$dev/portal-migrate.log" 2>&1 || { tail -5 "$dev/portal-migrate.log" >&2; exit 1; }
  (run "$dev/portal.env" <(echo SERVICE=opentuner-portal) -- "$dev/prepare" everyone open-piano-tuner)
  # Olga, by her id in trial/50-people.json
  (run "$dev/service.env" -- "$dev/prepare" operator 2d5a3a4e-7f3a-4a58-8b8e-6c5d9a1e0f04)
  run "$dev/front.env" -- "$dev/front" >"$dev/front.log" 2>&1 &
  echo $! >"$dev/front.pid"
  run "$dev/service.env" -- "$dev/opentuner" >"$dev/service.log" 2>&1 &
  echo $! >"$dev/service.pid"
  run "$dev/portal.env" -- "$dev/opentuner-portal" >"$dev/portal.log" 2>&1 &
  echo $! >"$dev/portal.pid"
  until_ok "The portal" curl -fsS "http://127.0.0.1:$portal_port/readyz/modes"
  until_ok "The service" curl -fsS "http://127.0.0.1:$port/readyz/modes"
  echo "The backend is running at $base, Kanidm at $kanidm"
  echo "To sign in, on this computer only, open https://localhost:$front_tls_port or type http://localhost:$front_port into the app as the server address."
  echo "The web app, without signing in, on the local network too:"
  names | while read -r name; do echo "  http://$name:$front_port  https://$name:$front_tls_port"; done
  [ -f "$web/index.html" ] || echo "The web app is there too once it is built: npm install && npm run build in apps/web"
  echo "Test tuners: anna and ben. Their passwords are in .dev/secrets.env"
}

case ${1:-up} in
  up) up ;;
  stop) stop_service; docker compose stop ;;
  reset) stop_service; docker compose down -v; rm -rf "$dev" ;;
  logs) docker compose logs --tail 40; tail -n 40 "$dev"/*.log ;;
  check)
    export SSL_CERT_FILE=$dev/kanidm/chain.pem
    python3 end_to_end.py
    python3 portal/meeting.py
    set -a; . "$dev/secrets.env"; set +a
    export SERVER=http://localhost:$front_port
    for example in sync owner; do cargo run --quiet --release --manifest-path ../core/Cargo.toml -p opentuner-app --example $example; done ;;
  *) sed -n 2p "$0"; exit 2 ;;
esac
