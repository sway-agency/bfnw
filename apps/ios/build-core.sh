#!/bin/sh
set -eu

export PATH="$HOME/.cargo/bin:/opt/homebrew/opt/rustup/bin:$PATH"
unset SDKROOT

IOS_DIR="$(cd "$(dirname "$0")" && pwd)"
CORE_DIR="$IOS_DIR/../../core"
OUT_DIR="$IOS_DIR/Generated"
TARGET_DIR="$CORE_DIR/target"
LIB=libbfnw_ffi

cd "$CORE_DIR"
cargo build --quiet -p bfnw-ffi
cargo build --quiet -p bfnw-ffi --release --target aarch64-apple-ios
cargo build --quiet -p bfnw-ffi --release --target aarch64-apple-ios-sim

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR/swift" "$OUT_DIR/headers"
cargo run --quiet -p bfnw-ffi --bin uniffi-bindgen -- generate \
    --library "$TARGET_DIR/debug/$LIB.dylib" --language swift --out-dir "$OUT_DIR/bindings"

mv "$OUT_DIR"/bindings/*.swift "$OUT_DIR/swift/"
mv "$OUT_DIR"/bindings/*.h "$OUT_DIR/headers/"
mv "$OUT_DIR"/bindings/*.modulemap "$OUT_DIR/headers/module.modulemap"
rm -rf "$OUT_DIR/bindings"

xcodebuild -create-xcframework \
    -library "$TARGET_DIR/aarch64-apple-ios/release/$LIB.a" -headers "$OUT_DIR/headers" \
    -library "$TARGET_DIR/aarch64-apple-ios-sim/release/$LIB.a" -headers "$OUT_DIR/headers" \
    -output "$OUT_DIR/BfnwCore.xcframework" >/dev/null
