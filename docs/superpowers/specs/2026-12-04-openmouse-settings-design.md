# MouseGlass: auto-detect mouse dan panel setting

## Tujuan dan alasan
Pemilik mengoleksi mouse dari banyak merek. Mouse baru harus dikenali cukup dengan mencolok
dongle (tanpa sniffing manual), dan setting pentingnya bisa diubah dari widget.

## Goal
1. Dongle yang didukung paket `@openmouse/protocol` otomatis muncul di widget beserta baterainya.
2. Klik kartu membuka panel liquid glass di samping widget untuk mengubah setting.
3. Saat panel tertutup, beban idle sama seperti sekarang.

## Bukan goal
Update firmware, pairing ulang, macro, remap tombol, editor RGB, keyboard, controller.

## Anti-goal (dianggap gagal)
- Mouse jadi macet atau setting berubah tanpa diminta.
- Tujuh mouse yang sudah jalan jadi rusak atau lebih lambat terbaca.
- Panel menampilkan nilai yang sebenarnya tidak tersimpan di mouse.

## Batasan
- `ui/` tetap HTML/CSS/JS tanpa framework dan bundler. File `dist` paket disalin sekali ke
  `ui/vendor/` (versi dikunci, mulai dari 0.66.0). **Download butuh izin pemilik.**
- Paket berlisensi AGPL-3.0-or-later: MouseGlass ikut AGPL. Sertakan LICENSE.
- Beast G (36a7:a861) dan Beast Max lewat kabel tidak boleh dikirimi perintah apa pun.
- Teks UI bahasa Inggris, gaya liquid glass, tanpa animasi yang jalan terus.

## Pendekatan yang dipertimbangkan
1. **Hibrida (dipilih).** Rust membaca baterai; panel memakai paket JS lewat WebHID tiruan.
   Ratusan mouse langsung didukung; biayanya AGPL dan lapisan jembatan.
2. Semua driver ditulis di Rust. Ringan, tapi tiap merek harus ditulis sendiri.
3. Buka control.openmouse.app di Chrome. Hampir tanpa kerja, tapi tidak ada panel di widget.

## Bagian-bagian

### Jembatan WebHID
- JS: objek berbentuk `HIDDevice` (`open`, `close`, `sendReport`, `sendFeatureReport`,
  `receiveFeatureReport`, event `inputreport`, `collections`).
- Rust: perintah Tauri yang meneruskan ke hidapi. `collections` disusun dari report descriptor.
  Di Windows tiap collection punya path sendiri, jadi harus digabung per interface seperti WebHID.
- Input report hanya dibaca saat panel terbuka.

### Auto-detect
- Berjalan saat daftar perangkat HID berubah. Perangkat yang sudah ada di `mice.json` tetap memakai
  driver Rust yang sekarang.
- Perangkat baru diberikan ke `createSupportedClient()`. Kalau ada driver, panggil hanya operasi
  baca (`readStatus`). Kalau tidak ada, tidak dikirimi apa pun.
- Mouse yang ditemukan disimpan terpisah (`detected.json`), tidak menimpa `mice.json`.
- Baterainya dibaca lewat paket JS (belum ada driver Rust), di WebView widget, mengikuti
  interval polling yang sama.

### Panel setting (layout B)
- Window terpisah, tampil di atas, di kiri widget. Dibuat saat kartu diklik, dihancurkan saat
  ditutup atau kehilangan fokus.
- Header: nama, baterai, tombol tutup, link "Open app" (G HUB / web driver, fungsi klik lama).
- Tab: **Sensor** (DPI, polling rate, lift-off, motion sync, angle snapping, ripple),
  **Click** (actuation / rapid trigger, debounce, mode khusus klik),
  **More** (sleep, competitive/performance mode, mode lain yang penting).
- Baris dan tab hanya muncul kalau driver melaporkan nilainya.
- Catatan pemilik: **competitive mode ada di CRDRAKO KO-ONE, bukan di G Pro** (mockup keliru).
  Perlu dicek di tahap 2 apakah paket melaporkannya untuk model ini. Status: disetujui pemilik
  2026-12-04.
- Tiap perubahan langsung ditulis, lalu dibaca ulang. Gagal = nilai lama kembali dan ada pesan.
- Model yang ditandai belum terverifikasi oleh paket diberi label "Unverified model".
- Selama panel terbuka, polling Rust untuk mouse itu dijeda agar balasan tidak tertukar.
- Mouse tidur: panel menampilkan "Move the mouse to wake it".

## Urutan kerja
0. **Spike:** jembatan minimal, `readStatus` satu mouse (WLmouse lewat dongle). Kalau gagal,
   berhenti dan bahas ulang.
1. Auto-detect dan baterai.
2. Panel setting, diverifikasi per mouse yang dimiliki.

## Risiko
- Menyusun `collections` dari descriptor di Windows bisa tidak persis sama dengan WebHID.
- Paket memakai import `@openmouse/protocol/...`: perlu import map yang lolos CSP.
- G HUB yang sedang jalan bisa menimpa setting Logitech; panel perlu memberi tahu.
- Dua dongle ATK identik: panel harus memakai `identify` yang sudah ada untuk memilih dongle.

## Diserahkan ke pelaksana
Bentuk perintah Tauri, struktur file, rincian visual di dalam gaya yang sudah ada, penempatan
setting khusus merek ke salah satu dari tiga tab.
