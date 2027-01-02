const $ = id => document.getElementById(id);
// Les lectures du clavier sont gardées en mémoire : une page déjà lue s'affiche tout de suite.
// Toute écriture, tout changement de profil ou relecture vide cette mémoire.
const READS = ['light_get','remap_get','band_get','poll_get','socd_get','other_get'], memo = new Map();
const call = (cmd, args) => {
  const invoke = window.__TAURI__.core.invoke;
  if (!READS.includes(cmd)) {
    if (!/_set$|^switch_profile$|^read_keys$|^backup_restore$|^profile_import$/.test(cmd)) return invoke(cmd, args);
    memo.clear(); return invoke(cmd, args).finally(() => memo.clear());
  }
  if (!memo.has(cmd)) { const p = invoke(cmd, args); memo.set(cmd, p); p.catch(() => memo.get(cmd) === p && memo.delete(cmd)); }
  return memo.get(cmd).then(v => structuredClone(v));
};
// Retour sur la fenêtre : le clavier a pu être réglé entre-temps (touche Fn, autre logiciel).
addEventListener('focus', () => memo.clear());
// Après le démarrage, les pages sont lues à l'avance, une par une.
async function preload() { for (const c of READS) { try { await call(c); } catch {} } }
const names = () => { try { return JSON.parse(localStorage.getItem('noms')) || []; } catch { return []; } };
const profileName = p => names()[p-1] || 'Profil '+p;
const PAL = {Graphite:'17181C E8E9EE',Obsidian:'111318 8B7CFF',Cyberpunk:'10121B 00E5FF',Solar:'17130F FF9D00',Voltage:'151512 E9F542',Crimson:'171114 FF4268',Emerald:'101915 27D69B',Sapphire:'101522 438BFF',Amethyst:'19121D C477FF',Arctic:'101A20 76E4E8',Sakura:'1B1319 FF91C8',Copper:'1B1512 D98B55',Glacier:'EAF0F5 397DCE',Ivory:'F4F0E7 B78A42',Lavender:'F0ECF8 9171D5','Acid Lime':'141711 B7F34A',Calme:'1B1D20 E9EBEE',Relief:'15171A 7DB4FF',Atelier:'191A1C F2B45A',
  'Néon':'0d0b1f 22e6c3 1c1840',Braise:'1a0f0c ff7a3d 33201a','Océan':'07182b 4db5ff 102b49',Violet:'170d24 c084fc 2c1b44','Forêt':'111a14 9bd68c 213127',Clair:'f4f2ee b3261e ffffff'};
