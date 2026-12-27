import Lake
open Lake DSL

package openpianotunerProofs

require mathlib from git "https://github.com/leanprover-community/mathlib4.git" @ "v4.37.1"
require aeneas from git "https://github.com/AeneasVerif/aeneas" @ "nightly-2026.12.23-6aaefc2" / "backends/lean"

@[default_target] lean_lib OpenpianotunerMath
@[default_target] lean_lib Tuning
