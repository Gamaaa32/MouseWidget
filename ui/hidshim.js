// A stand-in for WebHID (`navigator.hid`) that forwards all I/O to Rust (src-tauri/src/bridge.rs),
// so @openmouse/protocol can run inside the Tauri WebView.

const bytes = (data) =>
  Array.from(ArrayBuffer.isView(data) ? new Uint8Array(data.buffer, data.byteOffset, data.byteLength) : new Uint8Array(data));

export function createHid({ invoke, listen }) {
  const devices = new Map(); // key -> HIDDevice-like object (same object across listings)
  let listening;

  function onInput({ payload }) {
    const device = devices.get(payload.key);
    if (!device) return;
    const event = { type: "inputreport", device, reportId: payload.reportId, data: new DataView(new Uint8Array(payload.data).buffer) };
    for (const listener of [...device.listeners]) listener(event);
    device.oninputreport?.(event);
  }

  function make(info) {
    const key = info.key;
    const device = {
      key, // panel.js matches this against panel_devices
      vendorId: info.vendorId,
      productId: info.productId,
      productName: info.productName,
      collections: info.collections,
      opened: false,
      oninputreport: null,
      listeners: new Set(),
      async open() {
        listening ??= listen("hid-input", onInput);
        await listening;
        await invoke("hid_open", { key });
        this.opened = true;
      },
      async close() {
        await invoke("hid_close", { key });
        this.opened = false;
      },
      sendReport: (reportId, data) => invoke("hid_send", { key, kind: "output", reportId, data: bytes(data) }),
      sendFeatureReport: (reportId, data) => invoke("hid_send", { key, kind: "feature", reportId, data: bytes(data) }),
      async receiveFeatureReport(reportId) {
        return new DataView(new Uint8Array(await invoke("hid_get_feature", { key, reportId })).buffer);
      },
      addEventListener(type, listener) {
        if (type === "inputreport") this.listeners.add(listener);
      },
      removeEventListener(type, listener) {
        if (type === "inputreport") this.listeners.delete(listener);
      },
    };
    return device;
  }

  async function getDevices() {
    return (await invoke("hid_list")).map((info) => {
      if (!devices.has(info.key)) devices.set(info.key, make(info));
      return devices.get(info.key);
    });
  }

  // No picker here: everything plugged in (and not blocked in Rust) is already allowed.
  return { getDevices, requestDevice: getDevices, addEventListener() {}, removeEventListener() {} };
}
