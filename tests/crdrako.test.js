import { test } from "node:test";
import assert from "node:assert/strict";
import { waitForReply } from "../ui/panel/crdrako.js";

test("a not-ready reply is read again", async () => {
  const replies = [0, 0, 0xa1];
  const device = waitForReply({ vendorId: 0x373e, productId: 0x006b, sendFeatureReport: async () => {}, receiveFeatureReport: async () => new DataView(new Uint8Array([replies.shift()]).buffer) }, 0);
  assert.equal((await device.receiveFeatureReport(0)).getUint8(0), 0xa1);
});
