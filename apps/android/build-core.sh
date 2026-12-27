#!/bin/sh
# Builds the Rust core for Android, and the Kotlin that calls it, into folders Gradle picks up and git ignores.
# Needs Rust with the Android targets and an NDK: ANDROID_NDK_HOME, or the newest one in ANDROID_HOME.
# ABIS picks what to build, "arm64-v8a x86_64" unless set.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
core="$here/../../core"
out="$here/app/build/core"
ndk=${ANDROID_NDK_HOME:-}
[ -n "$ndk" ] || ndk=$(ls -d "${ANDROID_HOME:-$HOME/Android/Sdk}"/ndk/* | sort -V | tail -1)
tools=$(ls -d "$ndk"/toolchains/llvm/prebuilt/*/bin | head -1)

mkdir -p "$out/kotlin"
cd "$core"
for abi in ${ABIS:-arm64-v8a x86_64}; do
  case $abi in
    arm64-v8a) target=aarch64-linux-android clang=aarch64-linux-android26 ;;
    x86_64) target=x86_64-linux-android clang=x86_64-linux-android26 ;;
    armeabi-v7a) target=armv7-linux-androideabi clang=armv7a-linux-androideabi26 ;;
    *) echo "No such ABI: $abi" >&2; exit 1 ;;
  esac
  name=$(echo $target | tr a-z- A-Z_)
  export "CARGO_TARGET_${name}_LINKER=$tools/$clang-clang"
  # 16 KB pages, which newer phones use.
  export "CARGO_TARGET_${name}_RUSTFLAGS=-Clink-arg=-Wl,-z,max-page-size=16384"
  cargo build --release -p openpianotuner-ffi --lib --target $target
  mkdir -p "$out/jniLibs/$abi"
  cp "target/$target/release/libopenpianotuner.so" "$out/jniLibs/$abi/"
  built="target/$target/release/libopenpianotuner.so"
done
cargo run --release -q -p openpianotuner-ffi --bin uniffi-bindgen -- generate --library "$built" --language kotlin --no-format --out-dir "$out/kotlin"
