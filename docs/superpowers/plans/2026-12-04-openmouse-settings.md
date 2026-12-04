# OpenMouse Auto-detect & Settings Panel Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Mouse baru dikenali dari dongle-nya, dan setting penting bisa diubah dari panel di samping widget.

**Architecture:** Rust tetap membaca baterai 7 mouse lama. `@openmouse/protocol` (disalin ke `ui/vendor/`) berjalan di WebView di atas WebHID tiruan yang meneruskan I/O ke hidapi lewat perintah Tauri.

**Tech Stack:** Rust, Tauri 2, hidapi 2.6, JS ES modules tanpa bundler, `node --test`.

**Spec:** `docs/superpowers/specs/2026-12-04-openmouse-settings-design.md`

## Global Constraints

- `@openmouse/protocol` dikunci di **0.66.0**; download butuh izin pemilik di chat.
- Tanpa framework/bundler. Lisensi proyek menjadi AGPL-3.0-or-later.
- `36a7:a861` dan `36a7:a881` (WLmouse lewat kabel): tidak pernah dibuka atau dikirimi apa pun, ditolak di Rust.
- Dilarang memanggil fungsi firmware, pairing, atau factory reset dari paket.
- UI bahasa Inggris, liquid glass, tanpa animasi berulang.
- Chat dengan pemilik bahasa Indonesia; komentar kode bahasa Inggris.
- App yang butuh `%APPDATA%` asli dijalankan pemilik dari terminalnya / installer (bukan dari sesi Claude).

## Review Focus

1. Mouse tidur saat panel dibuka: pesan "Move the mouse to wake it", tanpa nilai palsu.
2. Tulis gagal / dongle dicabut di tengah: nilai lama kembali, ada pesan, polling tidak tertinggal ter-pause.
3. Dua dongle ATK identik: panel mengenai mouse yang diklik, bukan yang lain.
4. Panel ditutup saat operasi berjalan: handle ditutup, polling dilanjutkan.
5. G HUB sedang jalan: panel memberi tahu bahwa G HUB bisa menimpa setting.

---

### Task 1: Repo dan vendor paket

**Files:** Create `ui/vendor/openmouse-protocol/`, `ui/vendor/VERSION`, `LICENSE`

- [ ] **Step 1:** `git init` di `mouse-glass/`, pastikan `.gitignore` memuat `target/` dan `.superpowers/`, commit keadaan sekarang.
- [ ] **Step 2:** Minta izin download (nama paket, 0.66.0, sumber registry.npmjs.org, ~10 MB).
- [ ] **Step 3:** `npm pack @openmouse/protocol@0.66.0` di folder scratchpad kosong; ekstrak; salin `package/dist/**/*.js`, `*.d.ts`, `LICENSE`. Jangan jalankan `npm install`.
- [ ] **Step 4:** Verifikasi: daftar import bare (`grep -rhoE "from \"[^.][^\"]*\""`) hanya `@openmouse/protocol/...`. Dependency lain = berhenti dan lapor.
- [ ] **Step 5:** Commit.

### Task 2: Parser report descriptor

**Files:** Create `src-tauri/src/hid/descriptor.rs`; Modify `src-tauri/src/hid/mod.rs`

**Interfaces — Produces:** `parse(desc: &[u8]) -> Vec<Collection>`; `Collection { usage_page: u16, usage: u16, input_reports, output_reports, feature_reports: Vec<ReportInfo>, children: Vec<Collection> }`; `ReportInfo { report_id: u8, items: Vec<ReportItem> }`; `ReportItem { report_size: u32, report_count: u32 }`. Semua `Serialize` camelCase.

- [ ] **Step 1: Test gagal**

```rust
#[test]
fn unnumbered_feature_report() {
    let c = parse(&[0x06,0xff,0xff,0x09,0x00,0xa1,0x01,0x75,0x08,0x95,0x40,0xb1,0x02,0xc0]);
    assert_eq!((c[0].usage_page, c[0].usage), (0xffff, 0));
    let r = &c[0].feature_reports[0];
    assert_eq!((r.report_id, r.items[0].report_size, r.items[0].report_count), (0, 8, 64));
}
#[test]
fn numbered_input_and_output() {
    let c = parse(&[0x06,0x02,0xff,0x09,0x02,0xa1,0x01,0x85,0x08,0x75,0x08,0x95,0x10,
                    0x09,0x02,0x81,0x02,0x09,0x02,0x91,0x02,0xc0]);
    assert_eq!(c[0].input_reports[0].report_id, 8);
    assert_eq!(c[0].output_reports[0].items[0].report_count, 16);
}
#[test]
fn truncated_descriptor_does_not_panic() { parse(&[0x06, 0xff]); }
```

