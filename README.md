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

## Menjalankan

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

## Pengaturan

- `LEAD_MS` di `ui/main.js`: geser waktu tampil lirik kalau terasa terlalu cepat atau lambat.
- Ukuran window: `WIDTH`/`HEIGHT` di `src/island.rs` dan `tauri.conf.json`.
