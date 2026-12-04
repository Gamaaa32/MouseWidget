# MouseGlass

Widget tray Windows 11 untuk melihat baterai semua mouse wireless (Logitech, G-Wolves, WLmouse,
ATK, CRDRAKO) dalam satu panel kaca (Acrylic). Ringan: panel cuma hidup saat dibuka, sisanya
hanya ikon tray dan satu thread polling.

## Lihat desainnya
Buka `ui/index.html` langsung di browser untuk mode preview dengan data contoh (ikut tema terang/gelap sistem).

## Setup (Windows)
1. Install Rust: https://rustup.rs (pilih toolchain MSVC, plus "Desktop development with C++" dari Visual Studio Build Tools).
2. `cargo install tauri-cli --version "^2" --locked`
3. `cd src-tauri` lalu `cargo tauri dev`

Build installer: `cargo tauri build` (hasilnya ada di `src-tauri/target/release/bundle/nsis/`).

## Menambahkan mouse
1. Buka web driver mouse-nya di Chrome, tekan F12, paste isi `tools/hid-sniffer.js` ke Console, lalu klik Connect.
2. Tunggu sekitar 30 detik, lalu catat % baterai yang tampil di halaman.
3. Ketik `__hidsave()`, paste hasilnya ke `sniffs/<brand>.json`, dan tulis % baterainya juga.
4. Minta Claude Code: "tambahkan driver untuk sniffs/<brand>.json". Detail workflow-nya ada di CLAUDE.md.

Config aktif ada di `%APPDATA%\id.nyoman.mouseglass\mice.json` (bisa dibuka lewat menu tray atau tombol ⚙). Perubahan dibaca otomatis tanpa perlu restart.
