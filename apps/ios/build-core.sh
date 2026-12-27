#!/bin/bash
# Builds the Rust core for iPhone and iPad and writes its Swift side. Run it before opening the Xcode project, and again
# whenever core/ changes: ./build-core.sh for both, or ./build-core.sh sim | device for one.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
core="$here/../../core"
out="$here/build/core"
library="${CARGO_TARGET_DIR:-$core/target}"
export IPHONEOS_DEPLOYMENT_TARGET=26.0

case "${1:-all}" in
  sim) targets=(aarch64-apple-ios-sim) ;;
  device) targets=(aarch64-apple-ios) ;;
  all) targets=(aarch64-apple-ios-sim aarch64-apple-ios) ;;
  *) echo "usage: $0 [sim|device|all]" >&2; exit 2 ;;
esac

cd "$core"
rm -rf "$out"
mkdir -p "$out/include"
parts=()
for target in "${targets[@]}"; do
  rustup target add "$target"
  cargo rustc --release --package openpianotuner-ffi --lib --target "$target" --crate-type staticlib
  parts+=(-library "$library/$target/release/libopenpianotuner.a" -headers "$out/include")
done
env -u IPHONEOS_DEPLOYMENT_TARGET cargo run --release --package openpianotuner-ffi --bin uniffi-bindgen -- \
  generate "$library/${targets[0]}/release/libopenpianotuner.a" --language swift --out-dir "$out"
mv "$out/openpianotunerFFI.h" "$out/include/"
mv "$out/openpianotunerFFI.modulemap" "$out/include/module.modulemap"
xcodebuild -create-xcframework "${parts[@]}" -output "$out/Core.xcframework"
