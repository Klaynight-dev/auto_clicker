// Langue du site : celle choisie, sinon celle du navigateur. En changer recharge la page.
import { LANGS, TAGS, detect, translate, type Lang } from '../src/locales';
import { SITE } from './locales';

const saved = localStorage.getItem('lang') as Lang;
export const lang: Lang = LANGS.includes(saved) ? saved : detect(navigator.language);
export const tag = TAGS[lang];
export const tr = (fr: string, ...a: (string | number)[]) => translate(SITE, lang, fr, a);
export function setLang(v: string) {
  localStorage.setItem('lang', v);
  location.reload();
}