const THEMES = {wootility:'Wootility',wraith:'Wraith Original',evidence:'Evidence Based',studio:'Studio Premium',glass:'Floating Glass',calme:'Calme',relief:'Relief',atelier:'Atelier'};
const PAGES = ['Keymap','Actuation','Dead band','Polling','SOCD','Éclairage','Autre'];
let sel = new Set(), undo = null, form = null, writing = false, wanted = null;
let rows = [], profile = 0, page = 'Actuation', cache = {};
const pref = (k, d) => localStorage.getItem(k) || d;
const say = t => $('status').textContent = t;
const el = (tag, props = {}, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };
const btn = (text, on, onclick) => el('button', {textContent: text, className: on ? 'on' : '', onclick, ariaPressed: on});
const lum = h => [0,2,4].map(i => parseInt(h.substr(i,2),16)/255).map(v => v<=.03928 ? v/12.92 : ((v+.055)/1.055)**2.4).reduce((s,v,i) => s+v*[.2126,.7152,.0722][i], 0);
function look() {
  const [bg, ac, surface] = PAL[pref('pal','Obsidian')].split(' '), st = document.documentElement.style;
  // La couleur d'accent teinte aussi les fonds, pour que chaque palette se voie nettement.
  const mix = p => '#'+[0,2,4].map(i => Math.round(parseInt(bg.substr(i,2),16)*(1-p) + parseInt(ac.substr(i,2),16)*p).toString(16).padStart(2,'0')).join('');
  // Les nouvelles palettes ont leurs propres fonds ; les anciennes sont teintées par l'accent.
  const back = surface ? '#'+bg : mix(.13);
  st.setProperty('--bg',back); st.setProperty('--t1', surface ? '#'+surface : mix(.2)); st.setProperty('--t2', surface ? `color-mix(in srgb, #${surface}, #${ac} 22%)` : mix(.32)); st.setProperty('--ac','#'+ac);
  window.__TAURI__.core.invoke('bar_theme', {dark: [0,2,4].reduce((t,i) => t + parseInt(bg.substr(i,2),16), 0) < 384,
    // Windows attend les couleurs dans l'ordre bleu, vert, rouge.
    color: parseInt(back.slice(5,7)+back.slice(3,5)+back.slice(1,3), 16), text: lum(bg) > .4 ? 0x1c1817 : 0xf7f3f2}).catch(() => {});
  st.setProperty('--fg', lum(bg) > .4 ? '#17181c' : '#f2f3f7');
  st.setProperty('--on', lum(ac) > .18 ? '#000' : '#fff');
  document.body.dataset.theme = pref('theme','wootility');
  fit();
}
// Tous les thèmes : la petite fenêtre est agrandie en bloc, sans changer la mise en page.
function fit() {
  // Petite fenêtre : tout rétrécit avec elle. Grande fenêtre : on agrandit peu, on gagne surtout de la place.
  const b = document.body.style, raw = Math.min(innerWidth/1200, innerHeight/780), k = Math.min(raw, 1); // jamais d'agrandissement : en plein écran on gagne de la place
  Object.assign(b, {position: 'fixed', left: '0', top: '0', transformOrigin: '0 0', width: innerWidth/k+'px', height: innerHeight/k+'px', transform: `scale(${k})`});
}
addEventListener('resize', fit);
// Sur chaque touche : actuation en orange, appui et relâchement en rouge (relâchement vert s'il est séparé).
function marks(k, id) {
  if (tags[id] && page !== 'Actuation') return [el('small',{textContent: tags[id]})];
  if (!k || page !== 'Actuation') return [];
  const mm = v => (v*.02).toFixed(2), span = (cls, v) => el('em', {className:cls, textContent:mm(v)});
  return [span('a', k[1]), ...(k[0] ? [el('small', {}, span('p', k[3]), span(k[0] === 13 ? 'r sep' : 'r', k[4]))] : [])];
}
// Bouton de réinitialisation : un second clic confirme.
function reset(label, action) {
  const b = btn(label, false, () => { if (b.dataset.sure) return action(); b.dataset.sure = 1; b.textContent = 'Clique encore pour confirmer'; setTimeout(() => { delete b.dataset.sure; b.textContent = label; }, 3000); });
  b.classList.add('danger'); return b;
}
function keyboard(keys = cache[profile] || {}) {
  const az = pref('az','') === '1', fr = {Q:'A',W:'Z',A:'Q',Z:'W',';:':'M',M:',?',',<':';.','.>':':/','/?':'!§'};
  $('kbd').replaceChildren(...rows.map(r => el('div', {className:'row'}, ...r.map(k => {
    const d = el('div', {className:'key'}, el('span',{textContent: az && fr[k.n] || k.n}), ...marks(keys[k.id], k.id));
    if (['Actuation','Dead band','Keymap'].includes(page)) { d.classList.toggle('sel', sel.has(k.id)); d.tabIndex = 0; d.role = 'button'; d.onclick = () => { sel.has(k.id) ? sel.delete(k.id) : sel.add(k.id); form = null; panel(); }; d.onkeydown = e => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); d.click(); } }; }
    d.style.setProperty('--w', k.w); return d; }))));
}
function nav() {
  $('profiles').replaceChildren(...[1,2,3,4].map(p => btn(profileName(p), p===profile, () => go(p))));
  $('menu').replaceChildren(...PAGES.map(n => { const b = btn(n, n===page, () => { page = n; sel.clear(); form = null; tags = {}; nav(); const box = $('panel'); box.replaceChildren(); box.classList.add('enter'); panel().then(() => setTimeout(() => box.classList.remove('enter'), 400)); }); b.prepend(icon(n)); return b; }));
}
async function run(text, fn) { say(text); try { say((await fn()) || 'Prêt'); } catch (e) { say('Erreur : '+e); } }
async function refresh() {
  await run('Lecture…', async () => { const s = await call('read_keys'); profile = s.profile; cache[profile] = s.keys; remember(); });
  keyboard(); nav();
}
async function go(p) {
  if (p === profile) return;
  profile = p; tags = {}; sel.clear(); undo = form = wanted = null; keyboard(); nav();
  await run('Changement…', async () => { await call('switch_profile', {target: p}); });
  if (!cache[p] || $('status').textContent !== 'Prêt') await refresh();
  panel();
}
const ICONS = {Keymap:'M3 6h18v12H3zM7 10h.01M12 10h.01M17 10h.01M8 14h8','Dead band':'M4 5h16M4 19h16M12 9v6',Polling:'M3 12h4l3-7 4 14 3-7h4',SOCD:'M4 8h14l-4-4M20 16H6l4 4',Actuation:'M12 3v12m-5-5 5 5 5-5M5 21h14','Éclairage':'M9 18h6m-5 3h4M12 3a6 6 0 0 0-3 11v1h6v-1a6 6 0 0 0-3-11z',Autre:'M4 4h6v6H4zm10 0h6v6h-6zM4 14h6v6H4zm10 0h6v6h-6z',Sauvegarde:'M5 3h11l3 3v15H5zM8 3v5h7V3M8 21v-7h8v7',Apparence:'M12 3a9 9 0 1 0 0 18c3 0 0-4 3-4h3c2 0 3-2 3-4a9 9 0 0 0-9-10zM8 11h.01M11 7h.01M16 9h.01'};
function icon(n) { const t = document.createElement('template'); t.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${ICONS[n]}"/></svg>`; return t.content.firstChild; }
const card = (title, ...kids) => el('div', {className:'card'}, el('h3', {textContent:title}), el('div', {className:'body'}, ...kids));
let turn = 0, sending = false, queued = null;
async function panel() {
  const me = ++turn, box = $('panel'), show = (...x) => me === turn && box.replaceChildren(...x);
  $('title').textContent = page;
  keyboard();
  if (page === 'Actuation') actuation(show);
  else if (EXTRA[page]) await run('Lecture…', () => EXTRA[page](show));
  else await run('Lecture…', async () => {
    if (page === 'Autre') {
      const s = await call('other_get');
      const toggle = (n, i) => { const b = el('button', {className:'switch', role:'switch', ariaChecked:String(s.flags[i]), onclick: () => {
        const f = [...s.flags]; f[i] = !f[i]; run('Écriture…', () => call('other_set',{profile: s.profile, f})).then(panel); }}, el('span',{textContent:n}), el('i')); return b; };
      show(card('Verrouillages (communs aux 4 profils)', ...['Bloquer Windows','Bloquer Shift+Tab','Bloquer Alt+Tab','Bloquer Alt+F4'].map(toggle)), card('Saisie', ...[['N-Key', false], ['6-Key', true]].map(([n, v]) => btn(n, !!s.flags[4] === v, () => {
        const f = [...s.flags]; f[4] = v; run('Écriture…', () => call('other_set',{profile: s.profile, f})).then(panel); }))), card('Réinitialisation', reset('Réinitialiser (tout débloqué, N Key)', () => run('Écriture…', () => call('other_set',{profile: s.profile, f:[false,false,false,false,false]})).then(panel))));
    } else {
      const s = await call('light_get');
      const send = async () => {
        draw(); queued = {profile: s.profile, effect: s.effect, bright: s.bright, rgb: s.rgb, speed: s.speed, dir: s.dir};
        if (sending) return;
        sending = true;
        while (queued) {
          const next = queued; queued = null; say('Écriture…');
          try { await call('light_set', next); say('Prêt'); }
          catch (e) { queued = null; await panel(); say('Erreur : '+e); }
        }
        sending = false;
      };
      const range = el('input', {type:'range', min:1, max:5, value:s.bright, ariaLabel:'Luminosité', onchange: () => { s.bright = +range.value; send(); }});
      const hex = c => '#'+c.map(v => v.toString(16).padStart(2,'0')).join(''), rgb = h => [1,3,5].map(i => parseInt(h.substr(i,2),16));
      const col = el('input', {type:'color', value:hex(s.rgb), ariaLabel:'Couleur libre', onchange: () => { s.rgb = rgb(col.value); send(); }});
      const sw = ['#ff0000','#ff7800','#ffdc00','#00dc3c','#00dcff','#005aff','#5500ff','#ff3cb4','#ffffff'].map(h => { const b = el('button', {className:'swatch', ariaLabel:'Couleur '+h, onclick: () => { s.rgb = rgb(h); send(); }}); b.style.background = h; return b; });
      const extra = () => {
        const [, , hasSpeed, dirs] = s.effects.find(e => e[0] === s.effect) || [0,0,false,[]], out = [];
        if (hasSpeed) { const v = el('input', {type:'range', min:1, max:5, value:s.speed, ariaLabel:'Vitesse', onchange: () => { s.speed = +v.value; send(); }}); out.push(card('Vitesse', v, el('b',{textContent:s.speed}))); }
        if (dirs.length) out.push(card('Sens', ...dirs.map(([d,n]) => btn(n, d === s.dir, () => { s.dir = d; send(); }))));
        return out;
      };
      const draw = () => show(card('Effet', ...s.effects.map(([c,n]) => btn(n, c===s.effect, () => { s.effect = c; s.dir = null; send(); }))), ...extra(), card('Luminosité (1 = éteint)', range, el('b',{textContent:s.bright})), card('Couleur', ...sw, col), card('Réinitialisation', reset('Réinitialiser l’éclairage (blanc fixe)', () => { Object.assign(s, {effect:0, bright:5, speed:4, dir:null, rgb:[255,255,255]}); send(); })));
      draw();
    }
  });
}
function actuation(show) {
  const keys = cache[profile] || {}, ids = [...sel].filter(i => keys[i]), first = keys[ids[0]];
  const pick = list => { sel = new Set(list); form = null; panel(); };
  const ZQ = ['2-2','3-2','3-3','3-4'], all = ids.length > 0 && ids.length === Object.keys(keys).length, zq = ids.length === 4 && ZQ.every(i => sel.has(i));
  const select = card(`Sélection : ${ids.length} touche(s)`, btn('Tout', all, () => pick(all ? [] : Object.keys(keys))), btn('ZQSD / WASD', zq, () => pick(zq ? [] : ZQ)), btn('Relire le clavier', false, () => refresh().then(panel)),
    reset('Réinitialiser l’actuation (61 touches, 1,70 mm)', () => write(Object.entries(keys).map(([i,o]) => [i, o, [0,85,85,o[3],o[4]]]).filter(c => String(c[1]) !== String(c[2])), false)));
  if (!first) return show(select, card('Réglage', el('p',{textContent:'Clique sur une ou plusieurs touches du clavier.'})));
  form ||= {rt: first[0] !== 0, sep: first[0] === 13, act: first[1], press: first[3], release: first[4]};
  const slider = (title, k, min, max) => {
    const out = el('b'), input = el('input', {type:'range', min, max, value:Math.min(form[k], max), ariaLabel:title});
    const text = () => out.textContent = (input.value*.02).toFixed(2)+' mm';
    input.oninput = text; input.onchange = () => { form[k] = +input.value; apply(); }; text();
    return {title, input, out, box: el('div', {}, el('span', {textContent: title}), input, out)};
  };
  const rt = el('button', {className:'switch', role:'switch', ariaChecked:String(form.rt), onclick: () => { form.rt = !form.rt; apply(); panel(); }}, el('span',{textContent:'Rapid trigger'}), el('i'));
  const toggle = el('button', {className:'switch', role:'switch', ariaChecked:String(form.sep), onclick: () => { form.sep = !form.sep; form.release = form.press; apply(); panel(); }}, el('span',{textContent:'Séparer appui et relâchement'}), el('i'));
  const act = slider('Actuation', 'act', 5, 170);
  // Tout le rapid trigger tient dans une seule carte : interrupteur, sensibilité, puis séparation.
  const sens = !form.rt ? [] : [...(form.sep ? [slider('Sensibilité appui', 'press', 1, 85), slider('Sensibilité relâchement', 'release', 1, 85)] : [slider('Sensibilité (appui et relâchement)', 'press', 1, 85)]).map(x => x.box), toggle];
  show(select, card(act.title, act.input, act.out), card('Rapid trigger', rt, ...sens),
    ...(undo ? [card('Historique', btn('Annuler le dernier changement', false, () => write(undo, true)))] : []));
}
function apply() {
  const f = form, keys = cache[profile];
  wanted = () => [...sel].filter(i => keys[i]).map(i => {
    const old = keys[i], cl = v => Math.min(v, 85);
    const next = f.rt ? [f.sep ? 13 : 12, f.act, f.act, cl(f.press), cl(f.sep ? f.release : f.press)] : [0, f.act, f.act, old[3], old[4]];
    return [i, old, next];
  }).filter(c => String(c[1]) !== String(c[2]));
  if (!writing) write(wanted(), false);
}
async function write(changes, isUndo) {
  if (writing || !changes.length) return;
  writing = true; wanted = isUndo ? null : wanted;
  const p = profile, keys = cache[p];
  say('Écriture…');
  changes.forEach(([i,,n]) => keys[i] = n); keyboard();
  try {
    const msg = await call('actuation_set', {profile: p, changes});
    remember();
    undo = isUndo ? null : changes.map(([i,o,n]) => [i,n,o]);
    if (isUndo) form = null;
    say(msg || 'Prêt'); writing = false;
    const rest = wanted && p === profile ? wanted() : []; wanted = null;
    if (rest.length) return write(rest, false);
    keyboard(); panel();
  } catch (e) { writing = false; wanted = null; form = null; await refresh(); await panel(); say('Erreur : '+e); }
}
if (!pref('graphite','')) { localStorage.setItem('pal','Graphite'); localStorage.setItem('theme','wootility'); localStorage.setItem('graphite','1'); }
const remember = () => { try { localStorage.setItem('etat', JSON.stringify({profile, cache})); } catch {} };
(async () => {
  look(); rows = await call('layout');
  try { const e = JSON.parse(localStorage.getItem('etat')); if (e) { profile = e.profile; cache = e.cache; } } catch {}
  keyboard(); nav(); if (cache[profile]) panel();
  await refresh(); remember(); await panel(); preload();
})();
