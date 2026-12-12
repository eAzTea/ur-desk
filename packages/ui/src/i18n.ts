import { useSyncExternalStore } from 'react';

export type Dict = Record<string, string>;
export type Params = Record<string, string | number>;

export interface I18n {
  readonly languages: readonly string[];
  language(): string;
  setLanguage(lang: string): void;
  t(key: string, params?: Params): string;
  subscribe(cb: () => void): () => void;
}

/** Picks `de` or `en` from a setting or the browser/OS language; German speakers get German. */
export function resolveLanguage(setting: string | undefined, available: readonly string[], fallback = 'en'): string {
  const pick = (code: string) => available.find((l) => code.toLowerCase().startsWith(l));
  if (setting && setting !== 'auto') {
    const m = pick(setting);
    if (m) return m;
  }
  for (const code of typeof navigator === 'undefined' ? [] : (navigator.languages ?? [navigator.language])) {
    const m = pick(code);
    if (m) return m;
  }
  return fallback;
}

export function createI18n(dicts: Record<string, Dict>, initial: string, fallback = 'en'): I18n {
  let current = dicts[initial] ? initial : fallback;
  const listeners = new Set<() => void>();
  const format = (s: string, params?: Params) =>
    params ? s.replace(/\{(\w+)\}/g, (m, k: string) => (k in params ? String(params[k]) : m)) : s;
  return {
    languages: Object.keys(dicts),
    language: () => current,
    setLanguage(lang) {
      if (dicts[lang] && lang !== current) {
        current = lang;
        listeners.forEach((l) => l());
      }
    },
    t(key, params) {
      return format(dicts[current]?.[key] ?? dicts[fallback]?.[key] ?? key, params);
    },
    subscribe(cb) {
      listeners.add(cb);
      return () => listeners.delete(cb);
    },
  };
}

/** Re-renders when the language changes and returns a stable-per-language `t`. */
export function useT(i18n: I18n): I18n['t'] {
  useSyncExternalStore(i18n.subscribe, i18n.language);
  return i18n.t;
}
