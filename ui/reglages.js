// Roue crantée : apparence, démarrage et sauvegarde.
(() => {
const root = document.documentElement;
const anim = () => root.classList.toggle('noanim', pref('anim', '1') === '0');
anim();
const gear = el('button', {id: 'gear', textContent: '⚙', title: 'Réglages', ariaLabel: 'Réglages'});
const veil = el('div', {id: 'set', hidden: true}), box = el('div', {role: 'dialog', ariaModal: 'true', ariaLabel: 'Réglages'});
veil.append(box); root.append(gear, veil);
const PRESET = {calme: 'Calme', relief: 'Relief', atelier: 'Atelier'};
let note = '', saves = [], armed = '';
const load = async () => { try { saves = await call('backup_list'); } catch { saves = []; } draw(); };
const label = p => { const m = p.match(/profil(\d)_(\d+)/); return m ? profileName(+m[1]) + ' · ' + new Date(m[2] * 1000).toLocaleString('fr-FR') : p; };
// Restaurer écrase des réglages : un second clic confirme.
async function restore(p) {
  if (armed !== p) { armed = p; return draw(); }
  armed = ''; note = 'Restauration… ne débranche pas le clavier.'; draw();
  try { note = await call('backup_restore', {path: p}); await refresh(); panel(); } catch (e) { note = 'Erreur : ' + e; }
  draw();
}
function draw() {
  const group = (title, map, key, def) => [el('h3', {textContent: title}), el('div', {className: 'opts'}, ...Object.entries(map).map(([v, n]) => {
    const b = btn(n, pref(key, def) === v, () => {
      localStorage.setItem(key, v);
      if (key === 'theme' && PRESET[v]) localStorage.setItem('pal', PRESET[v]);
      look(); anim(); keyboard(); draw();
    });
    if (key === 'pal') { const dot = el('i', {className: 'dot'}); dot.style.background = '#' + PAL[v].split(' ')[1]; b.prepend(dot); }
    return b;
  }))];
  const top = box.scrollTop;
  box.replaceChildren(
    el('header', {}, el('h2', {textContent: 'Réglages'}), btn('Fermer', false, () => veil.hidden = true)),
    el('h3', {textContent: 'Noms des profils (gardés sur ce PC)'}),
    el('div', {className: 'opts'}, ...[1,2,3,4].map(p => {
      const i = el('input', {value: names()[p-1] || '', placeholder: 'Profil ' + p, maxLength: 16, ariaLabel: 'Nom du profil ' + p});
      i.onchange = () => { const n = names(); n[p-1] = i.value.trim(); localStorage.setItem('noms', JSON.stringify(n)); nav(); };
      return i;
    }), btn('Réinitialiser les noms', false, () => { localStorage.removeItem('noms'); nav(); draw(); })),
    ...group('Thème', THEMES, 'theme', 'wootility'),
    ...group('Disposition', {'0': 'QWERTY', '1': 'AZERTY'}, 'az', '0'),
    ...group('Palette', Object.fromEntries(Object.keys(PAL).map(n => [n, n])), 'pal', 'Obsidian'),
    ...group('Animations', {'1': 'Activées', '0': 'Désactivées'}, 'anim', '1'),
    ...group('Au démarrage, ouvrir', {home: 'Accueil', kb: 'Clavier', mouse: 'Souris'}, 'start', 'home'),
    el('h3', {textContent: 'Sauvegarde'}),
    el('div', {className: 'opts'}, btn('Sauvegarder le profil actif du clavier', false, async () => {
      note = 'Sauvegarde…'; draw();
      try { note = (await call('backup_now')) || 'Sauvegardé.'; } catch (e) { note = 'Erreur : ' + e; }
      load();
    })),
    el('p', {textContent: note}),
    el('div', {className: 'opts'}, ...saves.slice(0, 8).map(p => btn((armed === p ? 'Confirmer : ' : 'Restaurer : ') + label(p), armed === p, () => restore(p)))),
    el('p', {textContent: 'Restauration possible sur les profils 2 à 4 : choisis d’abord le profil de la sauvegarde.'}));
  box.scrollTop = top;
}
gear.onclick = () => { note = ''; armed = ''; draw(); veil.hidden = false; load(); };
veil.onclick = e => { if (e.target === veil) veil.hidden = true; };
addEventListener('keydown', e => { if (e.key === 'Escape') veil.hidden = true; });
const start = pref('start', 'home');
if (start !== 'home') document.querySelector(`#home .hc[data-o="${start}"]`)?.click();
})();
