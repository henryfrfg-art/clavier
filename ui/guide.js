// Guide : intro en keycaps, puis visite guidée sur les vrais boutons. Premier lancement et bouton « ? ».
(() => {
const STEPS = [
  ['home', '#home .hc[data-o="mouse"]', 'Ta souris', 'Clique ici pour régler la souris.'],
  ['home', '#home .hc[data-o="kb"]', 'Ton clavier', 'Clique ici pour régler le clavier.'],
  ['kb', '#profiles', 'Tes profils', 'Quatre réglages différents. Fais tes essais sur le 3 ou le 4.'],
  ['kb', '#menu', 'Les réglages', 'Chaque changement s’applique au clic.'],
  ['home', '#gear', 'La roue crantée', 'Thèmes, sauvegardes, partage et signalement d’un problème.'],
  ['home', '#help', 'Revoir ce guide', 'Ce bouton relance la visite quand tu veux.']
];
const veil = el('div', {id: 'guide', hidden: true, role: 'dialog', ariaModal: 'true', ariaLabel: 'Guide'});
const help = el('button', {id: 'help', textContent: '?', title: 'Revoir le guide', ariaLabel: 'Revoir le guide'});
document.documentElement.append(help, veil);
let n = -1, timer = 0;
const home = () => document.querySelector('#home');
// Change d'écran sans rien écrire dans les appareils.
function view(v) {
  const onHome = !home().classList.contains('gone') && !document.querySelector('#hm.on');
  if (v === 'home' && !onHome) dispatchEvent(new KeyboardEvent('keydown', {key: 'Escape'}));
  if (v === 'kb' && onHome) home().querySelector('.hc[data-o="kb"]').click();
}
function close() { clearTimeout(timer); veil.hidden = true; localStorage.setItem('guide2', '1'); view('home'); }
function intro() {
  n = -1; veil.className = '';
  const caps = [...'CLAVIER'].map((k, i) => { const s = el('span', {textContent: k}); s.style.setProperty('--d', i * .18 + 's'); return s; });
  veil.replaceChildren(el('div', {className: 'intro'}, el('div', {className: 'caps'}, ...caps), el('p', {textContent: 'Ton clavier. Ta souris. Une seule appli.'}),
    el('div', {className: 'opts'}, btn('Passer', false, close), btn('Visite guidée', true, () => step(0)))));
  veil.hidden = false; timer = setTimeout(() => step(0), 4500);
}
function step(i) {
  clearTimeout(timer); n = i; view(STEPS[i][0]); veil.className = 'tour';
  veil.replaceChildren();
  timer = setTimeout(place, 450); // le temps que l'écran change
}
function place() {
  if (veil.hidden || n < 0) return;
  const [, sel, title, text] = STEPS[n], target = document.querySelector(sel), r = target?.getBoundingClientRect(), last = n === STEPS.length - 1;
  const bubble = el('div', {className: 'bubble'}, el('h2', {textContent: title}), el('p', {textContent: text}), el('small', {textContent: (n + 1) + ' / ' + STEPS.length}),
    el('div', {className: 'opts'}, btn('Passer', false, close), ...(n ? [btn('Précédent', false, () => step(n - 1))] : []), btn(last ? 'Terminer' : 'Suivant', true, () => last ? close() : step(n + 1))));
  const spot = el('div', {className: 'spot'});
  veil.replaceChildren(spot, bubble);
  if (!r || !r.width) { spot.style.cssText = 'left:50%;top:50%;width:0;height:0'; bubble.style.cssText = 'left:24px;top:24px'; return; }
  Object.assign(spot.style, {left: r.left - 6 + 'px', top: r.top - 6 + 'px', width: r.width + 12 + 'px', height: r.height + 12 + 'px'});
  const w = bubble.offsetWidth, h = bubble.offsetHeight, fit = (v, max) => Math.max(12, Math.min(v, max - 12)) + 'px';
  // Sous la cible, sinon au-dessus, sinon à côté.
  let x = r.left + r.width / 2 - w / 2, y = r.bottom + 18;
  if (y + h > innerHeight) y = r.top - h - 18;
  if (y < 12) { y = r.top; x = r.right + w + 30 < innerWidth ? r.right + 18 : r.left - w - 18; }
  bubble.style.left = fit(x, innerWidth - w); bubble.style.top = fit(y, innerHeight - h);
}
help.onclick = intro;
addEventListener('resize', place);
addEventListener('keydown', e => { if (e.key === 'Escape' && !veil.hidden && e.isTrusted) close(); });
if (!localStorage.getItem('guide2')) setTimeout(intro, 1200);
})();
