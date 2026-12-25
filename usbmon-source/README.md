# usbmon: Android as a second monitor (Debian, GNOME Wayland)

## Host
    sudo apt install cargo adb pkg-config libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev \
      gstreamer1.0-pipewire gstreamer1.0-plugins-{good,bad,ugly} gstreamer1.0-vaapi va-driver-all
    cd host && cargo build --release

## Android app (needs rustup, Android SDK + NDK, ANDROID_HOME and ANDROID_NDK_ROOT set)
    rustup target add aarch64-linux-android
    cargo install cargo-apk
    cd android && cargo apk run

## Run (open the app first)
USB debugging (recommended):

    adb forward tcp:5000 tcp:5000
    host/target/release/usbmon-host 127.0.0.1:5000 h264 va 60 30

USB tethering: use the phone's IP (the gateway in `ip route` for the USB interface):

    host/target/release/usbmon-host 192.168.x.y:5000

Arguments: address, h264|h265, va|x264|nv, fps, Mbit/s, optional WxH override.
Tethering has no encryption or authentication; use it only on a trusted link.

## Fractional scaling
Settings > Displays > select the virtual monitor > Scale. If fractions are missing
(this replaces other experimental Mutter features):

    gsettings set org.gnome.mutter experimental-features "['scale-monitor-framebuffer']"
