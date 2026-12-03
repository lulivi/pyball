// The text of each error code the core answers with (`ErrorOut` in openapi.json), in the
// club's language; `params` are the values the core sends along.

import { has, t } from './i18n.js';

// The text of `code`, or an unexpected-error text naming it when the messages lack it.
export function errorText(code, params = {}) {
    if (code === 'invalid_field') return invalidField(params);
    const key = `error.${code}`;
    if (!has(key)) return t('error.unexpected', { code });
    const { names, sizes } = params;
    return t(key, { ...params, names: names?.join(', '), sizes: sizes?.join(' vs ') });
}

function invalidField({ loc = [], type }) {
    const field = loc.slice(1).join('.') || 'request';
    return t(`error.invalid_field.${type === 'missing' ? 'missing' : 'invalid'}`, { field });
}
