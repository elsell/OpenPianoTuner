#!/usr/bin/env bash
# Tries packs of newer screens (docs/screens.md) with a real core: good ones, broken ones, and no connection.
# It needs Rust, and design/ with its packages installed. It changes a copy, never the working tree.
set -euo pipefail
cd "$(dirname "$0")/.."
room=$(mktemp -d); trap 'rm -rf "$room"' EXIT
openssl genpkey -algorithm ed25519 -out "$room/key.pem"
cp -r design words "$room/"
tools/change-screens.sh "$room"
SCREENS_SIGNING_KEY=$(cat "$room/key.pem") VERSION=0.1.0 OPENPIANOTUNER_NEWS=$'0.1.0\t2026-12-28\tfeat\tA trial of newer screens' npm run --silent --prefix "$room/design" pack -- "$room/packs"
export OPENPIANOTUNER_SCREENS_KEY TRIAL_SEED
OPENPIANOTUNER_SCREENS_KEY=$(openssl pkey -in "$room/key.pem" -pubout -outform DER | tail -c 32 | od -An -v -tx1 | tr -d ' \n')
TRIAL_SEED=$(openssl pkey -in "$room/key.pem" -outform DER | tail -c 32 | od -An -v -tx1 | tr -d ' \n')
cd core && cargo run --release -q -p openpianotuner-app --example packs -- "$room/packs"
