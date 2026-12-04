// 006b = dongle, 006a = the mouse on its cable (charging).
const isKoOne = (d) => d.vendorId === 0x373e && (d.productId === 0x006a || d.productId === 0x006b);

// The CRDRAKO dongle answers status 0x00 until the mouse has replied; the package treats that as
// an error. Read again instead (the Rust driver waits 100 ms for the same reason).
export function waitForReply(device, delayMs = 50) {
  if (!isKoOne(device)) return device;
  const send = device.sendFeatureReport.bind(device);
  device.sendFeatureReport = async (reportId, data) => {
    await send(reportId, data);
    await new Promise((r) => setTimeout(r, delayMs * 2));
  };
  const receive = device.receiveFeatureReport.bind(device);
  device.receiveFeatureReport = async (reportId) => {
    let reply = await receive(reportId);
    for (let i = 0; i < 20 && reply.getUint8(0) === 0; i++) {
      await new Promise((r) => setTimeout(r, delayMs));
      reply = await receive(reportId);
    }
    return reply;
  };
  return device;
}

// Speed Click (SPDT), which the package leaves out. Captured from panel.crdrako.com:
// sniffs/crdrako-speedclick.md. One command carries both buttons.
async function speedClick(device, command, ...values) {
  const out = new Uint8Array(64);
  // target byte: 02 behind the dongle, 00 on the cable (sniffs/atk-crdrako-beastmax.md)
  out.set([0, 0, device.productId === 0x006b ? 2 : 0, 3, 0, command, 1, ...values]);
  await device.sendFeatureReport(0, out);
  for (let i = 0; i < 30; i++) {
    const reply = await device.receiveFeatureReport(0);
    if (reply.getUint8(0) === 0xa1 && reply.getUint8(5) === command) {
      return [reply.getUint8(7) === 1, reply.getUint8(8) === 1];
    }
    await new Promise((r) => setTimeout(r, 20));
  }
  throw new Error("Speed click got no answer");
}

export function addSpeedClick(client, device) {
  if (!isKoOne(device)) return client;
  const read = () => speedClick(device, 0x9a);
  const readStatus = client.readStatus.bind(client);
  client.readStatus = async () => {
    const status = await readStatus();
    const both = await read().catch(() => null);
    return { ...status, speedClickLeft: both?.[0] ?? null, speedClickRight: both?.[1] ?? null };
  };
  const write = async (side, on) => {
    const both = await read(); // keep the other button as it is
    both[side] = on;
    await speedClick(device, 0x1a, ...both.map(Number));
  };
  client.setSpeedClickLeft = (on) => write(0, on);
  client.setSpeedClickRight = (on) => write(1, on);
  return client;
}
