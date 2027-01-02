// Page souris : pilotes OpenMouse (AGPL-3.0) par-dessus WebHID. Aucune fonction firmware n'est appelée.
(() => {
const sheet = document.querySelector('#hm'), label = document.querySelector('#home .hc small');
sheet.querySelectorAll('h2,p,pre').forEach(e => e.remove());
const box = document.createElement('div'); sheet.append(box);
const el = (tag, text, props) => Object.assign(document.createElement(tag), {textContent: text || ''}, props);
const button = (text, onclick, on) => el('button', text, {onclick, className: on ? 'on' : ''});
const row = (...x) => { const d = el('div', '', {className: 'mr'}); d.append(...x); return d; };
let client = null, busy = false;
const load = () => window.OpenMouse ? Promise.resolve() : new Promise((ok, ko) => document.head.append(el('script', '', {src: 'om.js', onload: ok, onerror: () => ko(new Error('om.js introuvable'))})));
function idle(message) {
  box.replaceChildren(el('h2', 'Souris'), el('p', message || 'Connecte ta souris pour voir ses réglages.'), button('Chercher ma souris', () => connect(true)));
}
async function connect(ask) {
  if (busy) return;
  if (ask) localStorage.removeItem('souris-off'); else if (localStorage.getItem('souris-off')) return;
  busy = true;
  try {
    if (!navigator.hid) throw new Error('WebHID indisponible dans cette fenêtre.');
    await load();
    let devices = await navigator.hid.getDevices();
    if (ask) devices = await navigator.hid.requestDevice({filters: []});
    const score = d => { try { return OpenMouse.clientSupportScore(d); } catch (e) { console.warn(e); return 0; } };
    devices = devices.filter(d => score(d) > 0).sort((a, b) => score(b) - score(a));
    if (!devices.length) return lost(ask ? 'Aucune souris prise en charge dans ce choix.' : '');
    box.replaceChildren(el('p', 'Lecture de la souris…'));
    let error;
    for (const d of devices) {
      const c = OpenMouse.createSupportedClient(d);
      try { await c.open?.(); const status = await c.readStatus(); client = c; last = status; return show(status); }
      catch (e) { error = e; await c.close?.(); }
    }
    throw error;
  } catch (e) { lost('Erreur : ' + e.message); }
  finally { busy = false; }
}
const stagesRow = (...x) => { const d = row(...x); d.classList.add('stages'); return d; };
let tab = 'DPI', picked = null;
const FR = {Low: 'Basse', Medium: 'Moyenne', High: 'Haute'};
const POS = [[262,45],[330,45],[296,82],[222,104],[222,144]];
const MOUSE = '<path d="M296 8C345 8 363 35 362 75C360 105 353 122 361 155C368 195 338 214 296 214C254 214 224 195 231 155C239 122 232 105 230 75C229 35 247 8 296 8Z" fill="#f1f1ee"/><path d="M296 10V92M233 92Q296 108 359 92" stroke="#b9b9b4" fill="none" stroke-width="1.5"/><rect x="289" y="34" width="14" height="34" rx="7" fill="#777a82"/>';
// Alerte batterie : une fois sous 20 %, réarmée après une recharge. Seulement tant que l'appli est ouverte.
let warned = false;
function batteryAlert(s) {
  const b = s.batteryPercent;
  if (b == null) return;
  if (b > 25) { warned = false; document.querySelector('#batt')?.remove(); return; }
  if (b > 20 || warned) return;
  warned = true;
  const a = el('div', {id: 'batt', role: 'alert'}, el('span', {textContent: s.name + ' : batterie faible (' + b + ' %). Pense à la recharger.'}), button('OK', () => a.remove()));
  document.documentElement.append(a);
}
function show(s, message) {
  label.previousElementSibling.textContent = s.name;
  label.textContent = 'Souris · connectée' + (s.batteryPercent == null ? '' : ' · ' + s.batteryPercent + ' %');
  localStorage.setItem('souris', label.textContent); localStorage.setItem('souris-nom', s.name);
  batteryAlert(s);
  if (client?.device) localStorage.setItem('souris-id', [client.device.vendorId, client.device.productId].map(v => v.toString(16).padStart(4, '0')).join(':'));
  const act = async fn => {
    if (busy || !client) return; busy = true; box.classList.add('wait');
    try { await fn(); show(await client.readStatus(), 'Appliqué et relu.'); }
    catch (e) { show(s, 'Erreur : ' + e.message); }
    finally { busy = false; box.classList.remove('wait'); }
  };
  const again = () => show(s);
  const names = client.setButtonMapping ? Object.keys(s.buttonMappings || {}) : [];
  const tabs = ['DPI', client.setPollingRate && 'Polling rate', names.length && 'Boutons', 'Capteur'].filter(Boolean);
  if (!tabs.includes(tab)) tab = 'DPI';
  if (!names.includes(picked)) picked = names[0];
  const head = el('div', '', {className: 'mh'});
  head.append(el('h2', s.name), el('p', s.batteryPercent == null ? 'Connectée' : 'Batterie ' + s.batteryPercent + ' %'));
  const profiles = client.setProfile && s.profileCount ? row(...Array.from({length: s.profileCount}, (_, i) => button('Profil ' + (i+1), () => act(() => client.setProfile(i+1)), s.activeProfile === i+1))) : row();
  const art = el('div', '', {className: 'art'});
  art.innerHTML = '<svg viewBox="0 0 592 220" width="100%" height="260">' + MOUSE + '</svg>';
  names.slice(0, POS.length).forEach((n, i) => {
    const b = button(i+1, () => { picked = n; tab = 'Boutons'; again(); }, tab === 'Boutons' && picked === n);
    b.className += ' dot'; b.title = n; b.style.left = (POS[i][0]/592*100) + '%'; b.style.top = (POS[i][1]/220*260) + 'px'; art.append(b);
  });
  const panel = el('div', '', {className: 'mp'});
  if (tab === 'DPI') {
    const ui = s.ui?.dpiStageEditor || {}, stages = s.dpiStages || [], active = s.activeDpiStage ?? 0;
    const options = client.getDpiOptions?.() || [];
    const snap = v => options.length ? options.reduce((a, b) => Math.abs(b-v) < Math.abs(a-v) ? b : a) : v;
    const write = v => act(() => client.setDpiStageValue && stages.length ? client.setDpiStageValue(active, snap(v)) : client.setDpi(snap(v)));
    if (client.setActiveDpiStage) panel.append(stagesRow(...stages.map((d, i) => button(d + ' DPI · palier ' + (i+1), () => act(() => client.setActiveDpiStage(i)), i === active))));
    const big = el('div', s.dpi + ' DPI', {className: 'big'});
    const range = el('input', '', {type: 'range', min: ui.minDpi || 50, max: 6400, step: ui.stepDpi || 50, value: s.dpi, ariaLabel: 'DPI', oninput: () => big.textContent = range.value + ' DPI', onchange: () => write(+range.value)});
    const exact = el('input', '', {type: 'number', value: s.dpi, ariaLabel: 'DPI exact', onchange: () => write(+exact.value)});
    panel.append(big, range, row(el('span', 'Valeur exacte'), exact));
  } else if (tab === 'Polling rate') {
    panel.append(el('p', 'Plus la fréquence est haute, plus la batterie se vide vite.'), row(...(s.supportedPollingRates || [125, 500, 1000]).map(v => button(v + ' Hz', () => act(() => client.setPollingRate(v)), v === s.pollingRateHz))));
  } else if (tab === 'Boutons') {
    panel.append(el('p', picked + ' · actuellement : ' + s.buttonMappings[picked]), row(...s.buttonOptions.map(a => button(a, () => act(() => client.setButtonMapping(picked, a)), a === s.buttonMappings[picked]))));
  } else {
    [['Motion Sync', 'motionSync', 'setMotionSync'], ['Ripple control', 'rippleControl', 'setRippleControl'], ['Angle snapping', 'angleSnapping', 'setAngleSnapping']].forEach(([t, k, fn]) => {
      if (client[fn] && s[k] != null) panel.append(row(el('span', t, {className: 'grow'}), button(s[k] ? 'Activé' : 'Désactivé', () => act(() => client[fn](!s[k])), s[k])));
    });
    if (client.setLiftOffDistance && s.supportedLiftOffDistances?.length) panel.append(row(el('span', 'Distance de décrochage', {className: 'grow'}), ...s.supportedLiftOffDistances.map(v => button(FR[v] || v, () => act(() => client.setLiftOffDistance(v)), v === s.liftOffDistance))));
    if (!panel.children.length) panel.append(el('p', 'Aucun réglage de capteur pour cette souris.'));
  }
  box.replaceChildren(head, profiles, row(...tabs.map(t => button(t, () => { tab = t; again(); }, tab === t))), art, panel, el('p', message || '', {className: 'msg'}), row(button('Déconnecter la souris', disconnect)));
}
async function disconnect() {
  if (busy) return;
  const c = client; client = null;
  localStorage.setItem('souris-off', '1'); localStorage.removeItem('souris');
  lost('Souris déconnectée. Clique sur « Chercher ma souris » pour en connecter une.');
  try { await c?.close?.(); await c?.device?.close(); } catch {}
}
// Connectée dès le lancement, et gardée tant que l'appli est ouverte.
let last = null, open = false;
function lost(message) { last = null; ['souris','souris-nom','souris-id'].forEach(k => localStorage.removeItem(k)); label.previousElementSibling.textContent = 'Souris'; label.textContent = 'Souris · non connectée'; idle(message); }
// Relit la souris ; si elle a été débranchée, on la relâche et on la recherche à nouveau.
async function check() {
  if (busy) return;
  if (!client) return connect(false);
  busy = true;
  try {
    const s = await client.readStatus(), changed = JSON.stringify(s) !== JSON.stringify(last);
    last = s;
    // Redessine seulement si quelque chose a changé, pour éviter tout clignotement.
    if (changed && document.activeElement?.tagName !== 'INPUT') show(s);
  }
  catch { const c = client; client = null; try { await c.close?.(); await c.device?.close(); } catch {} lost(); }
  finally { busy = false; }
}
new MutationObserver(() => {
  const now = sheet.classList.contains('on');
  if (now === open) return; open = now;
  if (now) { if (last) show(last); check(); }
}).observe(sheet, {attributes: true, attributeFilter: ['class']});
label.textContent = localStorage.getItem('souris') || label.textContent;
idle(); setTimeout(() => connect(false), 1000); // après l'intro, pour ne pas la saccader
setInterval(check, 5000);
})();
