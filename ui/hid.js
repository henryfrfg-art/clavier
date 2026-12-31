// navigator.hid de l'appli : même interface que WebHID, servie par Rust (hidapi).
(() => {
const call = window.__TAURI__.core.invoke;
const bytes = d => Array.from(d instanceof ArrayBuffer ? new Uint8Array(d) : new Uint8Array(d.buffer, d.byteOffset, d.byteLength));
// Lit le descripteur HID : collections de premier niveau et numéros de rapports.
function parse(desc) {
  const out = [], stack = []; let page = 0, rid = 0, usage = 0, size_ = 0, count = 0, usages = [];
  const kind = {0x80: 'inputReports', 0x90: 'outputReports', 0xb0: 'featureReports'};
  for (let i = 0; i < desc.length;) {
    const p = desc[i++]; if (p === 0xfe) { i += desc[i] + 2; continue; }
    const size = [0,1,2,4][p & 3]; let v = 0; for (let k = 0; k < size; k++) v += desc[i+k] * 2 ** (8*k); i += size;
    const tag = p & 0xfc;
    if (tag === 0x04) page = v; else if (tag === 0x84) rid = v; else if (tag === 0x74) size_ = v; else if (tag === 0x94) count = v;
    else if (tag === 0x08) { usage = v; usages.push(v > 0xffff ? v : page * 65536 + v); }
    else if (tag === 0xa0) {
      const c = {usagePage: page, usage, type: v, children: [], inputReports: [], outputReports: [], featureReports: []};
      (stack.length ? stack[stack.length-1].children : out).push(c); stack.push(c); usage = 0; usages = [];
    } else if (tag === 0xc0) stack.pop();
    else if (kind[tag]) {
      const item = {reportSize: size_, reportCount: count, usages, isConstant: !!(v & 1), isArray: !(v & 2)};
      for (const c of stack) {
        let r = c[kind[tag]].find(x => x.reportId === rid);
        if (!r) c[kind[tag]].push(r = {reportId: rid, items: []});
        r.items.push(item);
      }
      usage = 0; usages = [];
    }
  }
  return out;
}
class Device extends EventTarget {
  constructor(info) { super(); this.id = info.id; this.vendorId = info.vendorId; this.productId = info.productId; this.productName = info.productName; this.collections = parse(info.descriptor); this.opened = false; this.oninputreport = null; }
  async open() {
    if (this.opened) return;
    await call('hid_open', {id: this.id}); this.opened = true;
    const numbered = this.collections.some(c => c.inputReports.some(r => r.reportId));
    (async () => {
      while (this.opened) {
        let d; try { d = await call('hid_read', {id: this.id}); } catch { break; }
        if (!d.length) { await new Promise(r => setTimeout(r, 4)); continue; }
        const e = new Event('inputreport');
        Object.assign(e, {device: this, reportId: numbered ? d[0] : 0, data: new DataView(new Uint8Array(numbered ? d.slice(1) : d).buffer)});
        this.dispatchEvent(e); this.oninputreport?.(e);
      }
    })();
  }
  async close() { this.opened = false; await call('hid_close', {id: this.id}); }
  async forget() { await this.close(); }
  sendReport(rid, data) { return call('hid_write', {id: this.id, data: [rid, ...bytes(data)]}); }
  sendFeatureReport(rid, data) { return call('hid_feature_send', {id: this.id, data: [rid, ...bytes(data)]}); }
  async receiveFeatureReport(rid) { return new DataView(new Uint8Array(await call('hid_feature_get', {id: this.id, rid})).buffer); }
}
const known = new Map();
async function list() {
  return (await call('hid_list')).map(i => { if (!known.has(i.id)) known.set(i.id, new Device(i)); return known.get(i.id); });
}
const hid = Object.assign(new EventTarget(), {getDevices: list, requestDevice: list});
Object.defineProperty(navigator, 'hid', {configurable: true, get: () => hid});
})();
