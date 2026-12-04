import { test } from "node:test";
import assert from "node:assert/strict";
import { waitForReply, addSpeedClick } from "../ui/panel/crdrako.js";

test("a not-ready reply is read again", async () => {
  const replies = [0, 0, 0xa1];
  const device = waitForReply({ vendorId: 0x373e, productId: 0x006b, sendFeatureReport: async () => {}, receiveFeatureReport: async () => new DataView(new Uint8Array([replies.shift()]).buffer) }, 0);
  assert.equal((await device.receiveFeatureReport(0)).getUint8(0), 0xa1);
});

test("speed click changes one button and keeps the other", async () => {
  let both = [1, 0], last;
  const device = {
    vendorId: 0x373e,
    productId: 0x006b,
    async sendFeatureReport(_, data) {
      last = [...data.slice(0, 9)];
      if (data[5] === 0x1a) both = [data[7], data[8]];
    },
    receiveFeatureReport: async () => new DataView(new Uint8Array([0xa1, 0, 2, 3, 0, last[5], 1, ...both]).buffer),
  };
  const client = addSpeedClick({ readStatus: async () => ({}) }, device);
  await client.setSpeedClickRight(true);
  assert.deepEqual(last, [0, 0, 2, 3, 0, 0x1a, 1, 1, 1]);
  const status = await client.readStatus();
  assert.deepEqual([status.speedClickLeft, status.speedClickRight], [true, true]);
});

test("on the cable (006a) speed click uses target 00", async () => {
  let last;
  const device = {
    vendorId: 0x373e,
    productId: 0x006a,
    sendFeatureReport: async (_, data) => void (last = [...data.slice(0, 7)]),
    receiveFeatureReport: async () => new DataView(new Uint8Array([0xa1, 0, 0, 3, 0, last[5], 1, 1, 0]).buffer),
  };
  const status = await addSpeedClick({ readStatus: async () => ({}) }, device).readStatus();
  assert.deepEqual(last, [0, 0, 0, 3, 0, 0x9a, 1]);
  assert.deepEqual([status.speedClickLeft, status.speedClickRight], [true, false]);
});
