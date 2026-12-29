// Langue de l'interface. Les textes et leurs traductions sont dans locales.ts.
import { APP, TAGS, detect, translate, type Lang } from './locales';

export const L = $state({ pref: (JSON.parse(localStorage.getItem('ac') ?? '{}').lang ?? 'auto') as 'auto' | Lang });
export const lang = (): Lang => (L.pref === 'auto' ? detect(navigator.language) : L.pref);
export const localeTag = () => TAGS[lang()];
// « 0 action » en français et en portugais, « 0 actions » ailleurs.
export const many = (n: number) => new Intl.PluralRules(lang()).select(n) !== 'one';
export const tr = (fr: string, ...a: (string | number)[]) => translate(APP, lang(), fr, a);

// Le menu de l'icône est une autre fenêtre : elle suit le choix fait dans la principale.
addEventListener('storage', (e) => { if (e.key === 'ac' && e.newValue) L.pref = JSON.parse(e.newValue).lang ?? 'auto'; });
