# MouseGlass

Widget desktop Windows 11 ("liquid glass") untuk melihat baterai mouse wireless (Logitech,
G-Wolves, WLmouse, ATK, CRDRAKO) dan mengubah sebagian settingnya.

- Widget selalu tampil di kanan atas, di bawah jendela lain. Klik ikon tray untuk sembunyikan/tampilkan.
- Hanya mouse yang sedang aktif yang ditampilkan.
- Klik kartu mouse untuk membuka panel setting (DPI, polling rate, dan lain-lain, tergantung mouse).
  Setiap perubahan dibaca ulang dari mouse.

## Peringatan
- Gunakan dengan risiko sendiri. Aplikasi ini menulis setting ke mouse lewat protokol hasil
  reverse engineering, dan hanya diuji pada model milik pembuatnya.
- WLmouse yang tersambung lewat kabel sengaja diblokir: perintah ke mode itu pernah membuat kursor
  macet sampai mouse dicabut dan dinyalakan ulang.

## Lihat desainnya
Buka `ui/index.html` di browser untuk mode preview dengan data contoh.

## Setup (Windows)
1. Install Rust: https://rustup.rs (toolchain MSVC, plus "Desktop development with C++" dari Visual Studio Build Tools).
2. `cargo install tauri-cli --version "^2" --locked`
3. `cd src-tauri` lalu `cargo tauri dev`

Build installer: `cargo tauri build` (hasilnya di `src-tauri/target/release/bundle/nsis/`), atau klik dua kali `update.cmd`.

Tes: `node --test tests/*.test.js` dan `cargo test --lib` (di `src-tauri/`).

## Menambahkan mouse
1. Buka web driver mouse-nya di Chrome, tekan F12, paste isi `tools/hid-sniffer.js` ke Console, lalu klik Connect.
2. Tunggu sekitar 30 detik, catat % baterai yang tampil di halaman.
3. Ketik `__hidsave()`, simpan hasilnya ke `sniffs/<brand>.json` beserta % baterainya.
4. Tambahkan driver di `mice.json`. Skema dan langkahnya ada di `CLAUDE.md`.

Config aktif: `%APPDATA%\id.nyoman.mouseglass\mice.json` (bisa dibuka lewat menu tray atau tombol ⚙).
Perubahan dibaca otomatis.

## Lisensi dan kredit
- [AGPL-3.0-or-later](LICENSE).
- Panel setting dan auto-detect memakai [`@openmouse/protocol`](https://www.npmjs.com/package/@openmouse/protocol)
  0.66.0 (AGPL-3.0-or-later), disertakan di `ui/vendor/openmouse-protocol/`.
- Protokol Logitech HID++ merujuk [Solaar](https://github.com/pwr-Solaar/Solaar).
- Nama dan logo brand di `ui/logos/` adalah merek dagang pemiliknya masing-masing dan tidak
  tercakup lisensi proyek ini. Proyek ini tidak berafiliasi dengan brand mana pun.
