#!/usr/bin/env bash
# Runs the whole backend on this computer: ./dev.sh up | stop | reset | logs | check
# Everything secret is made up at the first start and kept in .dev/, which git ignores.
set -euo pipefail
cd "$(dirname "$0")"

dev=$PWD/.dev
postgres_port=${POSTGRES_PORT:-55432} spicedb_port=${SPICEDB_PORT:-50051} spicedb_http_port=${SPICEDB_HTTP_PORT:-58443}
port=${PORT:-8080} accounts_port=${ACCOUNTS_PORT:-8081} dex_port=${DEX_PORT:-5556}
# Everything at one address, on this computer and on the local network. Browsers want https for the microphone.
front_port=${FRONT_PORT:-8000} front_tls_port=${FRONT_TLS_PORT:-8443}
web=$PWD/../apps/web/dist
dex=http://localhost:$dex_port/dex
issuer=https://accounts.opentuner.example
origins=${CORS_ALLOWED_ORIGINS:-http://localhost:5173}
base=http://127.0.0.1:$port/api/v1

secret() { openssl rand -hex 24; }
# This computer's names and addresses, as another device on the local network types them.
names() {
  echo localhost
  { hostname -I 2>/dev/null || ipconfig getifaddr en0 2>/dev/null || true; } | tr ' ' '\n' | grep -E '^[0-9]+(\.[0-9]+){3}$' || true
}
b64url() { printf %s "$1" | base64 | tr '+/' '-_' | tr -d '=\n'; }
sql() { docker compose exec -T postgres psql -v ON_ERROR_STOP=1 -qAt -U postgres "$@"; }
until_ok() { # until_ok <what> <command...>
  local what=$1 i; shift
  for i in $(seq 90); do "$@" >/dev/null 2>&1 && return; sleep 1; done
  echo "$what did not start in time. See ./dev.sh logs" >&2; exit 1
}

# One line for each secret, made once.
secrets() {
  mkdir -p "$dev"/postgres "$dev"/dex
  chmod 700 "$dev"
  if [ ! -f "$dev/secrets.env" ]; then
    local name
    for name in POSTGRES OWNER RUNTIME WORKER RELAY SPICEDB_DB SPICEDB ANNA BEN; do echo "$name=$(secret)"; done >"$dev/secrets.env"
    secret >"$dev/cursor-key"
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
  [ -f "$dev/accounts.pem" ] || openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out "$dev/accounts.pem" 2>/dev/null
  # A certificate made here, so a browser warns about it once. It holds this computer's addresses, so it is made at each start.
  openssl req -x509 -newkey rsa:2048 -nodes -days 30 -subj /CN=opentuner -keyout "$dev/front.key" -out "$dev/front.crt" \
    -addext "subjectAltName=$(names | awk '{ print (/^[0-9.]+$/ ? "IP:" : "DNS:") $0 }' | paste -sd, -)" 2>/dev/null
  chmod 600 "$dev"/*.env "$dev"/*-key "$dev"/*.key "$dev"/accounts.pem
  # The containers run as users of their own, so what is mounted has to be readable. .dev itself is not.
  chmod 755 "$dev"/postgres "$dev"/dex; chmod 644 "$dev"/postgres/*
}

database() {
  docker compose up -d postgres
  until_ok PostgreSQL docker compose exec -T postgres pg_isready -h 127.0.0.1 -U postgres
  sql -c "SELECT 1 FROM pg_roles WHERE rolname='spicedb'" | grep -q 1 || sql -c "CREATE ROLE spicedb LOGIN PASSWORD '$SPICEDB_DB'"
  local name
  for name in spicedb opentuner; do
    sql -c "SELECT 1 FROM pg_database WHERE datname='$name'" | grep -q 1 || sql -c "CREATE DATABASE $name"
  done
  sql -c "ALTER DATABASE spicedb OWNER TO spicedb"
  sql -d opentuner <out/internal/tenancy/migrations/roles.sql
  # The file above leaves the four roles without a login.
  sql -c "ALTER ROLE opentuner_owner LOGIN PASSWORD '$OWNER'" -c "ALTER ROLE opentuner_runtime LOGIN PASSWORD '$RUNTIME'" \
    -c "ALTER ROLE opentuner_worker LOGIN PASSWORD '$WORKER'" -c "ALTER ROLE opentuner_relay LOGIN PASSWORD '$RELAY'"
}

# Dex, with two tuners who have nothing to do with each other.
sign_in() {
  sql -d postgres -c "CREATE EXTENSION IF NOT EXISTS pgcrypto"
  hash() { sql -d postgres -c "SELECT crypt('$1', gen_salt('bf', 10))"; }
  # The phone apps, the check, and the web app at each of its addresses.
  back() {
    printf '"opentuner://signed-in", "http://127.0.0.1/signed-in"'
    names | while read -r name; do printf ', "http://%s:%s/", "https://%s:%s/"' "$name" "$front_port" "$name" "$front_tls_port"; done
  }
  user() { printf -- '  - { email: %s@opentuner.example, username: %s, userID: "%s", hash: "%s" }\n' "$1" "$1" "$1" "$(hash "$2")"; }
  {
    cat <<EOF
issuer: $dex
storage: { type: memory }
web: { http: 0.0.0.0:5556, allowedOrigins: ["$origins"] }
oauth2: { skipApprovalScreen: true }
expiry: { idTokens: 15m }
staticClients:
  - { id: opentuner, name: OpenTuner, public: true, redirectURIs: [$(back)] }
enablePasswordDB: true
staticPasswords:
EOF
    user anna "$ANNA"; user ben "$BEN"
  } >"$dev/dex/dex.yaml"
  chmod 644 "$dev/dex/dex.yaml"
  docker compose up -d --force-recreate dex
  until_ok Dex curl -fsS "$dex/.well-known/openid-configuration"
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
STEGO_AUTHN_AUDIENCE=opentuner
STEGO_AUTHN_KEYS_FILE=$dev/keys.json
STEGO_QUERY_CURSOR_KEY_FILE=$dev/cursor-key
STEGO_SERVICE_VERSION=dev
CORS_ALLOWED_ORIGINS=$origins
CORS_ALLOWED_HEADERS=Content-Type,Authorization,Idempotency-Key,Authz-Revocation-After
EOF
  echo "STEGO_MIGRATION_DATABASE_URL=postgres://opentuner_owner:$OWNER@$at" >"$dev/migrate.env"
  cat >"$dev/accounts.env" <<EOF
ACCOUNTS_ADDRESS=127.0.0.1:$accounts_port
ACCOUNTS_KEY_FILE=$dev/accounts.pem
ACCOUNTS_PUBLIC_KEY_FILE=$dev/keys.json
ACCOUNTS_ISSUER=$issuer
ACCOUNTS_AUDIENCE=opentuner
DEX_ISSUER=$dex
DEX_CLIENT=opentuner
API_URL=$base
FRONT_ADDRESS=:$front_port
FRONT_TLS_ADDRESS=:$front_tls_port
FRONT_TLS_CERTIFICATE_FILE=$dev/front.crt
FRONT_TLS_KEY_FILE=$dev/front.key
FRONT_WEB=$web
CORS_ALLOWED_ORIGINS=$origins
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

# The accounts program may open spaces. Nothing in Stego writes this first grant, so it goes straight to SpiceDB.
operator_grant() {
  local id; id="$(b64url "$issuer")|$(b64url accounts)"
  curl -fsS "http://127.0.0.1:$spicedb_http_port/v1/relationships/write" -H "Authorization: Bearer $SPICEDB" -o /dev/null -d @- <<EOF
{"updates":[{"operation":"OPERATION_TOUCH","relationship":{"resource":{"objectType":"service","objectId":"opentuner"},
"relation":"operator","subject":{"object":{"objectType":"user","objectId":"$id"}}}}]}
EOF
}
stop_service() {
  local file
  for file in "$dev"/*.pid; do [ -f "$file" ] && kill "$(cat "$file")" 2>/dev/null; rm -f "$file"; done || true
}

up() {
  secrets; database; settings
  docker compose up -d spicedb
  sign_in
  go build -o "$dev/opentuner" ./out
  go build -o "$dev/accounts" ./accounts
  stop_service
  until_ok SpiceDB curl -fsS "http://127.0.0.1:$spicedb_http_port/healthz"
  (run "$dev/service.env" "$dev/migrate.env" -- "$dev/opentuner" migrate) >"$dev/migrate.log" 2>&1 || { tail -5 "$dev/migrate.log" >&2; exit 1; }
  operator_grant
  run "$dev/accounts.env" -- "$dev/accounts" >"$dev/accounts.log" 2>&1 &
  echo $! >"$dev/accounts.pid"
  until_ok "The accounts program" curl -fsS "http://127.0.0.1:$accounts_port/healthz"
  run "$dev/service.env" -- "$dev/opentuner" >"$dev/service.log" 2>&1 &
  echo $! >"$dev/service.pid"
  until_ok "The service" curl -fsS "http://127.0.0.1:$port/readyz/modes"
  echo "The backend is running at $base, accounts at http://127.0.0.1:$accounts_port, Dex at $dex"
  echo "All of it at one address, to type into the app as the server address:"
  names | while read -r name; do echo "  http://$name:$front_port  https://$name:$front_tls_port"; done
  [ -f "$web/index.html" ] || echo "The web app is there too once it is built: npm install && npm run build in apps/web"
  echo "Test tuners: anna@opentuner.example and ben@opentuner.example. Their passwords are in .dev/secrets.env"
}

case ${1:-up} in
  up) up ;;
  stop) stop_service; docker compose stop ;;
  reset) stop_service; docker compose down -v; rm -rf "$dev" ;;
  logs) docker compose logs --tail 40; tail -n 40 "$dev"/*.log ;;
  check)
    python3 end_to_end.py
    set -a; . "$dev/secrets.env"; set +a
    SERVER=http://localhost:$front_port exec cargo run --quiet --release --manifest-path ../core/Cargo.toml -p opentuner-app --example sync ;;
  *) sed -n 2p "$0"; exit 2 ;;
esac
