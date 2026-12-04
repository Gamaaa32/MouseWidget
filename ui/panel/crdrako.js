// The CRDRAKO dongle answers status 0x00 until the mouse has replied; the package treats that as
// an error. Read again instead (the Rust driver waits 100 ms for the same reason).
export function waitForReply(device, delayMs = 50) {
  if (device.vendorId !== 0x373e || device.productId !== 0x006b) return device;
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
