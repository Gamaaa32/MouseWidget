import { test } from "node:test";
import assert from "node:assert/strict";
import { unknownDevices, toBattery } from "../ui/detect.js";

const dev = (vendorId, productId, usagePage = 0xffff, usage = 0) => ({ vendorId, productId, collections: [{ usagePage, usage }] });
const mouse = (v, p) => dev(v, p, 1, 2);

test("configured vid/pid and whole-vendor entries are skipped", () => {
  const all = [mouse(0x33e4, 0x5617), dev(0x33e4, 0x5617), mouse(0x33e4, 0x5608), mouse(0x046d, 0xc54f), mouse(0x1234, 1), dev(0x1234, 1)];
  const configured = [{ vid: 0x33e4, pids: [0x5617, 0x5608] }, { vid: 0x046d, pids: [] }];
  assert.deepEqual(unknownDevices(all, configured).map((d) => d.vendorId), [0x1234, 0x1234]);
});

test("devices without any mouse collection are ignored", () => {
  assert.deepEqual(unknownDevices([dev(0x1111, 2)], []), []);
});

test("toBattery", () => {
  assert.deepEqual(toBattery({ batteryPercent: 46, batteryState: "Charging" }), { battery: 46, charging: true });
  assert.deepEqual(toBattery({ batteryPercent: 46, batteryState: "Discharging" }), { battery: 46, charging: false });
  assert.deepEqual(toBattery({ batteryPercent: null, batteryState: "Unknown" }), { battery: null, charging: false });
});
