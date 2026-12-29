// Vérification rapide : `bun run check`.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { APP, detect, translate, type Dict } from './locales.ts';
import { SITE } from '../site/locales.ts';
import { BLANK, newMacro } from './macros.ts';
import { addBg, bgState, BG_MAX, DEFAULTS, freeName, parseImport, settingsKey, withDefaults } from './settings.ts';

// Comparaison : anciennes clés absentes, ordre des clés, champs facultatifs.
const m = newMacro('A', 'F2', [{ ...BLANK.wait }]);
const { durationMs, startDelayMs, emergencyStop, ...old } = DEFAULTS;
assert.equal(settingsKey(old, [m]), settingsKey(DEFAULTS, [{ ...m, hold: false }]));
assert.notEqual(settingsKey(DEFAULTS, [m]), settingsKey({ ...DEFAULTS, millis: 40 }, [m]));
assert.notEqual(settingsKey(DEFAULTS, [m]), settingsKey(DEFAULTS, [{ ...m, steps: [] }]));
assert.notEqual(withDefaults(DEFAULTS).apps, DEFAULTS.apps);

// Import : un export de l'appli passe (tous les types d'action), sans touche ni sécurité désactivée.
const all = newMacro('Tout', 'F5', structuredClone(Object.values(BLANK)) as any);
const file = (x: object) => JSON.stringify({ autoClicker: 1, ...x });
const got = parseImport(file({ macros: [all], profiles: [{ name: 'Jeu', cfg: { ...old, emergencyStop: false }, macros: [all], apps: ['Game.EXE'] }] }));
assert.equal(got.macros[0].key, '');
assert.notEqual(got.macros[0].id, all.id);
assert.deepEqual(got.macros[0].steps, all.steps);
assert.equal(got.profiles[0].macros[0].key, '');
assert.equal(got.profiles[0].cfg.emergencyStop, true);
assert.deepEqual(got.profiles[0].apps, ['game.exe']);

// Tout le reste est refusé.
const bad = (steps: unknown[]) => file({ macros: [{ ...all, steps }] });
for (const text of [
  '[]', '{}', file({}), JSON.stringify({ macros: [all] }),
  file({ macros: [all], hk: { clic: 'F1' } }),
  bad([{ type: 'shell', cmd: 'calc' }]), bad([{ type: 'constructor' }]), bad([{ type: '__proto__' }]), bad([null]),
  bad([{ type: 'launch', path: 1 }]), bad([{ type: 'launch', path: 'a', extra: true }]), bad([{ type: 'wait', ms: -1 }]),
  bad([{ type: 'click', x: 1.5, y: 0, button: 'left' }]), bad([{ ...BLANK.waitcolor, color: 'red' }]), bad([{ ...BLANK.scroll, dy: 1000 }]),
  file({ profiles: [{ name: ' ', cfg: {}, macros: [] }] }), file({ profiles: [{ name: 'x', cfg: { steps: [] }, macros: [] }] }),
]) assert.throws(() => parseImport(text), undefined, text);

assert.equal(freeName('Jeu', ['Jeu', 'Jeu (2)']), 'Jeu (3)');
// Images de fond : l'ancienne data URL est reprise, « Aucun » garde l'image, l'historique est borné.
const url = 'data:image/png;base64,AA';
assert.deepEqual(bgState({ bg: url }), { bg: url, bgOn: true, bgHistory: [url], slide: false, slideSec: 60 });
assert.deepEqual(bgState({}).bgHistory, []);
assert.equal(bgState({ bg: 'a', bgOn: false }).bgOn, false);
const full = Array.from({ length: BG_MAX }, (_, i) => `${i}`);
assert.deepEqual(addBg(full, '3'), { history: full, dropped: [] });
assert.deepEqual(addBg(full, 'new').dropped, [`${BG_MAX - 1}`]);
assert.equal(addBg(full, 'new').history[0], 'new');
console.log('settings: ok');

// Traductions : quatre par texte, avec les mêmes {0} ; chaque texte écrit dans un tr('…') en a une.
const holes = (s: string) => (s.match(/\{\d\}/g) ?? []).sort().join();
function checkDict(dict: Dict) {
  for (const [key, row] of Object.entries(dict)) {
    assert.equal(row.length, 4, key);
    for (const t of row) assert.ok(t && holes(t) === holes(key), `${key} → ${t}`);
  }
}
for (const [dir, dict] of [['src', APP], ['site', SITE]] as const) {
  checkDict(dict);
  for (const f of readdirSync(dir).filter((f) => /\.(svelte|ts)$/.test(f) && !f.includes('check'))) {
    for (const [, q, key] of readFileSync(`${dir}/${f}`, 'utf8').matchAll(/\btr\((['"])((?:(?!\1).)+)\1/g)) assert.ok(dict[key], `${dir}/${f} : ${q}${key}${q} sans traduction`);
  }
}
assert.deepEqual(['fr-CA', 'es-MX', 'de-AT', 'pt-PT', 'it-IT'].map(detect), ['fr', 'es', 'de', 'pt-BR', 'en']);
assert.equal(translate(APP, 'de', 'Touche {0}', ['F1']), 'Taste F1');
assert.equal(translate(APP, 'fr', 'Touche {0}', ['F1']), 'Touche F1');
console.log('i18n: ok');
