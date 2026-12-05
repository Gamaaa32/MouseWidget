# MouseGlass

<p>
  <img src="docs/panel-sensor.png" width="49%" alt="Widget and settings panel, Sensor tab">
  <img src="docs/panel-click.png" width="49%" alt="Widget and settings panel, Click tab">
</p>

A "liquid glass" desktop widget for Windows 11 that shows the battery level of wireless mice
(Logitech, G-Wolves, WLmouse, ATK, CRDRAKO) and changes some of their settings.
Built with Tauri and Rust, with a plain HTML/CSS/JS interface.

- The widget stays in the top-right corner, below other windows. Click the tray icon to hide or show it.
- Only mice that are currently active are listed.
- Click a mouse card to open its settings panel (DPI, polling rate and more, depending on the mouse).
  Every change is read back from the mouse.

## Warning
- Use at your own risk. The app writes settings to the mouse through reverse-engineered protocols
  and has only been tested on the author's own models.
- WLmouse connected over its cable is blocked on purpose: a command sent in that mode once froze the
  cursor until the mouse was power-cycled.

## Requirements and limits
- Windows 11. Tested on seven mice from Logitech, G-Wolves, WLmouse, ATK and CRDRAKO; other mice
  rely on auto-detection through `@openmouse/protocol` and are untested.
- "Open app" opens the [OpenMouse control panel](https://control.openmouse.app/) in your default browser.
  It needs WebHID (Chrome or Edge) or OpenMouse Bridge. Razer mice on Chrome 153 or later need the Bridge.
- Brand software such as Logitech G HUB can overwrite settings while it is running.

## Preview the design
Open `ui/index.html` in a browser to see the widget with sample data.

## Setup (Windows)
1. Install Rust from https://rustup.rs (MSVC toolchain, plus "Desktop development with C++" from Visual Studio Build Tools).
2. `cargo install tauri-cli --version "^2" --locked`
3. `cd src-tauri`, then `cargo tauri dev`

Build the installer with `cargo tauri build` (output in `src-tauri/target/release/bundle/nsis/`),
or double-click `update.cmd`.

Tests: `node --test tests/*.test.js`, and `cargo test --lib` inside `src-tauri/`.

## Adding a mouse
1. Open the mouse's web driver in Chrome, press F12, paste `tools/hid-sniffer.js` into the Console, then click Connect.
2. Wait about 30 seconds and note the battery percentage shown on the page.
3. Run `__hidsave()` and save the result to `sniffs/<brand>.json` together with that percentage.
4. Add a driver to `mice.json`. The schema and steps are in `CLAUDE.md`.

The active config is `%APPDATA%\id.nyoman.mouseglass\mice.json` (open it from the tray menu or the ⚙ button).
Changes are picked up automatically.

## License and credits
- Built with [Claude Code](https://claude.com/claude-code).
- [AGPL-3.0-or-later](LICENSE).
- The settings panel and auto-detection use [`@openmouse/protocol`](https://www.npmjs.com/package/@openmouse/protocol)
  0.66.0 (AGPL-3.0-or-later), included in `ui/vendor/openmouse-protocol/`.
- The Logitech HID++ implementation references [Solaar](https://github.com/pwr-Solaar/Solaar).
- Brand names and logos in `ui/logos/` are trademarks of their owners and are not covered by this
  project's license. This project is not affiliated with any of these brands.
