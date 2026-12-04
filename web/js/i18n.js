// The pages' messages, from `web/lang/<locale>.json` following the club's locale: its
// file over its language's over English's, key by key, kept for offline use.

import { loadPersisted } from './store.js';

const MESSAGES_KEY = 'pyball-messages';
const DEFAULT_LANGUAGE = 'en';

let messages = loadPersisted(MESSAGES_KEY) || {};

// The message `key` with each `{name}` replaced by `params.name`; the key itself when
// there is none.
export function t(key, params = {}) {
    return (messages[key] ?? key).replace(/\{(\w+)\}/g, (hole, name) => params[name] ?? hole);
}

// Write the messages into the markup of `root`: each `data-i18n="key"` element's text.
export function translatePage(root = document) {
    root.querySelectorAll('[data-i18n]').forEach(el => {
        if (has(el.dataset.i18n)) el.textContent = t(el.dataset.i18n);
    });
}

// Whether any messages are loaded or kept.
export function hasMessages() {
    return Object.keys(messages).length > 0;
}

// Whether there is a message for `key`.
export function has(key) {
    return key in messages;
}

// Load the messages of the club's `settings.locale` from the `settings.languages` that have
// a file, warning once when its own has none; never rejects, keeping the last messages.
export async function loadMessages({ locale, languages }) {
    const exact = locale.replace(/[.@].*$/, '');
    const language = exact.split('_')[0];
    const chain = [DEFAULT_LANGUAGE, language, exact].filter((name, at, all) =>
        languages.includes(name) && all.indexOf(name) === at);
    if (!languages.includes(exact) && !['C', 'POSIX'].includes(exact)) {
        const used = chain.at(-1) ?? DEFAULT_LANGUAGE;
        console.warn(`no messages for ${exact}, using ${used}; available: ` +
            `${languages.join(', ')}. Open a PR to add lang/${exact}.json or put it in ` +
            "the club's data/lang/web/");
    }
    try {
        const files = await Promise.all(chain.map(async name => {
            const response = await fetch(`/lang/${name}.json`);
            if (!response.ok) throw new Error(name);
            return response.json();
        }));
        messages = Object.assign({}, ...files);
        localStorage.setItem(MESSAGES_KEY, JSON.stringify(messages));
        translatePage();
        document.documentElement.lang = chain.at(-1).replace('_', '-');
    } catch { /* offline or refused: keep the kept messages */ }
}
