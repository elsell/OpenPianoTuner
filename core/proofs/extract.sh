#!/usr/bin/env bash
# Translates crates/math to Lean with Charon and Aeneas (setup.sh). usage: extract.sh [output folder, default this one]
set -euo pipefail
cd "$(dirname "$0")"
W="${OT_TOOLS:-$HOME/.cache/openpianotuner-proofs}"; export PATH="$W/aeneas/bin:$W/bin:$PATH"
T="$(mktemp -d)"
# a copy outside the workspace, so that the Lean text names files as src/...
cp -r ../crates/math "$T/math"
(cd "$T/math" && charon cargo --preset=aeneas --dest-file "$T/openpianotuner_math.llbc" > "$T/log" 2>&1) || { cat "$T/log"; exit 1; }
aeneas -backend lean -loops-to-rec "$T/openpianotuner_math.llbc" -dest "${1:-.}" -no-progress-bar > "$T/log" 2>&1 || { cat "$T/log"; exit 1; }
! grep -q "Error" "$T/log" || { cat "$T/log"; exit 1; }