- [ ] **Step 2:** `cargo test --lib descriptor` → gagal compile.
- [ ] **Step 3:** Implement `parse` (short items; global: usage page, report id/size/count, push/pop; local: usage; main: collection/end/input/output/feature).
- [ ] **Step 4:** `cargo test --lib` → semua lulus. **Step 5:** Commit.

### Task 3: Jembatan WebHID

**Files:** Create `src-tauri/src/hid/group.rs`, `src-tauri/src/bridge.rs`, `ui/hidshim.js`, `ui/tests/hidshim.test.js`; Modify `src-tauri/src/main.rs`

**Interfaces — Consumes:** `descriptor::parse`.
**Produces:**
- `group_key(path: &str) -> String`; `is_blocked(vid: u16, pid: u16) -> bool`
- Perintah: `hid_list() -> Vec<{key,vendorId,productId,productName,collections}>`, `hid_open(key)`, `hid_close(key)`, `hid_send(key, kind: "output"|"feature", reportId, data: Vec<u8>)`, `hid_get_feature(key, reportId, length) -> Vec<u8>`; event `hid-input {key, reportId, data}`.
- JS: `createHid({invoke, listen})` → `{ getDevices(): Promise<HIDDevice[]> }`.

- [ ] **Step 1: Test gagal (Rust)**

```rust
#[test]
fn collections_of_one_interface_share_a_key() {
    let a = group_key(r"\\?\HID#VID_373B&PID_1278&MI_01&Col01#c&154719a2&0&0000#{g}");
    let b = group_key(r"\\?\HID#VID_373B&PID_1278&MI_01&Col05#c&154719a2&0&0004#{g}");
    let other = group_key(r"\\?\HID#VID_373B&PID_1278&MI_01&Col01#c&99999999&0&0000#{g}");
    assert_eq!(a, b);
    assert_ne!(a, other); // second identical dongle
}
#[test]
fn wired_wlmouse_is_blocked() {
    assert!(is_blocked(0x36a7, 0xa861) && is_blocked(0x36a7, 0xa881));
    assert!(!is_blocked(0x36a7, 0xa860));
}
```

- [ ] **Step 2: Test gagal (JS)** — dengan `invoke` palsu: `sendReport(8, new Uint8Array([1,2]))` memanggil `hid_send` dengan `{kind:"output", reportId:8, data:[1,2]}`; `receiveFeatureReport(0)` mengembalikan `DataView` dengan byte dari `hid_get_feature`; event `hid-input` memicu listener `inputreport` hanya untuk device dengan `key` sama, dengan `data` berupa `DataView`.
- [ ] **Step 3:** Implement. `hid_send`/`hid_get_feature` memilih collection berdasarkan report id dari descriptor; `hid_list` melewati device `is_blocked`; thread pembaca input hidup hanya selama device dibuka.
- [ ] **Step 4:** `cargo test --lib` dan `node --test ui/tests/` lulus. **Step 5:** Commit.

### Task 4: Spike — baca satu mouse lewat jembatan (GERBANG)

**Files:** Create `ui/spike.html`, `ui/spike.js` (throwaway); import map di halaman itu; Modify `tauri.conf.json` hanya jika CSP menolak import map (pakai hash, bukan `unsafe-inline`).

- [ ] **Step 1:** Halaman memanggil `createSupportedClient(device)` untuk `36a7:a880` / `36a7:a860` lewat dongle, lalu hanya `readStatus()`.
- [ ] **Step 2:** Verifikasi: `batteryPercent` sama (±2) dengan `hidlist probe`. Tidak ada operasi tulis setting.
- [ ] **Step 3:** Ulangi untuk G Pro, ATK F1, CRDRAKO, G-Wolves; catat mana yang punya driver.
- [ ] **Step 4:** Lapor hasil ke pemilik. Kalau WLmouse gagal, **berhenti** dan bahas ulang desain. Hapus file spike.

