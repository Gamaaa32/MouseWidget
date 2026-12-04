# MouseGlass — agent notes

Windows 11 tray app that shows the battery of 7 wireless mice from 5 brands in one
"liquid glass" flyout. Owner: Nyoman (CS student, knows JS/TS/Python/C, new-ish to Rust).
Talk to him in Indonesian/English mix; code comments in English.

## Hard requirements
- **As light as possible**, but the owner chose an **always-visible desktop widget** (2026-12-02):
  one transparent WebView pinned top-right, *below* other windows (widget.rs, `always_on_bottom`),
  sized to its content via the `fit_widget` command. Tray click hides/shows it. That WebView costs
  RAM permanently; in exchange: no continuous CSS/JS animation ever, re-render only when content changes.
  Measured on the installed release build: mouse-glass.exe 5.6 MB private + WebView2 ~159 MB private
  (GPU process 69 MB), ~0% CPU. Owner accepted this (2026-12-02); don't trade it away unasked.
  If RAM ever matters: WebView2 flags (disable GPU, fewer processes) or a native Rust-drawn widget.
- Widget shows only mice whose last poll was `online` (asleep/absent/unconfigured are hidden).
  Default poll interval 20 s so a mouse appears soon after it's picked up.
- UI text is English ("Connected", "Charging", ...). Chat with the owner stays Indonesian.
- No frontend framework, no bundler, no npm. `ui/` is plain HTML/CSS/JS served as-is.
- No continuous CSS/JS animation while idle; no polling from JS (Rust emits `state-updated`).
- Must look right at 1920×1080 (100–125% scaling) and 2560×1440 (100–150%). All sizes are
  logical px; Windows scaling handles DPI. `ui_scale` in mice.json is an extra user multiplier.
  Widget window size comes from the page itself (`fit_widget`), so there are no size constants
  to keep in sync between Rust and CSS.

## Layout
```
ui/                    widget UI (index.html, style.css, app.js). Opens in a browser with mock data = design preview.
tools/hid-sniffer.js   paste into DevTools on a web driver page to log WebHID traffic
sniffs/                put captured logs here (<brand>.json + battery % shown at capture time)
src-tauri/
  mice.default.json    default config, copied to %APPDATA%\id.nyoman.mouseglass\mice.json on first run
  src/lib.rs           core, no Tauri: poll_all, cache (state.json), MouseStatus/Snapshot
  src/config.rs        mice.json schema + hex parsing
  src/hid/logitech.rs  HID++ 2.0 (features 0x1004 → 0x1000 → 0x1001)
  src/hid/generic.rs   byte-level request/response driver configured from JSON (web-driver brands)
  src/bin/hidlist.rs   dev CLI: list HID collections / probe configured mice
  src/main.rs          Tauri entry, commands: get_state, refresh, fit_widget, open_settings
  src/poller.rs        shared state, background poll loop, hot-reload of mice.json on change
  src/tray.rs          tray icon, menu (refresh / open config / autostart / quit), tooltip
  src/widget.rs        always-on transparent desktop widget, top-right, fit to content
  src/rawinput.rs      Raw Input listener: switching to another mouse triggers an immediate poll (~1 sample/s)
```

## Commands (run on Windows, from `src-tauri/`)
- Prereqs: Rust (MSVC toolchain), `cargo install tauri-cli --version "^2" --locked`. WebView2 ships with Win11.
- `cargo tauri dev` — run the app (debug build has a console for eprintln!).
- `cargo tauri build` — NSIS installer in `target/release/bundle/nsis/`.
- `cargo run --bin hidlist` — list every HID collection (VID/PID/usage page/serial).
- `cargo run --bin hidlist -- probe <path-to-mice.json> [--loop]` — poll each mouse, print raw `Reading`.
- `cargo test --lib` — parser tests.
- `MOUSEGLASS_CONFIG=<path>` env var overrides the config location.

## Status / what is verified
- Whole app compiles and runs on Windows (Rust 1.100, Tauri 2.13, 2026-12-02). Tests pass.
- Logitech G Pro X3 Superstrike (receiver `046d:c0a9`) verified on real hardware: HID++ 2.0 is on
  collection usage page **0xff43 / usage 0x0302** (not 0xff00/0x0002), device index **0xff**,
  Unified Battery 0x1004 at feature index 0x07. logitech.rs accepts both collection types.
- Tray click, flyout open/close (blur, Esc), ⟳, ⚙, tray menu and mice.json hot-reload verified by the
  owner on Windows. Flyout ignores blur in its first 300 ms (Windows bounces focus right after show).
- Running the app from inside the Claude desktop app (MSIX) redirects %APPDATA% into Claude's package
  folder, so Explorer can't open the config. Owner runs `cargo tauri dev` from his own terminal.
- `cargo run --bin hidlist -- send <vid> <pid> <usage_page> <usage> "<hex bytes>"` writes one raw
  output report and prints replies for 600 ms — use it to test a protocol by hand.
- G-Wolves HTX Ultra 8K and WLmouse Beast G: done (generic driver, verified incl. charging and
  mouse-off). Protocol + caveats in `sniffs/gwolves-wlmouse.md`. **Never poll WLmouse over its
  cable (36a7:a861)** — its vendor interface errors and the mouse froze until power-cycled.
- ATK F1 V3 Ultimate+, CRDRAKO KO-ONE, WLmouse Beast Max: done, see `sniffs/atk-crdrako-beastmax.md`.
  Open gaps: ATK charging flag; CRDRAKO is read via its dongle only (006b, target byte 02;
  on its cable it is 006a and needs target 00).
