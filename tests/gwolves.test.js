import { test } from "node:test";
import assert from "node:assert/strict";
import { addCompetitiveMode } from "../ui/panel/gwolves.js";

test("competitive mode is written and read back with the captured bytes", async () => {
  let value = 1, last;
  const device = {
    vendorId: 0x33e4,
    productId: 0x5617,
    async sendFeatureReport(_, data) {
      last = [...data.slice(0, 8)];
      if (data[5] === 0x13) value = data[7];
    },
    receiveFeatureReport: async () => new DataView(new Uint8Array([0xa1, 0, 2, 2, 1, last[5], 1, value]).buffer),
  };
  const client = addCompetitiveMode({ readStatus: async () => ({ performanceMode: null }) }, device);
  assert.equal((await client.readStatus()).performanceMode, true);
  await client.setPerformanceMode(false);
  assert.deepEqual(last, [0, 0, 2, 2, 1, 0x13, 1, 0]);
  assert.equal((await client.readStatus()).performanceMode, false);
});

test("other products are left alone", () => {
  const client = {};
  assert.equal(addCompetitiveMode(client, { vendorId: 0x33e4, productId: 0x5608 }).setPerformanceMode, undefined);
});
