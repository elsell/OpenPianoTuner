// Every fixed text, in the person's language. The core says which language that is and sends the texts of the screens and of this app.
import { ref, shallowRef } from 'vue';
import type { AppText, Named } from './generated/contract.ts';
import outside from './generated/words.json';

export type Texts = { language: string; rightToLeft: boolean; texts: Record<string, string> };
const now = shallowRef<Texts>();
export const language = ref(ofBrowser());

export function speak(t: Texts) {
  now.value = t;
  language.value = t.language;
  document.documentElement.lang = t.language;
  document.documentElement.dir = t.rightToLeft ? 'rtl' : 'ltr';
}
const text = (name: string) => now.value?.texts[name] ?? '';
export const named = (n: Named) => text(n.text);
/** One of the app's own texts, with what goes in the place of `{graph}`. */
export const said = (name: AppText, given: Record<string, string> = {}) => Object.entries(given).reduce((t, [k, v]) => t.replace(`{${k}}`, v), text(`app-${name}`));

/** The few texts that are needed also when the core isn't running. */
export const saidOutside = (name: keyof (typeof outside)['en']) => (outside as Record<string, (typeof outside)['en']>)[language.value]![name];
/** The core picks the language with more care. This is for before it has. */
function ofBrowser(): string {
  for (const asked of navigator.languages) {
    if (asked in outside) return asked;
    if (asked.split('-')[0]! in outside) return asked.split('-')[0]!;
  }
  return 'en';
}
