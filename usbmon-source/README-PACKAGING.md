# USBMon packaging bundle

- `usbmon_0.1.0~alpha1_all.deb`: installable Debian package for Zorin/Debian.
- `host/`: Rust GNOME/PipeWire host source.
- `android/`: Rust native-activity Android companion source.
- `BUILD-ANDROID.sh`: builds the APK on a machine with Rust, Android SDK and NDK.

The DEB is a source/launcher package: it compiles the Rust host on first run.
No APK is included because the build environment does not have Rust, Android
SDK or NDK installed. The source has not been compiled or runtime-tested.
