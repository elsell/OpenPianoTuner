#!/usr/bin/env bash
# Checks everything: the Lean text is what the Rust translates to today, every proof holds, nothing is assumed beyond Lean's three
# standard axioms, Lean's separate checker agrees, and the apps' doors give the prototype's answers. Run setup.sh once first.
set -euo pipefail
cd "$(dirname "$0")"; HERE="$PWD"
W="${OT_TOOLS:-$HOME/.cache/openpianotuner-proofs}"
export PATH="$W/lean4/bin:$W/aeneas/bin:$W/bin:$PATH" LAKE_NO_CACHE=1 MATHLIB_NO_CACHE_ON_UPDATE=1 RESERVOIR_API_URL=""
fail() { echo "FAILED: $1"; exit 1; }
T="$(mktemp -d)"
bash extract.sh "$T" > "$T/log" || { cat "$T/log"; fail "translation"; }
diff -q "$T/OpenpianotunerMath.lean" OpenpianotunerMath.lean > /dev/null || fail "OpenpianotunerMath.lean is not what crates/math translates to now: run bash extract.sh and mend the proofs"
echo "ok  the Lean text matches the Rust code"
PARTS="Basic Logs Shift Curve Meaning Use Raise Width Span Smooth Octaves Anchors Mix Fit Bridge Lock Orders Times Rough Pile Steady"
for m in $PARTS; do # one at a time: some need several GB of memory
  lake --packages="$W/packages.json" build "Tuning.$m" > "$T/build" 2>&1 || { grep -A20 "error" "$T/build" | head -60; fail "a proof in $m"; }
done
lake --packages="$W/packages.json" build > "$T/build" 2>&1 || { tail -20 "$T/build"; fail "putting the proofs together"; }
! grep -rnE "\bsorry\b|native_decide|^axiom" Tuning OpenpianotunerMath.lean || fail "a gap in the proofs"
lake --packages="$W/packages.json" env lean Audit.lean > "$T/audit" 2>&1 || { cat "$T/audit"; fail "audit"; }
N=$(grep -c "depends on axioms: \[propext, Classical.choice, Quot.sound\]$" "$T/audit"); M=$(grep -c "#print axioms" Audit.lean)
[ "$N" = "$M" ] || { cat "$T/audit"; fail "a theorem rests on something else"; }
echo "ok  $M theorems proven, resting only on Lean's standard axioms"
for m in $PARTS; do 
  lake --packages="$W/packages.json" env leanchecker "Tuning.$m" > "$T/check" 2>&1 || { tail -5 "$T/check"; fail "leanchecker on $m"; }
done
echo "ok  Lean's separate checker agrees"
cd "$HERE/.." && cargo test --release -p openpianotuner-tuning > "$T/test" 2>&1 || { tail -20 "$T/test"; fail "numeric tests"; }
echo "ok  answers match the prototype"
