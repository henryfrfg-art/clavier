// Accueil du hub : souris à gauche, clavier à droite.
(() => {
const call = window.__TAURI__.core.invoke, make = (tag, html, cls) => { const e = document.createElement(tag); e.innerHTML = html || ''; if (cls) e.className = cls; return e; };
const home = make('div', `<div id="hf"><div id="ht">CLAVIER</div>
<button class="hc" data-o="mouse" style="left:52px"><canvas></canvas><b>Souris</b><small>Recherche…</small></button>
<button class="hc" data-o="kb" style="left:338px"><canvas></canvas>Wraith W60<small>Recherche…</small></button>
<div id="hl" aria-live="polite"></div><div id="hv">Version</div><button id="hu">Mise à jour</button><div id="hn"></div>
<div id="hm"><button aria-label="Retour">←</button><h2>Teevolution Terra Pro</h2><p>Les réglages de la souris arrivent bientôt : ses commandes ne sont pas encore décodées.</p><p>Noms des périphériques vus sur ce PC :</p><pre></pre></div></div>`);
home.id = 'home'; document.documentElement.append(home);
const splash = document.querySelector('#splash'); if (splash) { document.documentElement.append(splash); setTimeout(() => splash.remove(), 1100); }
const $ = q => home.querySelector(q), frame = $('#hf'), sheet = $('#hm'), cards = home.querySelectorAll('.hc');
const back = make('button', '<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M19 12H5m6-6-6 6 6 6"/></svg>'); back.id = 'hb'; back.setAttribute('aria-label', 'Retour à l’accueil'); document.querySelector('header').prepend(back);
function fit() { frame.style.transform = `translate(-50%,-50%) scale(${Math.min(innerWidth/640, innerHeight/640)})`; }
addEventListener('resize', fit); fit();
const toHome = () => { sheet.classList.remove('on'); home.classList.remove('gone'); };
cards.forEach(c => c.onclick = () => {
  if (c.dataset.o === 'mouse') sheet.classList.add('on');
  else { home.style.transformOrigin = '70% 50%'; home.classList.add('gone'); }
});
back.onclick = $('#hm button').onclick = toHome;
addEventListener('keydown', e => { if (e.key === 'Escape') toHome(); });
addEventListener('mouseup', e => { if (e.button === 3) { e.preventDefault(); toHome(); } });
call('devices').then(d => {
  const [ms, kb] = home.querySelectorAll('small');
  if (!ms.textContent.includes('connectée')) ms.textContent = d.mouse ? 'Souris · détectée' : 'Souris · non reconnue';
  kb.textContent = d.keyboard ? 'Clavier · détecté' : 'Aucun clavier compatible détecté';
  kb.previousElementSibling.textContent = d.keyboard ? 'Wraith W60' : 'Clavier';
  if (!d.mouse && !localStorage.getItem('souris')) ms.previousElementSibling.textContent = 'Souris';
  $('#hn').textContent = `${d.mouse + d.keyboard} appareil(s) reconnu(s)`;
}).catch(e => $('#hn').textContent = 'Erreur : ' + e);
call('app_version').then(v => $('#hv').textContent = 'Version ' + v);
// Clavier Wooting ou VIA/Vial : lecture seule, aucune commande d'écriture n'est appelée.
async function showKeyboard(dev) {
  const view = make('div', '<button aria-label="Retour">←</button><h2></h2><div></div>'); view.id = 'hk';
  const body = view.lastElementChild, add = (tag, text) => { const e = document.createElement(tag); e.textContent = text; body.append(e); return e; };
  let session;
  view.firstElementChild.onclick = async () => { view.remove(); try { await session?.close(); } catch {} };
  view.querySelector('h2').textContent = dev.productName || 'Clavier'; add('p', 'Lecture…'); home.append(view);
  try {
    session = await OpenKeyboard.driverFor(dev).open(dev, () => navigator.hid.getDevices());
    const id = await session.readIdentity(); body.textContent = '';
    add('p', id.vendorName + ' · firmware ' + id.firmwareVersion + ' · lecture seule' + (id.hardwareVerified ? '' : ' · modèle non vérifié'));
    // Ce qui est lisible sur ce clavier ; le reste est barré d'une croix.
    const feats = add('ul', ''); feats.className = 'feats';
    for (const [name, ok] of [['Touches', session.keymap], ['Actionnement', session.profiles], ['Rapid trigger', session.profiles], ['Changer les touches'], ['Éclairage'], ['Dead band'], ['SOCD']]) {
      const li = document.createElement('li'); li.textContent = (ok ? '✓ ' : '✕ ') + name + (ok ? ' (lecture)' : '');
      li.className = ok ? '' : 'no'; if (!ok) li.title = 'Non disponible dans Clavier pour ce clavier'; feats.append(li);
    }
    if (session.profiles) {
      const active = await session.profiles.readActiveSlot();
      for (const s of await session.profiles.listProfiles()) {
        const p = await session.profiles.readProfile(s.slot);
        add('p', (s.slot === active ? '● ' : '○ ') + s.name + ' : actuation ' + p.actuationMillimeters.toFixed(2) + ' mm, rapid trigger ' + (p.rapidTrigger.enabled ? 'activé' : 'désactivé'));
      }
    }
    if (session.keymap) {
      const map = await session.keymap.readKeymap(), board = add('div', ''); board.className = 'kmap';
      const u = 590 / Math.max(...map.physicalKeys.map(k => k.x + k.width));
      board.style.height = Math.max(...map.physicalKeys.map(k => k.y + k.height)) * u + 'px';
      for (const k of map.physicalKeys) {
        const e = document.createElement('i');
        e.textContent = map.layers[0]?.[k.matrixRow]?.[k.matrixColumn]?.label ?? '';
        Object.assign(e.style, {left: k.x*u+'px', top: k.y*u+'px', width: k.width*u-3+'px', height: k.height*u-3+'px'}); board.append(e);
      }
    }
  } catch (e) { add('p', 'Erreur : ' + e.message); }
}
// Autres appareils gaming branchés : nommés ici, et identifiés au clic si un pilote existe.
async function others() {
  let found; try { found = await call('gaming_list'); } catch { return; }
  delete found[localStorage.getItem('souris-id')]; // la souris connectée a déjà sa carte
  const list = $('#hl'), key = JSON.stringify(found);
  if (list.dataset.k === key) return; list.dataset.k = key;
  list.replaceChildren(...Object.entries(found).map(([id, name]) => {
    const b = make('button'); name = window.PERIHUB?.[id] ?? name; b.textContent = name;
    b.onclick = async () => {
      b.textContent = name + ' · lecture…';
      try {
        const [vendor, product] = id.split(':').map(x => parseInt(x, 16));
        const lib = src => new Promise((ok, ko) => document.head.append(Object.assign(document.createElement('script'), {src, onload: ok, onerror: ko})));
        if (!window.OpenKeyboard) await lib('ok.js');
        const kb = (await navigator.hid.getDevices()).find(d => d.vendorId === vendor && d.productId === product && OpenKeyboard.isSupportedKeyboard(d));
        if (kb) { b.textContent = name; await showKeyboard(kb); return; }
        if (!window.OpenMouse) await new Promise((ok, ko) => document.head.append(Object.assign(document.createElement('script'), {src: 'om.js', onload: ok, onerror: ko})));
        const dev = (await navigator.hid.getDevices()).find(d => d.vendorId === vendor && d.productId === product && OpenMouse.clientSupportScore(d) > 0);
        if (!dev) { b.textContent = name + ' · détecté, pas encore réglable'; return; }
        const c = OpenMouse.createSupportedClient(dev);
        try { await c.open?.(); const s = await c.readStatus(); b.textContent = s.name + ' · reconnu'; }
        finally { await c.close?.(); await dev.close(); }
      } catch (e) { b.textContent = name + ' · lecture impossible'; b.title = String(e); }
    };
    return b;
  }));
}
setTimeout(others, 1200); setInterval(() => { if (!home.classList.contains('gone')) others(); }, 5000);
// Vérifie au lancement, puis demande : rien n'est installé sans un « Oui ».
function propose(u) {
  $('#ub')?.remove();
  const d = make('div', '<div role="dialog" aria-modal="true" aria-labelledby="ut"><h3 id="ut"></h3><p></p><button class="no">Plus tard</button><button class="yes">Mettre à jour</button></div>'); d.id = 'ub';
  d.querySelector('h3').textContent = 'La version ' + u.version + ' est disponible';
  d.querySelector('p').textContent = u.notes || 'Améliorations et corrections.';
  d.querySelector('.no').onclick = () => d.remove();
  const yes = d.querySelector('.yes');
  yes.onclick = async () => { yes.disabled = true; yes.textContent = 'Installation…';
    try { await call('update_install'); } catch (e) { yes.disabled = false; yes.textContent = 'Réessayer'; d.querySelector('p').textContent = 'Échec : ' + e; } };
  home.append(d); yes.focus();
}
async function verify(asked) {
  const b = $('#hu'); if (asked) b.textContent = 'Recherche…';
  try {
    const u = await call('update_check');
    b.textContent = u ? 'Version ' + u.version + ' disponible' : asked ? 'Application à jour' : 'Mise à jour';
    if (u) propose(u);
  } catch (e) { b.textContent = asked ? 'Échec, réessayer' : 'Mise à jour'; b.title = String(e); }
}
$('#hu').onclick = () => verify(true);
setTimeout(() => verify(false), 1500);
// 3D : dessinée seulement quand elle change.
function view(canvas, build, dist, ry) {
  const r = new THREE.WebGLRenderer({canvas, antialias:true, alpha:true}), sc = new THREE.Scene(), cam = new THREE.PerspectiveCamera(30, 224/150, .1, 200), g = new THREE.Group();
  build(g); g.rotation.y = ry; sc.add(g, new THREE.HemisphereLight(0xffffff, 0x202030, .8));
  const l = new THREE.DirectionalLight(0xffffff, .6); l.position.set(5, 9, 6); sc.add(l);
  cam.position.set(0, dist*.66, dist*.75); cam.lookAt(0, 0, 0); r.setPixelRatio(2); r.setSize(224, 150, false);
  const draw = () => r.render(sc, cam); draw();
  const card = canvas.parentNode;
  card.onpointermove = e => { const b = card.getBoundingClientRect(); g.rotation.y = ry + ((e.clientX-b.left)/b.width - .5)*.9; draw(); };
  card.onpointerleave = () => { g.rotation.y = ry; draw(); };
}
const mat = c => new THREE.MeshStandardMaterial({color:c, roughness:.55});
function box(g, w, h, d, c, x, y, z) { const m = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), mat(c)); m.position.set(x, y, z); g.add(m); }
function keyboard(g) {
  box(g, 15.4, .8, 5.6, '#24262e', 0, 0, 0);
  const ones = n => Array(n).fill(1);
  [[...ones(13),2], [1.5,...ones(12),1.5], [1.75,...ones(11),2.25], [2.25,...ones(10),2.75], [1.25,1.25,1.25,6.25,1.25,1.25,1.25,1.25]].forEach((row, i) => {
    let x = -7.5; row.forEach(w => { box(g, w-.12, .45, .86, '#3b3e49', x+w/2, .6, i-2); x += w; });
  });
}
function mouse(g) {
  const geo = new THREE.SphereGeometry(1, 48, 24, 0, Math.PI*2, 0, Math.PI/2), p = geo.attributes.position;
  for (let i = 0; i < p.count; i++) { const x = p.getX(i), y = p.getY(i), z = p.getZ(i);
    p.setXYZ(i, x*1.75*(1-.12*Math.exp(-z*z*8)), y*(2+.45*z-.35*x)*(1-.15*z*z), z*3.15); }
  geo.computeVertexNormals(); g.add(new THREE.Mesh(geo, mat('#f1f1ee'))); box(g, 3, .15, 5, '#d9d9d5', 0, 0, 0);
  const w = new THREE.Mesh(new THREE.CylinderGeometry(.42, .42, .3, 24), mat('#777a82')); w.rotation.z = Math.PI/2; w.position.set(0, 1.35, -1.75); g.add(w);
}
const [cm, ck] = home.querySelectorAll('canvas');
try { view(cm, mouse, 14, -.6); view(ck, keyboard, 23, -.35); } catch (e) { $('#hn').textContent = '3D indisponible'; }
})();
