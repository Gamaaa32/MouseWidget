import { test } from "node:test";
import assert from "node:assert/strict";
import { createHid } from "../ui/hidshim.js";

function fake() {
  const calls = [];
  let handler;
  const info = (key) => ({ key, vendorId: 0x373b, productId: 0x1278, productName: "d", collections: [] });
  const invoke = async (cmd, args) => {
    calls.push([cmd, args]);
    if (cmd === "hid_list") return [info("a"), info("b")];
    if (cmd === "hid_get_feature") return [0xa1, 7];
  };
  const listen = async (_name, fn) => { handler = fn; };
  return { calls, invoke, listen, emit: (payload) => handler({ payload }) };
}

test("sendReport and sendFeatureReport forward bytes and kind", async () => {
  const f = fake();
  const [a] = await createHid(f).getDevices();
  await a.open();
  await a.sendReport(8, new Uint8Array([1, 2]));
  await a.sendFeatureReport(0, new Uint8Array([3]).buffer);
  assert.deepEqual(f.calls.slice(-2), [
    ["hid_send", { key: "a", kind: "output", reportId: 8, data: [1, 2] }],
    ["hid_send", { key: "a", kind: "feature", reportId: 0, data: [3] }],
  ]);
});

test("receiveFeatureReport returns a DataView", async () => {
  const [a] = await createHid(fake()).getDevices();
  const v = await a.receiveFeatureReport(0);
  assert.ok(v instanceof DataView);
  assert.deepEqual([v.getUint8(0), v.getUint8(1), v.byteLength], [0xa1, 7, 2]);
});

test("input reports reach only the matching device", async () => {
  const f = fake();
  const [a, b] = await createHid(f).getDevices();
  const got = [];
  await a.open();
  await b.open();
  a.addEventListener("inputreport", (e) => got.push(["a", e.reportId, e.data.getUint8(0), e.device === a]));
  b.addEventListener("inputreport", () => got.push(["b"]));
  f.emit({ key: "a", reportId: 8, data: [9] });
  assert.deepEqual(got, [["a", 8, 9, true]]);
});

test("same device object is returned on the next listing", async () => {
  const hid = createHid(fake());
  const [first] = await hid.getDevices();
  const [again] = await hid.getDevices();
  assert.equal(first, again);
});

test("devices expose the group key", async () => {
  const hid = createHid({ invoke: async () => [{ key: "k1", collections: [] }], listen: async () => {} });
  assert.equal((await hid.getDevices())[0].key, "k1");
});
