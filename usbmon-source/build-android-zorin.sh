#!/usr/bin/env bash
set -euo pipefail

# USBMon Android APK builder for Debian/Zorin OS.
# Run from any directory: ./build-android-zorin.sh [path-to-usbmon-source]
SRC="${1:-$(cd "$(dirname "$0")" && pwd)}"
ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
ANDROID_SDK_ROOT="${ANDROID_SDK_ROOT:-$ANDROID_HOME}"
export ANDROID_HOME ANDROID_SDK_ROOT
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$ANDROID_HOME/ndk/26.1.10909125}"
export ANDROID_NDK_ROOT="$ANDROID_NDK_HOME"

fail() { echo "ERROR: $*" >&2; exit 1; }

command -v rustup >/dev/null || fail "Install Rust via https://rustup.rs first."
command -v cargo >/dev/null || fail "Cargo is missing; install Rust with rustup."
command -v java >/dev/null || fail "Install a JDK (JDK 17 recommended)."
command -v sdkmanager >/dev/null || fail "Install Android command-line tools and put sdkmanager on PATH."
[[ -d "$ANDROID_NDK_HOME" ]] || fail "Android NDK not found at $ANDROID_NDK_HOME. Install NDK 26.1.10909125 using sdkmanager or set ANDROID_NDK_HOME."
[[ -f "$SRC/android/Cargo.toml" ]] || fail "Expected android/Cargo.toml under $SRC"

echo "Accepting/installing required Android SDK components..."
yes | sdkmanager --licenses >/dev/null || true
sdkmanager "platform-tools" "platforms;android-34" "build-tools;34.0.0" "ndk;26.1.10909125"

rustup target add aarch64-linux-android
cargo install cargo-apk --locked

cd "$SRC/android"
cargo apk build --release

echo
echo "Build finished. Searching for APK..."
find target -type f -name '*.apk' -print
APK="$(find target -type f -name '*.apk' -print -quit)"
[[ -n "$APK" ]] || fail "cargo-apk returned without an APK; inspect the build output above."
OUT="$SRC/usbmon-android-aarch64.apk"
cp "$APK" "$OUT"
echo "APK copied to: $OUT"
echo "Install with: adb install -r \"$OUT\""
