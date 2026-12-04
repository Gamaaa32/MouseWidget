// Competitive mode for the G-Wolves HTXU, which the package's driver leaves out.
// Bytes captured from mouse.fit: sniffs/htx-competitive.md. Only this product was captured.
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function exchange(device, command, ...value) {
  const out = new Uint8Array(64);
  out.set([0, 0, 2, 2, 1, command, 1, ...value]);
  await device.sendFeatureReport(0, out);
  for (let i = 0; i < 30; i++) {
    await sleep(20);
    const reply = await device.receiveFeatureReport(0);
    if (reply.getUint8(0) === 0xa1 && reply.getUint8(5) === command) return reply.getUint8(7);
  }
  throw new Error("Competitive mode got no answer");
}

export function addCompetitiveMode(client, device) {
  if (device.vendorId !== 0x33e4 || device.productId !== 0x5617) return client;
  const readStatus = client.readStatus.bind(client);
  client.readStatus = async () => {
    const status = await readStatus();
    const value = await exchange(device, 0x93).catch(() => null);
    return { ...status, performanceMode: value == null ? null : value === 1 };
  };
  client.setPerformanceMode = async (on) => void (await exchange(device, 0x13, on ? 1 : 0));
  return client;
}
