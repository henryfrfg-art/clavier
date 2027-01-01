// Une courte explication sous le titre de chaque réglage.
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
  [/^Saisie/, '6 Key limite le nombre de touches reconnues en même temps. À laisser éteint en général.'],
  [/DPI|^Vitesse/i, 'Sensibilité de la souris : plus grand = le curseur va plus loin.'],
  [/LOD|lift|décollement/i, 'Hauteur à laquelle la souris cesse de suivre quand tu la soulèves.'],
  [/debounce|anti-rebond/i, 'Délai qui évite les doubles clics involontaires.'],
  [/veille|sleep/i, 'Temps sans bouger avant que la souris s’endorme.']
];
const add = () => document.querySelectorAll('#panel h3, #hm h3, #hm h4').forEach(h => {
  if (h.nextElementSibling?.classList.contains('hint')) return;
  const found = HELP.find(([r]) => r.test(h.textContent));
  if (found) h.after(el('p', {className: 'hint', textContent: found[1]}));
});
for (const id of ['#panel', '#hm']) { const n = document.querySelector(id); if (n) new MutationObserver(add).observe(n, {childList: true, subtree: true}); }
add();
})();
