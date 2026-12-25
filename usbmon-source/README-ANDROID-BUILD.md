# Building USBMon Android APK on Zorin OS

This project is a Rust Android NativeActivity application. The APK must be
built with Rust's Android target plus Google's Android SDK and NDK.

## Prerequisites

1. Install a JDK (JDK 17 recommended).
2. Install Android Studio, or the Android command-line tools.
3. In SDK Manager install Android SDK Platform 34, Build-Tools 34.0.0,
   Platform-Tools, and NDK 26.1.10909125.
4. Ensure `sdkmanager` is on PATH and set `ANDROID_HOME` to your SDK directory.
5. Install Rust using rustup.

Example environment (adjust SDK path):
```sh
export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_SDK_ROOT="$ANDROID_HOME"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/26.1.10909125"
export PATH="$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$PATH"
```

Then run:
```sh
./build-android-zorin.sh
```

The script installs the `aarch64-linux-android` Rust target and `cargo-apk`,
builds the release APK, and copies it to `usbmon-android-aarch64.apk`.

## Install and connect

```sh
adb install -r usbmon-android-aarch64.apk
adb forward tcp:5000 tcp:5000
```
Open USBMon on Android, then run the Linux host:
```sh
usbmon-host 127.0.0.1:5000 h264 va 60 30
```

## Caveats

This is a build helper, not evidence that the source currently compiles. The
initial Android source has not yet been compiled or device-tested. If Cargo
reports API or linker errors, retain the complete error output; the exact
crate versions and NDK setup will determine the fix. The APK target is
64-bit ARM (`arm64-v8a`); add other Rust Android targets and ABI packaging
only after the first device build succeeds.


## Dumb one-command workflow

After the prerequisites above are installed and USB debugging is enabled on
the tablet, connect it by USB, unlock it and accept the computer's RSA prompt.
Then run from this folder:

```sh
./install-and-run-tablet.sh
```

It checks the connected device, builds the ARM64 APK, installs it, creates
`adb forward tcp:5000 tcp:5000`, and launches the app. To uninstall:

```sh
adb uninstall dev.usbmon
```

The script expects the Android SDK Platform 34 and an NDK installed via
Android Studio's SDK Manager. It does not unlock, root, flash, or modify the
tablet's bootloader/system partition.
