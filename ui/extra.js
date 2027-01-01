// Pages Keymap, Dead band, Polling et SOCD.
let tags = {};
const write2 = (cmd, args) => run('Écriture…', () => call(cmd, args)).then(() => { const msg = $('status').textContent; return panel().then(() => say(msg)); });
const select = (label, targets, value, onchange) => {
  const s = el('select', {ariaLabel:label}, ...targets.map(([v,n]) => el('option', {value:v, textContent:n, selected:v === value})));
  s.onchange = () => onchange(+s.value); return s;
};
const EXTRA = {
  async Keymap(show) {
    const s = await call('remap_get'), name = c => s.targets.find(t => t[0] === c)?.[1] || 'Inconnu (0x'+c.toString(16).toUpperCase()+')';
    const bytes = i => (s.raw?.[i] || []).map(v => v.toString(16).padStart(2,'0').toUpperCase()).join(' ');
    const where = i => i === '5-12' ? 'Fn' : 'Ligne ' + i.split('-')[0] + ', colonne ' + i.split('-')[1];
    const odd = Object.keys(s.map).filter(i => s.map[i] && !s.targets.some(t => t[0] === s.map[i]));
    tags = Object.fromEntries(Object.entries(s.map).filter(([,c]) => c).map(([i,c]) => [i, '→ '+name(c)])); keyboard();
    const set = (ids, code) => write2('remap_set', {profile: s.profile, ids, code});
    show(card('Touche choisie', el('p',{textContent: sel.size ? 'Choisis la nouvelle fonction.' : 'Clique sur une touche du clavier.'}),
        ...(sel.size ? [select('Nouvelle fonction', [[0,'Par défaut'], ...s.targets], s.map[[...sel][0]], c => set([...sel], c))] : [])),
      card('Réinitialisation', reset('Réinitialiser la keymap', () => set(Object.keys(tags).filter(i => i !== '5-12'), 0))), // Fn n'est jamais réécrite
      card('Diagnostic (profil ' + s.profile + ')', el('p', {textContent: 'Fn : ' + bytes('5-12')}), ...odd.map(i => el('p', {textContent: where(i) + ' : fonction inconnue, octets ' + bytes(i)}))));
  },
  async 'Dead band'(show) {
    const s = await call('band_get'), mm = v => (v*.02).toFixed(2);
    tags = Object.fromEntries(Object.entries(s.map).map(([i,v]) => [i, mm(v[0])+' | '+mm(v[1])])); keyboard();
    const set = (ids, make) => write2('band_set', {profile: s.profile, changes: ids.map(i => [i, s.map[i], make(s.map[i])])});
    const first = s.map[[...sel][0]];
    const slider = (title, n) => { const out = el('b', {textContent: mm(first[n])+' mm'}), r = el('input', {type:'range', min:0, max:50, value:first[n], ariaLabel:title, oninput: () => out.textContent = mm(r.value)+' mm', onchange: () => set([...sel], old => n ? [old[0], +r.value] : [+r.value, old[1]])}); return card(title, r, out); };
    show(card(`Sélection : ${sel.size} touche(s)`, btn('Tout', sel.size === Object.keys(s.map).length, () => { sel = new Set(sel.size === Object.keys(s.map).length ? [] : Object.keys(s.map)); panel(); })),
      ...(first ? [slider('Zone morte haute', 0), slider('Zone morte basse', 1)] : [card('Réglage', el('p',{textContent:'Clique sur des touches.'}))]),
      card('Réinitialisation', reset('Réinitialiser le dead band (0 mm)', () => set(Object.keys(s.map), () => [0,0]))));
  },
  async Polling(show) {
    const hz = await call('poll_get');
    show(card('Polling rate (le clavier se reconnecte)', ...[1000,2000,4000,8000].map(v => btn(v+' Hz', v === hz, () => write2('poll_set', {hz: v})))));
  },
  async SOCD(show) {
    const s = await call('socd_get');
    const save = () => write2('socd_set', {profile: s.profile, on: s.on, pairs: s.pairs});
    const toggle = el('button', {className:'switch', role:'switch', ariaChecked:String(s.on), onclick: () => { s.on = !s.on; save(); }}, el('span',{textContent:'Activer le SOCD'}), el('i'));
    const models = [[0,'Modèle 1 : la première est interrompue'],[1,'Modèle 2 : la touche 1 interrompt la 2'],[2,'Modèle 3 : la touche 2 interrompt la 1'],[3,'Modèle 4 : la seconde est ignorée']];
    show(card('SOCD', toggle, btn('Créer une paire A / D', false, () => { if (s.pairs.length < 20) { s.pairs.push([0,4,7]); save(); } })),
      ...s.pairs.map((p, i) => card('Paire '+(i+1), ...[1,2].map(n => select('Touche '+n, s.targets, p[n], v => { p[n] = v; save(); })), select('Modèle', models, p[0], v => { p[0] = v; save(); }), btn('Supprimer', false, () => { s.pairs.splice(i,1); save(); }))),
      card('Réinitialisation', reset('Réinitialiser le SOCD', () => { s.on = false; s.pairs = []; save(); })));
  }
};
