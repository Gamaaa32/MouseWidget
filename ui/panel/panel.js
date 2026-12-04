// Settings panel for one mouse (?id=...). Reads and writes through @openmouse/protocol.
import { createHid } from "../hidshim.js";
import { buildTabs } from "./rows.js";
import { applySetting } from "./apply.js";
import { addCompetitiveMode } from "./gwolves.js";
import { waitForReply, addSpeedClick } from "./crdrako.js";

const { invoke } = window.__TAURI__.core;
const $ = (s) => document.querySelector(s);
const id = new URLSearchParams(location.search).get("id");
const ASLEEP = "Move the mouse to wake it";

let client, status, tabs;
let tab = "sensor";
let busy = false;

const withTimeout = (promise, ms) =>
  Promise.race([promise, new Promise((_, no) => setTimeout(() => no(new Error("timeout")), ms))]);

function say(text, error = false) {
  $("#msg").textContent = text;
  $("#msg").classList.toggle("err", error);
}

function control(row) {
  let el;
  if (row.type === "choice") {
    el = document.createElement("select");
    row.options.forEach((o) => el.add(new Option(o, o)));
    el.value = row.value;
    el.onchange = () => change(row, row.options.find((o) => String(o) === el.value));
  } else {
    el = document.createElement("input");
    el.type = row.type === "toggle" ? "checkbox" : "number";
    if (row.type === "toggle") {
      el.checked = row.value;
      el.onchange = () => change(row, el.checked);
    } else {
      if (row.min != null) el.min = row.min;
      if (row.max != null) el.max = row.max;
      el.value = row.value;
      el.onchange = () => (el.value !== "" && el.checkValidity() ? change(row, Number(el.value)) : render());
    }
  }
  el.disabled = busy;
  return el;
}

function render() {
  tabs = buildTabs(status, client);
  $("#name").textContent = status.name;
  const battery = status.batteryPercent == null ? "" : `${status.batteryPercent}%`;
  const unverified = status.ui?.valuesVerified === false || status.ui?.settingsReady === false;
  $("#sub").textContent = [battery, unverified ? "Unverified model" : ""].filter(Boolean).join(" \u00b7 ");
  $("#note").hidden = status.brand !== "Logitech";
  $("#note").textContent = "G HUB can overwrite these settings while it is running.";
  $("#tabs").hidden = false;
  if (!tabs[tab].length) tab = Object.keys(tabs).find((t) => tabs[t].length) ?? tab;
  for (const button of $("#tabs").children) {
    button.hidden = !tabs[button.dataset.tab].length;
    button.classList.toggle("on", button.dataset.tab === tab);
  }
  $("#rows").replaceChildren(
    ...tabs[tab].map((row) => {
      const line = document.createElement("label");
      line.className = "row";
      const text = document.createElement("span");
      text.textContent = row.label;
      if (row.type === "number" && row.max != null) text.textContent += ` (${row.min ?? 0}-${row.max})`;
      line.append(text, control(row));
      return line;
    }),
  );
}

async function change(row, value) {
  if (busy) return;
  busy = true;
  render();
  // controls are locked until the mouse has been read back
  say("Saving\u2026");
  const result = await withTimeout(applySetting(client, row, value), 60000).catch((e) => ({ ok: false, error: e.message }));
  busy = false;
  if (result.status) status = result.status;
  render();
  if (result.ok) say("Saved");
  else if (!result.status) say(`${ASLEEP} (${result.error})`, true);
  else say(result.error ?? "The mouse kept its old value", true);
  $("#retry").hidden = !!result.status;
}

async function load() {
  $("#retry").hidden = true;
  say("Reading mouse\u2026");
  try {
    const keys = await invoke("panel_devices", { id });
    const hid = createHid({ invoke, listen: window.__TAURI__.event.listen });
    Object.defineProperty(navigator, "hid", { value: hid, configurable: true });
    const drivers = await import("../vendor/openmouse-protocol/drivers/index.js");
    const device = (await hid.getDevices())
      .filter((d) => keys.includes(d.key))
      .sort((a, b) => drivers.clientSupportScore(b) - drivers.clientSupportScore(a))
      .find((d) => (client = drivers.createSupportedClient(waitForReply(d))));
    if (!device) throw new Error(keys.length ? "This connection is not supported" : ASLEEP);
    client = addSpeedClick(addCompetitiveMode(client, device), device);
    if (!device.opened) await device.open();
    status = await withTimeout(client.readStatus(), 60000);
    render();
    say(Object.values(tabs).some((t) => t.length) ? "" : "No adjustable settings reported");
  } catch (e) {
    console.warn(e);
    say(/timeout|no answer|asleep/i.test(e.message) ? ASLEEP : String(e.message ?? e), true);
    $("#retry").hidden = false;
  }
}

$("#tabs").onclick = (e) => {
  if (!e.target.dataset.tab) return;
  tab = e.target.dataset.tab;
  render();
};
$("#retry").onclick = () => location.reload();
$("#close").onclick = () => invoke("close_panel");
$("#app").hidden = id.startsWith("auto-");
$("#app").onclick = () => invoke("open_settings", { id }).catch((e) => say(String(e), true));
addEventListener("keydown", (e) => e.key === "Escape" && invoke("close_panel"));
addEventListener("contextmenu", (e) => e.preventDefault());
load();
