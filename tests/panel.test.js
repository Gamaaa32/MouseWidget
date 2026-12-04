import { test } from "node:test";
import assert from "node:assert/strict";
import { buildTabs } from "../ui/panel/rows.js";
import { applySetting } from "../ui/panel/apply.js";

const row = (tabs, id) => Object.values(tabs).flat().find((r) => r.id === id);

test("missing fields give no rows", () => {
  assert.deepEqual(buildTabs({ dpi: null, motionSync: null }), { sensor: [], click: [], more: [] });
});

test("polling rate is a choice in sensor, competitive mode a toggle in more", () => {
  const t = buildTabs({ pollingRateHz: 8000, supportedPollingRates: [1000, 8000], hitscanCompetitiveMode: false, performanceMode: true, brand: "CRDRAKO" });
  assert.deepEqual([row(t, "pollingRateHz").type, row(t, "pollingRateHz").options, t.sensor.length], ["choice", [1000, 8000], 1]);
  assert.equal(row(t, "performanceMode").label, "Competitive mode");
  assert.equal(row(t, "hitscanCompetitiveMode"), undefined); // no setter in the package
});

test("a client without the setter gets no row", () => {
  assert.equal(buildTabs({ dpi: 800 }, {}).sensor.length, 0);
  assert.equal(buildTabs({ dpi: 800 }, { setDpi() {} }).sensor.length, 1);
});

test("logitech actuation writes the whole button tuning", async () => {
  const status = { analogButtonTuning: { maxActuation: 10, maxRapidTrigger: 5, maxHaptics: 6, buttons: [{ actuation: 3, rapidTrigger: 2, haptics: 1 }, { actuation: 4, rapidTrigger: 2, haptics: 1 }] } };
  const calls = [];
  const client = {
    async setAnalogButtonTuning(b, t) { calls.push([b, t]); status.analogButtonTuning.buttons[b] = t; },
    readStatus: async () => structuredClone(status),
  };
  const res = await applySetting(client, row(buildTabs(status, client), "actuation1"), 7);
  assert.equal(res.ok, true);
  assert.deepEqual(calls, [[1, { actuation: 7, rapidTrigger: 2, haptics: 1 }]]);
});

test("a value the mouse did not keep is reported", async () => {
  const client = { setDpi: async () => {}, readStatus: async () => ({ dpi: 800 }) };
  const res = await applySetting(client, row(buildTabs({ dpi: 800 }, client), "dpi"), 1600);
  assert.deepEqual([res.ok, res.status.dpi], [false, 800]);
});

test("a failing setter returns its message and the real status", async () => {
  const client = { setDpi: async () => { throw new Error("unplugged"); }, readStatus: async () => ({ dpi: 800 }) };
  const res = await applySetting(client, row(buildTabs({ dpi: 800 }, client), "dpi"), 1600);
  assert.deepEqual([res.ok, res.error, res.status.dpi], [false, "unplugged", 800]);
});

test("logitech minimums follow the package", () => {
  const t = buildTabs({ analogButtonTuning: { maxActuation: 10, maxRapidTrigger: 5, maxHaptics: 5, buttons: [{ actuation: 5, rapidTrigger: 2, haptics: 3 }] } });
  assert.deepEqual(["actuation0", "rapidTrigger0", "haptics0"].map((id) => row(t, id).min), [1, 1, 0]);
});
