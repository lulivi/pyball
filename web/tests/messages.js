// Load the real `web/lang` messages of `locale` into the page modules, for tests that
// render text without starting a page.

import { readFileSync } from 'node:fs';

import { vi } from 'vitest';

import { loadMessages } from '../js/i18n.js';

export async function useMessages(locale = 'es') {
    vi.stubGlobal('fetch', async path => new Response(readFileSync(`.${path}`, 'utf8')));
    await loadMessages({ locale, languages: ['en', 'es'] });
    vi.unstubAllGlobals();
}
