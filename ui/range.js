// Thème Wraith : Actuation regroupe Course, Dead band et Polling en onglets.
(() => {
const TABS = [['Actuation', 'Course'], ['Dead band', 'Dead band'], ['Polling', 'Polling rate']];
const ORDER = ['Keymap', 'Éclairage', 'Actuation', 'SOCD', 'Autre'];
const panelEl = document.querySelector('#panel'), menu = document.querySelector('#menu');
function tidy() {
  const wraith = document.body.dataset.theme === 'wraith', inside = TABS.some(t => t[0] === page);
  for (const b of menu.querySelectorAll('button')) {
    const name = b.textContent.trim();
    if (name === 'Dead band' || name === 'Polling') b.hidden = wraith;
    b.style.order = wraith ? ORDER.indexOf(name) : '';
    if (wraith && name === 'Actuation') b.classList.toggle('on', inside);
  }
  document.querySelector('#tabs')?.remove();
  if (wraith && inside) panelEl.before(el('div', {id: 'tabs'}, ...TABS.map(([p, n]) => btn(n, p === page, () => { page = p; nav(); panel(); }))));
}
for (const n of [panelEl, menu]) new MutationObserver(tidy).observe(n, {childList: true});
new MutationObserver(tidy).observe(document.body, {attributes: true, attributeFilter: ['data-theme']});
tidy();
})();
