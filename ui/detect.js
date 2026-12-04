// Mice that are not in mice.json but that @openmouse/protocol has a driver for.
// Only readStatus() is ever called; devices without a driver are not touched.

export function toBattery(status) {
  return {
    battery: status.batteryPercent ?? null,
    charging: ["Charging", "Charging slowly", "Almost full", "Full"].includes(status.batteryState),
  };
}

/** configured: [{ vid, pids }]; an empty pids list claims the whole vendor. */
export function unknownDevices(devices, configured) {
  const id = (d) => `${d.vendorId}:${d.productId}`;
  // only products that expose a mouse collection somewhere (keyboards, headsets etc. stay out)
  const mice = new Set(devices.filter((d) => d.collections.some((c) => c.usagePage === 1 && c.usage === 2)).map(id));
  const claimed = (d) => configured.some((c) => c.vid === d.vendorId && (!c.pids.length || c.pids.includes(d.productId)));
  return devices.filter((d) => mice.has(id(d)) && !claimed(d));
}

const withTimeout = (promise, ms) =>
  Promise.race([promise, new Promise((_, no) => setTimeout(() => no(new Error("timeout")), ms))]);

/** drivers: the module vendor/openmouse-protocol/drivers/index.js */
export function createDetector({ hid, drivers, configured }) {
  let busy = false;
  let last = [];

  return async function scan() {
    if (busy) return last; // a slow read is still running
    busy = true;
    try {
      const found = new Map();
      const candidates = unknownDevices(await hid.getDevices(), await configured())
        .sort((a, b) => drivers.clientSupportScore(b) - drivers.clientSupportScore(a));
      for (const device of candidates) {
        const id = `auto-${device.vendorId}-${device.productId}`;
        if (found.has(id)) continue;
        const client = drivers.createSupportedClient(device);
        if (!client) continue;
        try {
          if (!device.opened) await device.open();
          const status = await withTimeout(client.readStatus(), 60000);
          const brand = String(status.brand ?? drivers.deviceBrand(client)).toLowerCase().replace(/[^a-z]/g, "");
          found.set(id, { id, name: status.name, brand, state: "online", ...toBattery(status) });
        } catch (e) {
          console.warn(`auto-detect ${id}:`, e);
        } finally {
          await device.close().catch(() => {});
        }
      }
      return (last = [...found.values()]);
    } finally {
      busy = false;
    }
  };
}
