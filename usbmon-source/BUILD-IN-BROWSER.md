# Build USBMon in a browser (no Android Studio UI)

You can use GitHub Actions as a cloud build machine. It compiles the Rust
Android app and gives you an APK download in the browser.

1. Sign in to GitHub and create a **private** repository.
2. Upload the contents of this `usbmon-source` folder into the repository.
   The `.github/workflows/android-apk.yml` file must remain at that exact path.
3. Open the repository's **Actions** tab.
4. If prompted, enable workflows. Select **Build USBMon Android APK**.
5. Click **Run workflow** and wait for the job to finish.
6. Open the completed run and download the artifact named
   `usbmon-sm-t500-arm64-apk`. Extract it to get the APK.

This does not run Android Studio in the browser. GitHub's cloud runner does
the compilation; the browser is just used to start the build and download its
result. Keep the repository private because it contains your application
source. GitHub account and Actions usage limits apply.

## Install on the tablet from Zorin

Install Android Platform Tools (ADB) on Zorin, enable USB debugging on the
SM-T500, connect it, accept the authorization prompt, then:

```sh
adb devices
adb install -r usbmon-sm-t500-arm64.apk
adb forward tcp:5000 tcp:5000
adb shell monkey -p dev.usbmon 1
```

The host app must be running on the tablet before the Linux host connects.
Uninstall with:

```sh
adb uninstall dev.usbmon
```

A successful cloud build only proves that the source compiles. It does not
prove the receiver works on the tablet; fix any build errors and perform a
device test before relying on it.
