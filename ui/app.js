// MouseGlass desktop widget. Vanilla JS, no framework, no bundler.
// In Tauri: data comes from Rust (`state-updated` after every poll). Opened directly in a
// browser: mock data (design preview).
(() => {
  "use strict";

  const TAURI = window.__TAURI__;
  const PREVIEW = !TAURI;
  const $ = (s) => document.querySelector(s);

  // Brand marks. `svg` = inline vector (colour via CSS), `img` = file in ui/logos/ (falls back to
  // the monogram if the file is missing).
  const LOGITECH_G =
    '<svg viewBox="141 143 274 274" aria-hidden="true"><path fill="currentColor" d="M285 143A137 137 0 0 0 285 417V360A80 80 0 0 1 285 200Z"/><path fill="currentColor" d="M287 255H407V378H352V312H287Z"/></svg>';
  // ATK GEAR lightning mark, from the header SVG on hub.atk.pro
  const ATK_BOLT =
    '<svg viewBox="-1.5 0 32 32" aria-hidden="true"><path fill="#FF6900" d="M16.248 11.628c.895.61 4.1 2.043 12.026-1.054.222-.085.398.222.213.38-2.97 2.487-10.833 9.743-16.2 20.92-.117.239-.456.103-.383-.155 1.225-4.426 3.48-13.255 4.041-19.928.014-.163.181-.254.312-.163zm-3.933 8.744c-.895-.61-4.1-2.044-12.026 1.053-.222.086-.398-.221-.212-.38C3.047 18.564 10.914 11.304 16.28.128c.117-.24.457-.104.384.153-1.225 4.426-3.48 13.256-4.042 19.93-.013.162-.18.252-.312.162z"/></svg>';

  const BRANDS = {
    logitech: { mono: "G", hue: 196, svg: LOGITECH_G },
    gwolves: { mono: "GW", hue: 22, mask: "logos/g-wolves.webp" },
    wlmouse: { mono: "WL", hue: 268, mask: "logos/wlmouse-mark.png" },
    atk: { mono: "ATK", hue: 152, svg: ATK_BOLT },
    crdrako: { mono: "CR", hue: 345, img: "logos/crdrako.png" },
  };

  function mark(b) {
    if (b.svg) return `<div class="mono logo">${b.svg}</div>`;
    // single-colour logo with transparent background: drawn in the theme's text colour
    if (b.mask) return `<div class="mono logo"><span class="mask" style="--mask:url('${b.mask}')"></span></div>`;
    if (b.img) return `<div class="mono logo img" data-mono="${esc(b.mono)}"><img src="${b.img}" alt=""></div>`;
    return `<div class="mono${b.mono.length > 2 ? " small" : ""}">${esc(b.mono)}</div>`;
  }

  // Logo file missing -> show the monogram instead.
  document.addEventListener("error", (e) => {
    const box = e.target.closest && e.target.closest(".mono.img");
    if (!box) return;
    box.className = "mono" + (box.dataset.mono.length > 2 ? " small" : "");
    box.textContent = box.dataset.mono;
  }, true);

  function brandOf(key) {
    if (BRANDS[key]) return BRANDS[key];
    let h = 0;
    for (const c of key) h = (h * 31 + c.charCodeAt(0)) % 360;
    return { mono: key.slice(0, 2).toUpperCase(), hue: h };
  }

  const esc = (s) =>
    String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));

  const BOLT = '<svg class="bolt" viewBox="0 0 12 16" aria-hidden="true"><path d="M7 0 0 9h4.5L4 16l8-10H7.2L7 0Z" fill="currentColor"/></svg>';

  let low = 20;

  // Only mice that answered on the last poll are shown.
  const visible = (m) => m.state === "online" && m.battery != null;

  function card(m) {
    const b = brandOf(m.brand);
    const lvl = m.battery;
    const cls = ["card"];
    if (lvl <= low) cls.push("low");
    else if (lvl <= 50) cls.push("mid");
    const state = m.charging ? "Charging" : lvl <= low ? "Low battery" : "Connected";
    return `<li class="${cls.join(" ")}" data-id="${esc(m.id)}" style="--lvl:${lvl};--bh:${b.hue}">
      <div class="ring">${mark(b)}</div>
      <div class="info">
        <div class="name">${esc(m.name)}</div>
        <div class="state">${state}</div>
      </div>
      <div class="pct">${m.charging ? BOLT : ""}${lvl}<small>%</small></div>
    </li>`;
  }

  let lastHtml = "";
  function render(snap) {
    low = snap.low_battery_threshold ?? 20;
    if (snap.ui_scale && snap.ui_scale !== 1) document.documentElement.style.zoom = snap.ui_scale;

    const mice = (snap.mice || []).filter(visible);
    const html = mice.length
      ? mice.map(card).join("")
      : snap.updated_at
        ? '<li class="empty">No active mouse</li>'
        : "";
    if (html === lastHtml) return; // don't replay the entrance animation every poll
    lastHtml = html;
    $("#list").innerHTML = html;
    fit();
  }

  // Tell Rust how tall the content is, so the transparent window is exactly that big.
  function fit() {
    if (PREVIEW) return;
    const z = parseFloat(document.documentElement.style.zoom) || 1;
    const r = $("#list").getBoundingClientRect();
    TAURI.core
      .invoke("fit_widget", { width: Math.ceil(r.width * z), height: lastHtml ? Math.ceil(r.height * z) : 0 })
      .catch(() => {});
  }

  // ---------- data source ----------
  const now = () => Math.floor(Date.now() / 1000);
  const MOCK = {
    updated_at: now(),
    low_battery_threshold: 20,
    ui_scale: 1,
    mice: [
      { id: "1", name: "G Pro X3 Superstrike", brand: "logitech", battery: 77, charging: false, state: "online" },
      { id: "2", name: "G-Wolves HTX Ultra 8K", brand: "gwolves", battery: 46, charging: true, state: "online" },
      { id: "3", name: "WLmouse Beast Max", brand: "wlmouse", battery: 94, charging: false, state: "online" },
      { id: "4", name: "ATK F1 V3 Ultimate+", brand: "atk", battery: 14, charging: false, state: "online" },
      { id: "5", name: "CRDRAKO KO-ONE", brand: "crdrako", battery: 2, charging: false, state: "absent" },
    ],
  };

  const api = PREVIEW
    ? { get: async () => MOCK, openPanel: async (id) => console.log("open panel for", id) }
    : {
        get: () => TAURI.core.invoke("get_state"),
        openPanel: (id) => TAURI.core.invoke("open_panel", { id }),
      };

  if (PREVIEW) document.documentElement.classList.add("preview");

  // Click a card = open its settings panel.
  $("#list").addEventListener("click", (e) => {
    const card = e.target.closest(".card[data-id]");
    if (!card) return;
    api.openPanel(card.dataset.id).catch((err) => {
      // show the reason on the card for a few seconds instead of failing silently
      const st = card.querySelector(".state");
      const old = st.textContent;
      st.textContent = String(err).slice(0, 60);
      st.classList.add("err");
      setTimeout(() => { st.textContent = old; st.classList.remove("err"); }, 4000);
    });
  });
  document.addEventListener("contextmenu", (e) => e.preventDefault());

  // Rust reads the mice in mice.json; anything else is read here through @openmouse/protocol.
  let snapshot = { mice: [] };
  let detected = [];
  let scan = null;
  const show = () => render({ ...snapshot, mice: [...(snapshot.mice || []), ...detected] });

  async function startDetector() {
    const { createHid } = await import("./hidshim.js");
    const { createDetector } = await import("./detect.js");
    const hid = createHid({ invoke: TAURI.core.invoke, listen: TAURI.event.listen });
    Object.defineProperty(navigator, "hid", { value: hid, configurable: true });
    const drivers = await import("./vendor/openmouse-protocol/drivers/index.js");
    scan = createDetector({ hid, drivers, configured: () => TAURI.core.invoke("configured_ids") });
  }

  async function update(next) {
    snapshot = next;
    show();
    // the panel is talking to its mouse: leave the HID devices alone
    if (!scan || (await TAURI.core.invoke("panel_open"))) return;
    try {
      detected = await scan();
      show();
    } catch (e) {
      console.warn("auto-detect:", e);
    }
  }

  if (!PREVIEW) {
    TAURI.event.listen("state-updated", (e) => update(e.payload));
    startDetector().catch((e) => console.warn("auto-detect unavailable:", e));
  }
  api.get().then(update);
})();