### Task 5: Auto-detect dan baterai

**Files:** Create `ui/detect.js`, `ui/tests/detect.test.js`, `src-tauri/src/detected.rs`; Modify `ui/app.js`, `src-tauri/src/rawinput.rs` atau poller (pemicu saat daftar HID berubah)

**Interfaces — Produces:** `unknownDevices(devices, config) -> HIDDevice[]`; `toBattery(status) -> {battery: number|null, charging: boolean}`; perintah `save_detected(list)`, `load_detected()`; entri `{id, name, brand, vid, pid}` di `detected.json`.

- [ ] **Step 1: Test gagal**
  - device dengan vid/pid di `mice.json` (termasuk bentuk daftar `pid`) tidak dikembalikan
  - `toBattery({batteryPercent:46,batteryState:"Charging"})` → `{battery:46,charging:true}`
  - `toBattery({batteryPercent:null,batteryState:"Unknown"})` → `{battery:null,charging:false}`
- [ ] **Step 2:** Jalankan → gagal. **Step 3:** Implement; device tanpa driver tidak dikirimi apa pun; `mice.json` tidak pernah ditulis.
- [ ] **Step 4:** Test lulus; cek manual: cabut entri satu mouse dari `mice.json` sementara → muncul kembali otomatis; 7 mouse lain tidak berubah.
- [ ] **Step 5:** Commit.

### Task 6: Model panel (baris dan tulis-lalu-baca)

**Files:** Create `ui/panel/rows.js`, `ui/panel/apply.js`, `ui/tests/panel.test.js`

**Interfaces — Produces:** `buildTabs(status) -> {sensor: Row[], click: Row[], more: Row[]}`, `Row = {id, label, type: "number"|"choice"|"toggle", value, options?}`; `applySetting(client, row, value) -> Promise<{ok, status, error?}>`.

- [ ] **Step 1:** Dari `.d.ts` yang di-vendor, catat nama setter tiap field untuk driver milik pemilik, dan bentuk `analogButtonTuning` / `magneticButtons` (actuation). Tulis tabelnya di `ui/panel/rows.js`.
- [ ] **Step 2: Test gagal**
  - field `null`/tidak ada → tidak ada baris; tab kosong → array kosong
  - `pollingRateHz:8000, supportedPollingRates:[1000,8000]` → baris choice di `sensor`
  - `hitscanCompetitiveMode:false` → toggle di `more`
  - client palsu yang menyimpan nilai lain → `ok:false` dan `status` berisi nilai asli
  - setter melempar error → `ok:false`, `error` berisi pesannya
- [ ] **Step 3:** Implement. **Step 4:** Lulus. **Step 5:** Commit.

### Task 7: Window panel liquid glass

**Files:** Create `ui/panel/index.html`, `ui/panel/panel.js`, `ui/panel/panel.css`, `src-tauri/src/panel.rs`; Modify `main.rs`, `poller.rs`, `ui/app.js`, `capabilities/default.json`, `CLAUDE.md`

**Interfaces — Consumes:** `createHid`, `buildTabs`, `applySetting`, `open_settings(id)` (jadi tombol "Open app"). **Produces:** perintah `open_panel(id)`; `Shared::pause(id)`, `Shared::resume(id)`.

- [ ] **Step 1: Test gagal (Rust):** mouse yang di-pause dilewati `poll_all` dan memakai nilai cache; setelah `resume` dibaca lagi.
- [ ] **Step 2:** Implement window: selalu di atas, kiri widget, dihancurkan saat blur (pakai pengaman 300 ms yang sama seperti flyout dulu); `resume` dipanggil di event destroy, bukan dari JS.
- [ ] **Step 3:** Implement UI layout B (tab Sensor/Click/More), label "Unverified model", pesan tidur, pesan G HUB untuk Logitech, dongle ATK dipilih dengan `identify` dari config.
- [ ] **Step 4:** Test lulus; pemilik memverifikasi per mouse: baca → ubah polling rate → cek di app resmi → kembalikan. Tiap Review Focus dicek satu kali.
- [ ] **Step 5:** `cargo tauri build`, update `CLAUDE.md` (aturan npm/lisensi), commit.
