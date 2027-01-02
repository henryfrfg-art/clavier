// Roue crantée : apparence, démarrage et sauvegarde.
(() => {
const root = document.documentElement;
const anim = () => root.classList.toggle('noanim', pref('anim', '1') === '0');
anim();
const gear = el('button', {id: 'gear', textContent: '⚙', title: 'Réglages', ariaLabel: 'Réglages'});
const veil = el('div', {id: 'set', hidden: true}), box = el('div', {role: 'dialog', ariaModal: 'true', ariaLabel: 'Réglages'});
veil.append(box); root.append(gear, veil);
const PRESET = {calme: 'Calme', relief: 'Relief', atelier: 'Atelier'};
let view = '';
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
// Signalement : rien n'est envoyé tout seul, la personne voit le texte avant de le partager.
const pick = (label, list) => el('select', {ariaLabel: label}, ...list.map(v => el('option', {value: v, textContent: v})));
const kind = pick('Appareil concerné', ['Souris', 'Clavier', 'Application']);
const issue = pick('Problème', ['Ne se connecte pas', 'N’est pas reconnu', 'Un réglage ne s’applique pas', 'Valeurs ou limites fausses', 'Appareil affiché à tort (casque, etc.)', 'Affichage ou thème', 'Lenteur ou plantage', 'Autre']);
const model = el('input', {placeholder: 'Marque et modèle', ariaLabel: 'Marque et modèle'});
const text = el('textarea', {placeholder: 'Qu’as-tu fait ? Qu’attendais-tu ? Que s’est-il passé ?', ariaLabel: 'Description', rows: 3});
const out = el('textarea', {readOnly: true, rows: 7, ariaLabel: 'Rapport'});
let info = '';
const fill = () => out.value = `Appareil : ${kind.value}\nModèle : ${model.value || 'non précisé'}\nProblème : ${issue.value}\nDescription : ${text.value}\n\n${info}`;
// Le modèle est rempli tout seul, mais reste modifiable.
let edited = false, auto = {};
const prefill = () => { if (!edited) model.value = auto[kind.value] || ''; fill(); };
[issue, text].forEach(e => e.oninput = fill);
kind.oninput = () => { edited = false; prefill(); };
model.oninput = () => { edited = true; fill(); };
async function detect() {
  let version = '?', found = {}, d = {};
  try { version = await call('app_version'); found = await call('gaming_list'); d = await call('devices'); } catch {}
  info = `Version : ${version}\nWraith W60 : ${d.keyboard ? 'détecté' : 'non détecté'}\nSouris : ${localStorage.getItem('souris') || 'aucune connectée'}\nAutres appareils : ${Object.entries(found).map(([i, n]) => n + ' [' + i + ']').join(', ') || 'aucun'}`;
  auto = {Souris: localStorage.getItem('souris-nom') || '', Clavier: d.keyboard ? 'Wraith W60' : Object.entries(found).map(([i, n]) => window.PERIHUB?.[i] ?? n).join(', ')};
  prefill();
}
const copy = btn('Copier le rapport', false, async () => {
  try { await navigator.clipboard.writeText(out.value); copy.textContent = 'Rapport copié'; } catch { out.select(); copy.textContent = 'Appuie sur Ctrl+C'; }
});
const report = el('div', {className: 'report'}, el('div', {className: 'opts'}, kind, issue, model), text, out,
  el('div', {className: 'opts'}, copy, btn('Ouvrir la page GitHub', false, () => call('report_open'))),
  el('p', {textContent: 'Envoie le rapport copié par message, ou colle-le sur GitHub (compte nécessaire, visible par tous).'}));
// Partage : un fichier de profil, uniquement entre deux Wraith W60.
let shared = null, shareNote = '';
const file = el('input', {type: 'file', accept: '.txt', hidden: true});
file.onchange = async () => { const f = file.files[0]; if (f) { shared = {name: f.name, text: await f.text()}; shareNote = ''; draw(); } file.value = ''; };
const share = async (cmd, args) => {
  shareNote = 'En cours… ne débranche pas le clavier.'; draw();
  try { const r = await call(cmd, args); shareNote = cmd === 'profile_export' ? 'Fichier créé : ' + r : r; if (cmd === 'profile_import') { shared = null; await refresh(); panel(); load(); } }
  catch (e) { shareNote = 'Erreur : ' + e; }
  draw();
};
async function remove(path) {
  const id = 'del:' + (path || '*');
  if (armed !== id) { armed = id; return draw(); }
  armed = '';
  try { await call('backup_delete', {path}); note = 'Supprimé.'; } catch (e) { note = 'Erreur : ' + e; }
  load();
}
// Recherche : mène à la page du clavier, à la souris ou à la section de cette fenêtre.
const INDEX = [
  ['Actuation, rapid trigger', 'actionnement sensibilité zqsd', 'Actuation'], ['Éclairage', 'lumière couleur rgb effet luminosité', 'Éclairage'],
  ['Keymap', 'changer touches remap', 'Keymap'], ['Dead band', 'zone morte', 'Dead band'], ['Polling', 'hz fréquence', 'Polling'], ['SOCD', 'touches opposées', 'SOCD'],
  ['Verrouillages', 'windows alt tab f4 6 key', 'Autre'], ['Souris', 'dpi batterie déconnecter', 'mouse'],
  ['Thème, palette, disposition', 'apparence couleur azerty qwerty', '#Thème'], ['Animations et démarrage', 'lancement accueil', '#Animations'],
  ['Noms des profils', 'renommer', '#Noms'], ['Sauvegardes', 'restaurer supprimer', '#Sauvegarde'], ['Partager un profil', 'exporter importer ami', '#Partager'], ['Signaler un problème', 'bug', '#Signaler']
];
const flat = t => t.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');
const search = el('input', {type: 'search', placeholder: 'Rechercher un réglage', ariaLabel: 'Rechercher un réglage'});
const results = el('div', {className: 'opts'});
function jump(to) {
  search.value = ''; results.replaceChildren();
  if (to === '#Signaler') { view = 'report'; return draw(); }
  if (to[0] === '#') return [...box.querySelectorAll('h3')].find(h => h.textContent.startsWith(to.slice(1)))?.scrollIntoView();
  veil.hidden = true;
  const home = document.querySelector('#home'), back = !home.classList.contains('gone');
  if (to === 'mouse') { if (!back) dispatchEvent(new KeyboardEvent('keydown', {key: 'Escape'})); return home.querySelector('.hc[data-o="mouse"]').click(); }
  document.querySelector('#hm').classList.remove('on');
  if (back) home.querySelector('.hc[data-o="kb"]').click();
  page = to; nav(); panel();
}
search.oninput = () => {
  const q = flat(search.value.trim());
  results.replaceChildren(...(q ? INDEX.filter(([n, k]) => flat(n + ' ' + k).includes(q)).map(([n,, to]) => btn(n, false, () => jump(to))) : []));
};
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
  if (view === 'report') return box.replaceChildren(
    el('header', {}, el('h2', {textContent: 'Signaler un problème'}), btn('← Retour', false, () => { view = ''; draw(); })), report);
  box.replaceChildren(
    el('header', {}, el('h2', {textContent: 'Réglages'}), btn('Fermer', false, () => veil.hidden = true)),
    search, results,
    el('h3', {textContent: 'Noms des profils (gardés sur ce PC)'}),
    el('div', {className: 'opts'}, ...[1,2,3,4].map(p => {
      const i = el('input', {value: names()[p-1] || '', placeholder: 'Profil ' + p, maxLength: 16, ariaLabel: 'Nom du profil ' + p});
      i.onchange = () => { const n = names(); n[p-1] = i.value.trim(); localStorage.setItem('noms', JSON.stringify(n)); nav(); };
      return i;
    }), btn('Réinitialiser les noms', false, () => { localStorage.removeItem('noms'); nav(); draw(); })),
    ...window.CUSTOM(draw, () => jump('Actuation')),
    ...group('Thème', THEMES, 'theme', 'wootility'),
    ...group('Disposition', {'0': 'QWERTY', '1': 'AZERTY'}, 'az', '0'),
    ...group('Palette', Object.fromEntries(Object.keys(PAL).map(n => [n, n])), 'pal', 'Obsidian'),
    ...group('Animations', {'1': 'Activées', '0': 'Désactivées'}, 'anim', '1'),
    ...group('Au démarrage, ouvrir', {home: 'Accueil', kb: 'Clavier', mouse: 'Souris'}, 'start', 'home'),
    el('h3', {textContent: 'Signaler un problème'}), el('div', {className: 'opts'}, btn('Ouvrir le formulaire', false, () => { view = 'report'; draw(); })),
    el('h3', {textContent: 'Partager un profil (Wraith W60 uniquement)'}),
    el('p', {textContent: 'Fonctionne seulement entre deux claviers du même modèle. Seuls l’actionnement et le rapid trigger sont importés.'}),
    el('div', {className: 'opts'}, btn('Exporter le profil actif', false, () => share('profile_export')), btn('Choisir un fichier à importer', false, () => file.click()),
      ...(shared ? [btn('Appliquer ' + shared.name + ' sur le profil actif', true, () => share('profile_import', {text: shared.text}))] : [])),
    file, el('p', {textContent: shareNote}),
    el('h3', {textContent: 'Sauvegarde'}),
    el('div', {className: 'opts'}, btn('Sauvegarder le profil actif du clavier', false, async () => {
      note = 'Sauvegarde…'; draw();
      try { note = (await call('backup_now')) || 'Sauvegardé.'; } catch (e) { note = 'Erreur : ' + e; }
      load();
    })),
    el('p', {textContent: note}),
    ...saves.slice(0, 8).map(p => el('div', {className: 'opts save'}, btn((armed === p ? 'Confirmer : ' : 'Restaurer : ') + label(p), armed === p, () => restore(p)),
      btn(armed === 'del:' + p ? 'Confirmer la suppression' : 'Supprimer', armed === 'del:' + p, () => remove(p)))),
    ...(saves.length ? [el('div', {className: 'opts'}, btn(armed === 'del:*' ? 'Confirmer : tout supprimer (' + saves.length + ')' : 'Supprimer toutes les sauvegardes', armed === 'del:*', () => remove(null)))] : []),
    el('p', {textContent: 'Restauration possible sur les profils 2 à 4 : choisis d’abord le profil de la sauvegarde.'}));
  box.scrollTop = top;
}
gear.onclick = () => { view = ''; note = ''; armed = ''; copy.textContent = 'Copier le rapport'; draw(); veil.hidden = false; load(); detect(); };
veil.onclick = e => { if (e.target === veil) veil.hidden = true; };
addEventListener('keydown', e => { if (e.key === 'Escape') veil.hidden = true; });
const start = pref('start', 'home');
if (start !== 'home') document.querySelector(`#home .hc[data-o="${start}"]`)?.click();
})();
