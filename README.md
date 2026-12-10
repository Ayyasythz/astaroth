<p align="center">
  <img src="icons/icon.png" width="128" alt="Astaroth icon">
</p>

<h1 align="center">Astaroth</h1>

<p align="center">Synced Spotify lyrics in a Dynamic Island-style overlay for macOS.</p>

Astaroth shows the line being sung in a small pill at the top center of your screen. Music keeps playing in Spotify; Astaroth only reads what is playing and displays the lyrics.

## Features

- **Compact pill** over the menu bar with the album art, the current lyric line with a karaoke-style sweep, and an equalizer tinted with the album's accent color.
- **Expanded view on hover** with a blurred album-art backdrop, scrolling lyrics, a progress bar, and previous / play-pause / next controls.
- Visible on every Space, including over fullscreen apps, and never steals focus when clicked.
- Hugs the notch on MacBooks that have one.
- No Spotify login and no API keys.

## Install

Requires macOS 12+ on Apple Silicon and the Spotify desktop app.

```sh
brew install --cask Ayyasythz/tap/astaroth
```

Open **Astaroth** from Spotlight or Launchpad. It has no Dock icon. On first launch, macOS asks whether it may control Spotify. To start it at login, add it under System Settings → General → Login Items.

The app is not notarized by Apple. The cask removes the quarantine attribute after install so Gatekeeper does not block it.

Quit it with `pkill -x astaroth`. Uninstall it with `brew uninstall --cask astaroth`.

## How it works

| Part | Source |
|---|---|
| Track and playback position | AppleScript to the Spotify desktop app, polled every second; the UI interpolates between polls |
| Lyrics | [LRCLIB](https://lrclib.net) (synced LRC), cached per track |
| Window | Tauri v2; the window is turned into a non-activating `NSPanel` at a level above the menu bar |

```
src/
  main.rs     state, polling loop, hover detection and click-through
  spotify.rs  reads and controls Spotify through osascript
  lyrics.rs   fetches and parses lyrics from LRCLIB
  island.rs   macOS window setup (panel, level, position, notch)
ui/           markup, styles and animation (plain HTML/CSS/JS, no bundler)
icons/        app icons; icon.svg is the source
```

## Run from source

Requires macOS, Rust and the Spotify desktop app.

```sh
cargo run
```

To build the `.app`:

```sh
cargo install tauri-cli
cargo tauri build
```

## Releasing

1. Bump `version` in `Cargo.toml` and `tauri.conf.json`.
2. Build and zip:
   ```sh
   cargo tauri build
   ditto -c -k --keepParent target/release/bundle/macos/Astaroth.app Astaroth_X.Y.Z_aarch64.zip
   shasum -a 256 Astaroth_X.Y.Z_aarch64.zip
   ```
3. `gh release create vX.Y.Z Astaroth_X.Y.Z_aarch64.zip`
4. Update `version` and `sha256` in `Casks/astaroth.rb` in [homebrew-tap](https://github.com/Ayyasythz/homebrew-tap).

To change the icon, edit `icons/icon.svg`, render it to a 1024×1024 PNG, and run `cargo tauri icon <png> -o icons`. Then delete the Android, iOS and Windows outputs it adds.

## Tuning

- `LEAD_MS` in `ui/main.js` shifts when lyric lines appear, if they feel early or late.
- Window size: `WIDTH`/`HEIGHT` in `src/island.rs` and in `tauri.conf.json`.
