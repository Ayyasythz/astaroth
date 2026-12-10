# Astaroth

Lirik Spotify yang sinkron, tampil di island kecil di tengah atas layar macOS, mirip Dynamic Island. Lagunya tetap diputar dari Spotify; Astaroth hanya membaca lagu yang sedang main dan menampilkan liriknya.

## Fitur

- **Mode ringkas**: pil hitam di atas menu bar berisi cover, baris lirik yang sedang dinyanyikan (dengan sapuan ala karaoke), dan equalizer yang warnanya diambil dari cover album.
- **Mode expanded** saat kursor diarahkan: latar cover yang di-blur, lirik bergulir, progress bar, serta tombol prev / play-pause / next.
- Tampil di semua Space, termasuk di atas app fullscreen, dan tidak merebut fokus saat diklik.
- Di MacBook dengan notch, island menempel ke notch.
- Tanpa login Spotify dan tanpa API key.

## Cara kerja

| Bagian | Sumber |
|---|---|
| Lagu dan posisi putar | AppleScript ke app Spotify desktop, tiap 1 detik; posisi diinterpolasi di UI |
| Lirik | [LRCLIB](https://lrclib.net) (format LRC tersinkron), di-cache per lagu |
| Window | Tauri v2; window diubah menjadi `NSPanel` non-activating di level di atas menu bar |

```
src/
  main.rs     state, loop polling, deteksi hover/click-through
  spotify.rs  baca status dan kontrol Spotify lewat osascript
  lyrics.rs   ambil dan parse lirik dari LRCLIB
  island.rs   pengaturan window macOS (panel, level, posisi, notch)
ui/           tampilan dan animasi (HTML/CSS/JS tanpa bundler)
```

## Instal

Butuh macOS 12+ di Apple Silicon dan app Spotify desktop.

```sh
brew install --cask Ayyasythz/tap/astaroth
```

Buka **Astaroth** dari Spotlight atau Launchpad. App ini tidak muncul di Dock. Saat pertama kali dibuka, macOS akan meminta izin agar app ini boleh mengontrol Spotify. Supaya berjalan otomatis saat login, tambahkan lewat System Settings → General → Login Items.

App ini tidak dinotarisasi Apple. Cask-nya menghapus atribut karantina setelah instal supaya Gatekeeper tidak menolaknya.

Untuk menutupnya: `pkill -x astaroth`. Untuk menghapusnya: `brew uninstall --cask astaroth`.

## Menjalankan dari source

Butuh macOS, Rust, dan app Spotify desktop.

```sh
cargo run
```

Saat pertama kali dijalankan, macOS akan meminta izin agar app ini boleh mengontrol Spotify.

Untuk membuat `.app`:

```sh
cargo install tauri-cli
cargo tauri build
```

## Merilis versi baru

1. Naikkan `version` di `Cargo.toml` dan `tauri.conf.json`.
2. Build dan zip:
   ```sh
   cargo tauri build
   ditto -c -k --keepParent target/release/bundle/macos/Astaroth.app Astaroth_X.Y.Z_aarch64.zip
   shasum -a 256 Astaroth_X.Y.Z_aarch64.zip
   ```
3. `gh release create vX.Y.Z Astaroth_X.Y.Z_aarch64.zip`
4. Perbarui `version` dan `sha256` di `Casks/astaroth.rb` pada [homebrew-tap](https://github.com/Ayyasythz/homebrew-tap).

## Pengaturan

- `LEAD_MS` di `ui/main.js`: geser waktu tampil lirik kalau terasa terlalu cepat atau lambat.
- Ukuran window: `WIDTH`/`HEIGHT` di `src/island.rs` dan `tauri.conf.json`.
