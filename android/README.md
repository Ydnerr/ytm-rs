# Ferro, or Aeri on Android

The app is the desktop's: its Rust entry point, egui interface, player, YouTube Music
backend, themes and translations. `src/phone.rs` has what a phone changes, and
`src/android/` and `android/native/` what Android needs around it:

| Where | What |
|---|---|
| `android/native/AeriActivity.java` | the window, signing in, the file picker, links, sharing the log |
| `android/native/PlayerService.java` | the notification, the lock screen, audio focus, headset buttons |
| `src/android/` | calls to and from Java, a tap or a scroll, the space between the phone's bars |
| `android/ferro.svg` | the logo. The launcher, the status bar and the app itself have copies of it (`res/drawable/`, `ferro.ico`) |
| `vendor/winit` (`ytm-rs:` notes) | an app without a window goes on, so the next song plays |

Where the text says Aeri it says Ferro here: `NAME` in `src/main.rs`.

In portrait it has the phone layout. On its side it is wide enough for the desktop's.

## Building

On x86-64 Linux with a JDK (17 or newer), stable Rust, Android SDK Platform 35, Build Tools
35.0.0, NDK r27c, libclang, GCC, Perl, Make, zip and binutils. `ANDROID_HOME` and
`ANDROID_NDK_HOME` point at the SDK and the NDK:

    rustup target add aarch64-linux-android
    PROFILE=release android/native/build.sh aarch64

The APK is `android/build/native/Aeri-Native.apk`. Without `PROFILE` it builds faster and runs
slower. For an emulator, use `x86_64` in both lines.

| Variable | |
|---|---|
| `VERSION_CODE` | has to go up for an update to install over the last one |
| `DEBUG_APK=1` | `adb shell run-as` reaches the app's files |

`android/build/debug.jks` signs it, and is made if it isn't there. An update has to be signed
with the same key, or Android wants the old app removed first, with its data. Keep it private.

`android/native/Cargo.toml` is a manifest of its own. After taking a newer Aeri, bring its
dependencies and version in line with the one at the root.

The workflow [aeri-android.yml](https://github.com/Ydnerr/pmos-build/blob/aeri-android/.github/workflows/aeri-android.yml)
builds it, and tries it in an emulator: songs with the screen off and in doze, a phone call,
headset buttons, Back, turning it, and what a frame costs.

## Touch tests

    cargo test --manifest-path android/touch-tests/Cargo.toml

They run the touch input of `src/android/layout.rs` on a desktop, without a device: taps,
swipes that arrive all at once, the first swipe, canceled touches, sliders, and rotation.
