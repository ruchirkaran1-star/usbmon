#!/bin/sh
set -eu
rustup target add aarch64-linux-android
cargo install cargo-apk
cd "$(dirname "$0")/android"
cargo apk build --release
echo "APK output should be under target/release/apk/ (check cargo-apk output)."
