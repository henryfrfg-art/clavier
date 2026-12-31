// Accueil du hub : souris à gauche, clavier à droite.
(() => {
const call = window.__TAURI__.core.invoke, make = (tag, html, cls) => { const e = document.createElement(tag); e.innerHTML = html || ''; if (cls) e.className = cls; return e; };
const home = make('div', `<div id="hf"><div id="ht">CLAVIER</div>
<button class="hc" data-o="mouse" style="left:52px"><canvas></canvas><b>Souris</b><small>Recherche…</small></button>
<button class="hc" data-o="kb" style="left:338px"><canvas></canvas>Wraith W60<small>Recherche…</small></button>
<div id="hv">Version</div><button id="hu">Mise à jour</button><div id="hn"></div>
<div id="hm"><button aria-label="Retour">←</button><h2>Teevolution Terra Pro</h2><p>Les réglages de la souris arrivent bientôt : ses commandes ne sont pas encore décodées.</p><p>Noms des périphériques vus sur ce PC :</p><pre></pre></div></div>`);
home.id = 'home'; document.documentElement.append(home);
const splash = document.querySelector('#splash'); if (splash) { document.documentElement.append(splash); setTimeout(() => splash.remove(), 1100); }
const $ = q => home.querySelector(q), frame = $('#hf'), sheet = $('#hm'), cards = home.querySelectorAll('.hc');
const back = make('button', '←'); back.id = 'hb'; back.setAttribute('aria-label', 'Retour à l’accueil'); document.querySelector('header').prepend(back);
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
  kb.textContent = d.keyboard ? 'Clavier · détecté' : 'Aucun Wraith W60 détecté';
  $('#hn').textContent = `${d.mouse + d.keyboard} appareil(s) reconnu(s)`;
}).catch(e => $('#hn').textContent = 'Erreur : ' + e);
call('app_version').then(v => $('#hv').textContent = 'Version ' + v);
let next = null;
$('#hu').onclick = async () => {
  const b = $('#hu'); b.disabled = true;
  try {
    if (next) { b.textContent = 'Installation…'; await call('update_install'); }
    else { b.textContent = 'Recherche…'; next = await call('update_check'); b.textContent = next ? 'Installer la ' + next : 'Application à jour'; }
  } catch (e) { b.textContent = 'Échec, réessayer'; b.title = String(e); }
  b.disabled = false;
};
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
