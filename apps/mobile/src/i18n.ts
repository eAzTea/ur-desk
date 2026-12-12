import { createI18n, resolveLanguage } from '@ur-desk/ui';
import de from './locales/de.json';
import en from './locales/en.json';

const dicts = { de, en };
export const i18n = createI18n(dicts, resolveLanguage('auto', Object.keys(dicts)));
