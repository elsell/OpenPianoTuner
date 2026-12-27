#!/usr/bin/env bash
# Sets up the proof tools outside the repository. Needs nix, git and rustup; about 10 minutes and 12 GB. usage: setup.sh [folder]
set -euo pipefail
W="${1:-$HOME/.cache/openpianotuner-proofs}"; mkdir -p "$W"; cd "$W"
NIXPKGS='import (fetchTarball { url = "https://releases.nixos.org/nixpkgs/nixpkgs-27.05pre1151133.c6886d43ba48/nixexprs.tar.xz"; sha256 = "0qg2v2l9bzd3ns9q5r56v3c4x5b9f7sa14qyd9yjyfdgx9yw979y"; }) {}'
AENEAS=nightly-2026.12.23-6aaefc2
CHARON=bea3fcc27f625ee05ffe2a1acd1d761e8d2f32b9 # aeneas/charon-pin of that tag
RUST=nightly-2026-11-25                          # charon's rust-toolchain
nixb() { nix --extra-experimental-features 'nix-command' build --impure --expr "with ($NIXPKGS); $1" -o "$2"; }
nixb leanPackages.lean4 lean4 & nixb leanPackages.mathlib mathlib & nixb leanPackages.Cli cli & nixb ocamlPackages.aeneas aeneas & wait
export GIT_LFS_SKIP_SMUDGE=1
[ -d aeneas-src ] || git clone -q --depth 1 --branch "$AENEAS" https://github.com/AeneasVerif/aeneas aeneas-src
if [ ! -x bin/charon ]; then
  [ -d charon-src ] || git clone -q --depth 1 https://github.com/AeneasVerif/charon charon-src
  git -C charon-src fetch -q --depth 1 origin "$CHARON" && git -C charon-src checkout -q "$CHARON"
  rustup toolchain install "$RUST" --profile minimal -c rustc-dev -c llvm-tools -c rust-src
  (cd charon-src/charon && CARGO_TARGET_DIR="$W/charon-target" cargo "+$RUST" build --release --no-default-features --features rustc,jemalloc --bins)
  mkdir -p bin && cp charon-target/release/charon charon-target/release/charon-driver bin/
fi
# Aeneas's Lean library, moved from Lean 4.36 to the 4.37.1 that nixpkgs has ready-built with Mathlib: one line changes
if [ ! -d aeneas-lean ]; then
  cp -r aeneas-src/backends/lean aeneas-lean && cd aeneas-lean && echo '{"version": "1.3.0", "packagesDir": ".lake/packages", "packages": [], "name": "aeneas", "lakeDir": ".lake", "fixedToolchain": false}' > lake-manifest.json && echo 'leanprover/lean4:v4.37.1' > lean-toolchain
  sed -i '77s/.*/  let some decl := env.constants.find? n | throwError m!"unknown: {n}"/' AeneasMeta/Utils.lean
  sed -i 's/precompileModules := notCI/precompileModules := false/; s/^  preferReleaseBuild := true$//; /^  buildArchive := /d; s/@ "v4.36.0"/@ "v4.37.1"/' lakefile.lean
  cd ..
fi
python3 - "$W" <<'P'
import json, os, re, sys
W = sys.argv[1]
item = lambda n, d: dict(type='path', name=n, inherited=False, dir=os.path.realpath(d))
pk = [item('mathlib', W + '/mathlib'), item('Cli', W + '/cli')]
for d in open(W + '/mathlib/nix-support/propagated-build-inputs').read().split():
    m = re.search(r'-lean4-([A-Za-z]+)-', d)
    if m and m.group(1) != 'Cli': pk.append(item(m.group(1), d))
json.dump(dict(schemaVersion='1.2.0', packages=pk), open(W + '/deps.json', 'w'))
json.dump(dict(schemaVersion='1.2.0', packages=pk + [item('aeneas', W + '/aeneas-lean')]), open(W + '/packages.json', 'w'))
P
export PATH="$W/lean4/bin:$PATH" LAKE_NO_CACHE=1 MATHLIB_NO_CACHE_ON_UPDATE=1 RESERVOIR_API_URL=""
(cd aeneas-lean && lake --packages="$W/deps.json" build Aeneas | grep -E "^error|Build completed" || true)
echo "ready: OT_TOOLS=$W bash verify.sh"
