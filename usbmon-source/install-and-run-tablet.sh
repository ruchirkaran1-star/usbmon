#!/usr/bin/env bash
# USBMon: one-command build, install and launch on the connected Galaxy Tab A7.
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ANDROID_DIR="$ROOT/android"
PACKAGE="dev.usbmon"
PORT="5000"

die() { printf '\nERROR: %s\n' "$*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "'$1' is missing. Install/configure the Android + Rust prerequisites first."; }

need adb
need cargo
need rustup
need java

[[ -f "$ANDROID_DIR/Cargo.toml" ]] || die "Cannot find android/Cargo.toml next to this script."

# SDK/NDK checks. sdkmanager is needed only to install missing components.
SDK="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}"
export ANDROID_HOME="$SDK" ANDROID_SDK_ROOT="$SDK"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$(find "$SDK/ndk" -mindepth 1 -maxdepth 1 -type d 2>/dev/null | sort -V | tail -n1 || true)}"
export ANDROID_NDK_ROOT="$ANDROID_NDK_HOME"
[[ -n "$ANDROID_NDK_HOME" && -d "$ANDROID_NDK_HOME" ]] || die "Android NDK not found. Install it in Android Studio > SDK Manager > SDK Tools > NDK (Side by side), then set ANDROID_NDK_HOME."
[[ -d "$SDK/platforms/android-34" ]] || die "Android SDK Platform 34 missing. Install it in Android Studio > SDK Manager > SDK Platforms."

echo "== Checking tablet connection =="
adb start-server >/dev/null
adb devices
if ! adb get-state >/dev/null 2>&1; then
  die "Tablet not authorized. Enable Developer options > USB debugging, reconnect, unlock tablet and accept the RSA prompt."
fi

MODEL="$(adb shell getprop ro.product.model | tr -d '\r')"
echo "Connected device: ${MODEL:-unknown}"
if [[ "$MODEL" != *"SM-T500"* && "$MODEL" != *"Galaxy Tab A7"* ]]; then
  echo "WARNING: connected model does not identify as SM-T500. Continuing anyway."
fi

echo "== Installing Rust Android target =="
rustup target add aarch64-linux-android

if ! cargo apk --version >/dev/null 2>&1; then
  echo "== Installing cargo-apk =="
  cargo install cargo-apk --locked
fi

echo "== Building Android APK (first build can take several minutes) =="
cd "$ANDROID_DIR"
cargo apk build --release

APK="$(find target -type f -name '*.apk' -print | sort | tail -n1)"
[[ -n "$APK" ]] || die "Build finished but no APK was found under android/target."

echo "== Installing APK =="
adb install -r "$APK"

echo "== Setting up USB port forwarding =="
adb forward --remove "tcp:$PORT" >/dev/null 2>&1 || true
adb forward "tcp:$PORT" "tcp:$PORT"

echo "== Launching USBMon on the tablet =="
adb shell monkey -p "$PACKAGE" 1 >/dev/null
echo
echo "USBMon receiver launched on $MODEL."
echo "On the Linux host, run:"
echo "  usbmon-host 127.0.0.1:$PORT h264 va 60 30"
echo
echo "To remove it later:"
echo "  adb uninstall $PACKAGE"
