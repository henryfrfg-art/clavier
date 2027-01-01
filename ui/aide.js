// Un « ? » à côté de chaque réglage : l'explication s'ouvre au survol.
(() => {
const HELP = [
  [/^Sélection/, 'Les touches que tes réglages vont modifier.'],
  [/^Actuation/, 'Profondeur à partir de laquelle la touche s’active. Petit = plus rapide.'],
  [/^Rapid trigger/i, 'La touche se relâche et se réactive dès qu’elle change de sens.'],
  [/^SOCD|^Paire/, 'Décide quoi faire quand deux touches opposées sont enfoncées. Certains jeux l’interdisent.'],
  [/dead ?band|^Zone morte/i, 'Petite zone ignorée en haut et en bas de la course.'],
  [/^Polling/i, 'Nombre d’informations envoyées au PC par seconde.'],
  [/^Touche choisie/, 'Change ce que fait la touche sur laquelle tu as cliqué.'],
  [/^Effet/, 'Animation des lumières du clavier.'],
  [/^Verrouillages/, 'Bloque des raccourcis pour ne pas quitter ton jeu par erreur.'],
  [/^Saisie/, 'N-Key : toutes les touches enfoncées en même temps sont reconnues. 6-Key : 6 au maximum (plus Ctrl, Maj, Alt, Win), utile pour de vieux PC ou le BIOS. Garde N-Key.'],
  [/DPI|^Vitesse/i, 'Sensibilité de la souris : plus grand = le curseur va plus loin.'],
  [/LOD|lift|décollement/i, 'Hauteur à laquelle la souris cesse de suivre quand tu la soulèves.'],
  [/debounce|anti-rebond/i, 'Délai qui évite les doubles clics involontaires.'],
  [/veille|sleep/i, 'Temps sans bouger avant que la souris s’endorme.']
];
const add = () => document.querySelectorAll('#panel h3, #hm h3, #hm h4').forEach(h => {
  if (h.querySelector('.q')) return;
  const found = HELP.find(([r]) => r.test(h.textContent));
  if (!found) return;
  const q = el('span', {className: 'q', tabIndex: 0, textContent: '?', ariaLabel: found[1]});
  q.dataset.tip = found[1]; h.append(q);
});
for (const id of ['#panel', '#hm']) { const n = document.querySelector(id); if (n) new MutationObserver(add).observe(n, {childList: true, subtree: true}); }
add();
})();
