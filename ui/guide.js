// Guide : montré au premier lancement, puis avec le bouton « ? ».
(() => {
const SLIDES = [
  ['Bienvenue dans Clavier', 'Une seule appli pour régler ton clavier et ta souris gaming.', ['Clavier', 'Souris']],
  ['Connecte tes appareils', 'Branche-les, puis clique sur leur carte à l’accueil.', ['Brancher', '→', 'Cliquer']],
  ['Réglages au clic', 'Chaque changement s’applique tout de suite. Essaie d’abord sur le profil 3 ou 4.', ['1', '2', '3', '4']],
  ['La roue crantée', 'Thèmes, sauvegardes, partage de profil et signalement d’un problème.', ['⚙']]
];
const veil = el('div', {id: 'guide', hidden: true}), box = el('div', {role: 'dialog', ariaModal: 'true', ariaLabel: 'Guide'});
const help = el('button', {id: 'help', textContent: '?', title: 'Revoir le guide', ariaLabel: 'Revoir le guide'});
veil.append(box); document.documentElement.append(help, veil);
let n = 0;
const close = () => { veil.hidden = true; localStorage.setItem('guide', '1'); };
function show() {
  const [title, text, keys] = SLIDES[n], last = n === SLIDES.length - 1;
  box.replaceChildren(
    el('div', {className: 'demo'}, ...keys.map((k, i) => { const s = el('span', {textContent: k}); s.style.animationDelay = i * .25 + 's'; return s; })),
    el('h2', {textContent: title}), el('p', {textContent: text}), el('small', {textContent: (n + 1) + ' / ' + SLIDES.length}),
    el('div', {className: 'opts'}, btn('Passer', false, close), ...(n ? [btn('Précédent', false, () => { n--; show(); })] : []), btn(last ? 'Commencer' : 'Suivant', true, () => { if (last) close(); else { n++; show(); } })));
}
const open = () => { n = 0; show(); veil.hidden = false; };
help.onclick = open;
addEventListener('keydown', e => { if (e.key === 'Escape' && !veil.hidden) close(); });
if (!localStorage.getItem('guide')) setTimeout(open, 1200);
})();
