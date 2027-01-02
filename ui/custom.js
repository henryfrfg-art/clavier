// Mon thème : réglages simples (roue crantée) et mode édition avancé. S'ajoute au thème choisi.
(() => {
const root = document.documentElement, panelEl = document.querySelector('#panel');
const DEF = {on: false, nav: 'left', kbd: 'top', size: 100, socd: false, order: {}, wide: {}};
let c = {...DEF}; try { c = {...DEF, ...JSON.parse(localStorage.getItem('custom'))}; } catch {}
let edit = false, busy = false, drag = null;
const save = () => { localStorage.setItem('custom', JSON.stringify(c)); apply(); };
const key = card => (card.querySelector('h3')?.firstChild?.textContent || '').replace(/[0-9]+/g, '').trim();
const cards = () => [...panelEl.children];
function apply() {
  if (c.on) { root.dataset.cnav = c.nav; root.dataset.ckbd = c.kbd; root.style.setProperty('--kz', c.size / 100); }
  else { delete root.dataset.cnav; delete root.dataset.ckbd; root.style.removeProperty('--kz'); }
  root.classList.toggle('editing', edit);
  for (const b of document.querySelectorAll('#menu button')) if (b.textContent.trim() === 'SOCD') b.hidden = c.on && c.socd && page !== 'SOCD';
  const order = c.order[page] || [];
  cards().forEach((card, i) => {
    const at = order.indexOf(key(card)), wide = c.on && c.wide[page + '/' + key(card)];
    card.style.order = c.on && at >= 0 ? at : c.on ? 50 + i : '';
    card.style.flexBasis = wide ? '100%' : ''; card.style.gridColumn = wide ? '1 / -1' : '';
    let w = card.querySelector(':scope > .wide');
    if (edit && !w) {
      w = el('button', {className: 'wide', textContent: '↔ Largeur'});
      w.onclick = () => { const k = page + '/' + key(card); c.wide[k] = !c.wide[k]; save(); };
      card.append(w);
    } else if (!edit) w?.remove();
  });
  merge();
}
// SOCD affiché sous l'actionnement, avec les mêmes contrôles que sa page.
async function merge() {
  if (!(c.on && c.socd && page === 'Actuation') || busy || panelEl.querySelector('.merged') || !panelEl.children.length) return;
  busy = true;
  try { await EXTRA.SOCD((...list) => { if (page === 'Actuation') { list.forEach(x => x.classList.add('merged')); panelEl.append(...list); } }); } catch {}
  busy = false;
}
new MutationObserver(() => apply()).observe(panelEl, {childList: true});
// Déplacement à la souris par le titre d'une carte.
panelEl.addEventListener('pointerdown', e => { if (edit && e.target.closest('h3')) { drag = cards().find(x => x.contains(e.target)); drag?.classList.add('drag'); } });
addEventListener('pointerup', e => {
  if (!drag) return;
  const target = cards().find(x => x.contains(document.elementFromPoint(e.clientX, e.clientY)));
  drag.classList.remove('drag');
  if (target && target !== drag) {
    const list = cards().sort((a, b) => (+a.style.order || 0) - (+b.style.order || 0)), from = list.indexOf(drag), to = list.indexOf(target);
    list.splice(from, 1); list.splice(to, 0, drag);
    c.order[page] = list.map(key); save();
  }
  drag = null;
});
const size = () => {
  const r = el('input', {type: 'range', min: 60, max: 120, step: 5, value: c.size, ariaLabel: 'Taille du clavier'});
  r.oninput = () => { c.size = +r.value; save(); };
  return el('label', {textContent: 'Taille du clavier '}, r);
};
const reset = () => { c = {...DEF, on: c.on, order: {}, wide: {}}; save(); };
function toolbar() {
  document.querySelector('#editbar')?.remove();
  if (!edit) return;
  root.append(el('div', {id: 'editbar'}, el('span', {textContent: 'Glisse une carte par son titre'}), size(),
    btn('Clavier haut / bas', false, () => { c.kbd = c.kbd === 'top' ? 'bottom' : 'top'; save(); }),
    btn('Réinitialiser', false, () => { reset(); toolbar(); }),
    btn('Terminé', true, () => { edit = false; toolbar(); apply(); })));
}
// Section affichée dans la roue crantée.
window.CUSTOM = (redraw, openEditor) => {
  const row = (label, prop, values) => el('div', {className: 'opts crow'}, el('span', {textContent: label}),
    ...values.map(([v, n]) => btn(n, c[prop] === v, () => { c[prop] = v; save(); nav(); panel(); redraw(); })));
  return [el('h3', {textContent: 'Mon thème'}), row('Personnalisation', 'on', [[false, 'Désactivée'], [true, 'Activée']]),
    ...(c.on ? [row('Menu', 'nav', [['left', 'À gauche'], ['top', 'En haut']]), row('Clavier', 'kbd', [['top', 'Au-dessus'], ['bottom', 'En dessous']]),
      row('SOCD', 'socd', [[false, 'Son onglet'], [true, 'Dans Actuation']]), size(),
      el('div', {className: 'opts'}, btn('Mode édition avancé', false, () => { edit = true; openEditor(); toolbar(); apply(); }), btn('Réinitialiser mon thème', false, () => { reset(); nav(); panel(); redraw(); }))] : [])];
};
addEventListener('keydown', e => { if (e.key === 'Escape' && edit) { edit = false; toolbar(); apply(); } });
apply();
})();
