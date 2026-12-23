// Dates written the club's way: the strftime codes of its display_date_format, day and
// month names in its locale's language, so a copied callup header pastes back.

import { get } from './api.js';
import { hasMessages, loadMessages } from './i18n.js';
import { loadPersisted } from './store.js';

const SETTINGS_KEY = 'pyball-settings';
const DEFAULT_SETTINGS = { display_date_format: '%Y-%m-%d %H:%M', locale: 'C', languages: ['en'] };

let settings = loadPersisted(SETTINGS_KEY) || DEFAULT_SETTINGS;

// Settles once the first loadSettings ends, whether or not it could load anything.
let firstLoaded;
const firstLoad = new Promise(resolve => { firstLoaded = resolve; });

// Resolves once a page can be drawn: at once with kept messages, else after the first load.
export function ready() {
    return hasMessages() ? Promise.resolve() : firstLoad;
}

// Fetch the club's settings from `path` and the messages of its locale, kept for offline
// use; never rejects, keeping the last ones.
export async function loadSettings(path = '/api/settings') {
    try {
        settings = await get(path);
        localStorage.setItem(SETTINGS_KEY, JSON.stringify(settings));
        await loadMessages(settings);
    } catch { /* offline or refused: keep the kept or default settings */ }
    firstLoaded();
}

// The club's settings: the last loaded, the kept ones, or the defaults.
export function clubSettings() {
    return settings;
}

// The `YYYY-MM-DDTHH:MM` date `iso` in the club's format, its first letter in upper case,
// or '' for none. It writes the codes a pasted callup reads, `%d %m %Y %y %H %M %A %a %B
// %b` (a `-` drops a number's padding) and `%%`; any other code is left as written.
export function formatDate(iso, { display_date_format, locale } = settings) {
    if (!iso) return '';
    const date = new Date(iso);
    if (isNaN(date.getTime())) return '';
    const text = display_date_format.replace(/%(-?)(.)/g, (code, unpadded, directive) => {
        if (directive === '%' && !unpadded) return '%';
        const write = _directive(date, directive, _language(locale));
        if (write === undefined) return code;
        const padded = typeof write === 'number' && !unpadded;
        return padded ? String(write).padStart(2, '0') : String(write);
    });
    return text.charAt(0).toUpperCase() + text.slice(1);
}

// What `directive` writes of `date`: a number padded unless flagged, or a text.
function _directive(date, directive, language) {
    const name = options => new Intl.DateTimeFormat(language, options).format(date);
    switch (directive) {
        case 'd': return date.getDate();
        case 'm': return date.getMonth() + 1;
        case 'Y': return String(date.getFullYear());
        case 'y': return String(date.getFullYear() % 100).padStart(2, '0');
        case 'H': return date.getHours();
        case 'M': return date.getMinutes();
        case 'A': return name({ weekday: 'long' });
        case 'B': return name({ month: 'long' });
        // Three letters, as the core reads them: Intl's own may differ ("sept").
        case 'a': return name({ weekday: 'long' }).slice(0, 3);
        case 'b': return name({ month: 'long' }).slice(0, 3);
        default: return undefined;
    }
}

// The language of the club's day and month names, as the core reads them: `es` or `en`.
export function language() {
    return _language(settings.locale);
}

// The language of `locale`'s names, as the core reads them: Spanish for `es`, else English.
function _language(locale) {
    return locale.toLowerCase().startsWith('es') ? 'es' : 'en';
}
