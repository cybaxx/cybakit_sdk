#!/usr/bin/env bash
# Build the Rust engine for Android and run host tests.
set -euo pipefail

RUST_DIR="rust_engine"
JNILIBS="android/app/src/main/jniLibs"

echo "==> Running host tests..."
cd "$RUST_DIR"
cargo test

echo ""
echo "==> Building for Android (arm64-v8a, x86_64)..."
cargo ndk -t arm64-v8a -t x86_64 -o "../$JNILIBS" build --release

cd ..
echo ""
echo "==> Output .so files:"
find "$JNILIBS" -name "*.so"

echo ""
echo "Done. Next: cd android && ./gradlew assembleDebug"
