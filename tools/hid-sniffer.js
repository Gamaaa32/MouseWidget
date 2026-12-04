// WebHID sniffer — paste into DevTools Console on a mouse web driver page BEFORE clicking Connect.
// Logs every report sent/received. When done: __hidsave() copies the full log (JSON) to clipboard.
// Save it as sniffs/<brand>.json in this repo, together with the battery % the page showed.
(() => {
  if (window.__hidlog) return console.log('Hook sudah aktif');
  window.__hidlog = [];
  const P = HIDDevice.prototype;
  const h2 = (n) => n.toString(16).padStart(4, '0');
  const hex = (d) => {
    const u = ArrayBuffer.isView(d) ? new Uint8Array(d.buffer, d.byteOffset, d.byteLength) : new Uint8Array(d);
    return [...u].map(b => b.toString(16).padStart(2, '0')).join(' ');
  };
  const tracked = new WeakSet();
  const track = (dev) => {
    if (tracked.has(dev)) return;
    tracked.add(dev);
    const info = {
      t: Math.round(performance.now()), dir: 'DEVICE',
      dev: `${dev.productName} ${h2(dev.vendorId)}:${h2(dev.productId)}`,
      collections: dev.collections.map(c => ({
        usagePage: '0x' + c.usagePage.toString(16), usage: '0x' + c.usage.toString(16),
        input: c.inputReports.map(r => r.reportId), output: c.outputReports.map(r => r.reportId),
        feature: c.featureReports.map(r => r.reportId),
      })),
    };
    __hidlog.push(info);
    console.log(`%c[DEVICE] ${info.dev}`, 'color:#0a0;font-weight:bold', info.collections);
    dev.addEventListener('inputreport', (e) => log('IN ', dev, e.reportId, e.data));
  };
  const log = (dir, dev, id, data) => {
    const e = { t: Math.round(performance.now()), dir, dev: `${dev.productName} ${h2(dev.vendorId)}:${h2(dev.productId)}`, id, hex: hex(data) };
    __hidlog.push(e);
    const color = dir.startsWith('IN') || dir === 'FEAT<' ? '#c60' : '#06c';
    console.log(`%c${dir} id=0x${id.toString(16)} | ${e.hex}`, `color:${color};font-family:monospace`);
  };
  const open = P.open;
  P.open = async function () { const r = await open.call(this); track(this); return r; };
  for (const [m, dir] of [['sendReport', 'OUT'], ['sendFeatureReport', 'FEAT>']]) {
    const o = P[m];
    P[m] = function (id, data) { track(this); log(dir, this, id, data); return o.call(this, id, data); };
  }
  const rf = P.receiveFeatureReport;
  P.receiveFeatureReport = async function (id) { track(this); const r = await rf.call(this, id); log('FEAT<', this, id, r); return r; };
  window.__hidsave = () => { copy(JSON.stringify(__hidlog, null, 1)); console.log(`${__hidlog.length} entries copied`); };
  console.log('%cHID hook aktif. Sekarang klik Connect di web driver.', 'color:#0a0;font-weight:bold');
})();