- ATK X1 Air+ (atk-2): done. Its dongle is identical to the F1's (same vid/pid/serial), told
  apart with `identify` (command 0x12). All 7 mice are configured.

## Adding a web-driver brand (main task)
1. Owner runs `tools/hid-sniffer.js` on the brand's web driver, saves `__hidsave()` output to
   `sniffs/<brand>.json`, and notes the battery % (and charging state) shown on the page.
2. In the log, find the request (`OUT` or `FEAT>`) whose reply (`IN` or `FEAT<`) contains the battery
   value (e.g. 64% = `40`). Drivers usually poll battery periodically → look for a repeating pair.
   Confirm with a second capture at a different % or while charging. Look for a "mouse offline"
   variant of the reply (capture once with the mouse switched off, dongle plugged in).
3. Use the `[DEVICE]` entry: vendor/product id + the collection (usagePage) that owns that report id.
4. Write a `"type": "generic"` driver in mice.json (schema below), then verify with
   `cargo run --bin hidlist -- probe mice.json --loop`.
5. If the protocol needs more than one request/response (e.g. checksum that changes, multi-step),
   add a dedicated module in `src/hid/<brand>.rs` + a `DriverConfig` variant instead of bending generic.
   Note: many web-driver mice put a checksum in the last byte; if it's constant for the battery
   request, the generic driver is fine.

## Config schema (mice.json)
```jsonc
{
  "poll_interval_secs": 60,         // background poll period (min 10)
  "low_battery_threshold": 20,      // red + summary warning at/below this
  "ui_scale": 1.0,                  // extra zoom, e.g. 1.1 on 1440p @100%
  "mice": [{
    "id": "atk-1", "name": "ATK X1 Ultimate", "brand": "atk", "enabled": true,
    "settings": "https://hub.atk.pro/",  // opened on widget click: URL or program path (G HUB)
    "driver": {
      "type": "generic",            // or "logitech" {pid?, device_index?} or "unconfigured"
      "vid": "0x373b", "pid": "0x1084",  // or a list: ["0x5617", "0x5608"] (dongle + wired)
      "usage_page": "0xff02",       // optional but recommended; also "usage", "interface", "serial"
      "pre": [ /* optional Requests sent before `request`, replies ignored */ ],
      "identify": {                 // optional: identical dongles. Ask first, keep only the dongle whose reply matches
        "request": { /* Request */ }, "matches": [ /* recognise the reply */ ], "expect": [ /* must match */ ]
      },
      "request":  { "kind": "output|feature", "report_id": "0x08", "bytes": "04 00 ... 49", "pad_to": 16, "delay_ms": 0 },
      "response": {
        "kind": "input|feature", "report_id": "0x08",
        "matches":  [ { "offset": 0, "value": "0x04", "mask": "0xff" } ],  // identify the reply
        "battery":  { "offset": 5, "mask": "0xff", "max": 100 },          // max 4 => 0..4 levels
        "charging": { "offset": 6, "value": "0x01", "mask": "0xff" },
        "offline":  [ { "offset": 1, "value": "0x01" } ],                 // all match => mouse asleep
        "length": 64                                                       // feature buffer size
      },
      "timeout_ms": 400
    }
  }]
}
```
- `bytes` strings are always hex. Other numbers: plain = decimal, `"0x.."` = hex.
- Offsets count from the first DATA byte, **excluding the report id** — exactly as the sniffer prints.
- Two mice with the same dongle VID/PID → set `serial` (from hidlist) to tell them apart.

## States shown in the UI
`online` (fresh) · `asleep` (dongle present, no answer) · `absent` (dongle unplugged) ·
`unconfigured` · `error` · `pending` (before first poll). Non-online states show the last known
value from `state.json` faded, with "x jam lalu".

## Ideas not done yet (ask before adding — each costs size/RAM)
- Low-battery toast (tauri-plugin-notification) once per mouse per discharge cycle.
- Tray icon that shows the lowest % (render a small PNG in Rust).
- Global hotkey to open the flyout.

## OpenMouse integration (2026-12-04)
- `ui/vendor/openmouse-protocol/` = @openmouse/protocol 0.66.0 (AGPL, project is AGPL now). No npm install, no bundler.
- `src-tauri/src/bridge.rs` + `ui/hidshim.js`: WebHID stand-in. `hid/group.rs::is_blocked` keeps wired WLmouse untouched.
- `ui/detect.js`: mice not claimed by mice.json are read with readStatus() only.
- Plan/ledger: `docs/superpowers/plans/2026-12-04-openmouse-settings.md`, `.superpowers/sdd/`. Auto-detect verified by the owner (2026-12-05). Next: Task 6-7 (settings panel).
- JS tests: `node --test tests/*.test.js`.
- Settings panel (2026-12-05): `ui/panel/` + `src/panel.rs`. Click a card -> panel left of the widget; its mouse is not polled until the window is destroyed. Rows come from `ui/panel/rows.js` (only reported values with a setter), every write is read back (`apply.js`). Owner verified on real mice (2026-12-05): panel reads on Beast G, G Pro, HTXU, CRDRAKO (debug build), ATK F1, ATK X1 Air+; writes confirmed for Beast G polling rate, G Pro, HTXU competitive mode. CRDRAKO speed click on its cable (006a) confirmed by owner. Not yet confirmed: X1 Air+ writes, Beast Max, mouse asleep / dongle unplugged while the panel is open.
- Rules: never `npm install` (vendored files only, new download needs the owner's OK); project is AGPL-3.0-or-later; never call firmware / pairing / reset functions of the package; wired WLmouse (36a7:a861/a881) stays blocked.
