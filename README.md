<div align="center">
  <img src="assets/icon/icon.png" alt="Aeri A app icon" width="96">
  <h1>Aeri A</h1>
  <p><strong>YouTube Music on Android, without a browser.</strong></p>
</div>

> **This is a changed version, and not the official Android app.** [Aeri](https://github.com/grapedjuice/ytm-rs) is made by grapedjuice and its contributors, for Windows, macOS and Linux desktops. The Android part comes from [jekooo2814's port](https://github.com/grapedjuice/ytm-rs/pull/1172). This branch puts [our layout for phones](https://github.com/Ydnerr/ytm-rs/tree/phone) on it. Please report problems [here](https://github.com/Ydnerr/pmos-build/issues), not to them.

It is being tested, and there is no release yet.

## What it needs

A 64-bit ARM phone with Android 8 or newer. It installs beside the official app: its ID is `io.github.ydnerr.aeri`.

## What it does

- Search and play songs, with or without an account. Signing in brings your playlists, liked songs and history.
- Go on playing with the screen off or another app in front. The notification, the lock screen and headset buttons have the controls.
- Home starts with **Song mix**, the 20 songs you played last.
- Lyrics, Up next, Related, downloads, an equalizer, themes, and the accent color of Android 12 and newer.
- On its side, the phone gets the desktop layout.

Android has nothing for these, so they are not in it: recognizing what plays, removing vocals (Sing), the mini player, Discord, keyboard shortcuts, and updates from inside the app.

## If something is wrong

- **The music stops with the screen off.** Some phones end apps they think are idle. Let Aeri A run in the background in the phone's battery settings.
- **Something else.** Settings › About › Log files › Open shares the app's log as text. It does not hold your password or your sign-in.

## Building

See [android/README.md](android/README.md).

## License

[GPL-3.0](LICENSE), as Aeri itself. YouTube Music is Google's. This app is not made or endorsed by Google.
