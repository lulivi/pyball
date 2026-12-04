import { readFileSync, readdirSync } from 'node:fs';

import { afterEach, describe, expect, it, vi } from 'vitest';

import { loadMessages, t } from '../js/i18n.js';

const FILES = { en: { hi: 'Hi {name}', only_en: 'English' }, es: { hi: 'Hola {name}' },
    es_ES: { bye: 'Adiós' } };

function serve() {
    vi.stubGlobal('fetch', vi.fn(async path => {
        const file = FILES[path.slice('/lang/'.length, -'.json'.length)];
        return new Response(JSON.stringify(file), { status: file ? 200 : 404 });
    }));
}

afterEach(() => {
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
    localStorage.clear();
});

describe('loadMessages', () => {
    it('layers the locale over its language over English, key by key', async () => {
        serve();
        await loadMessages({ locale: 'es_ES.UTF-8', languages: ['en', 'es', 'es_ES'] });
        expect([t('hi', { name: 'Ana' }), t('only_en'), t('bye')])
            .toEqual(['Hola Ana', 'English', 'Adiós']);
    });

    it('warns once when the exact locale has no file, naming what it used', async () => {
        serve();
        const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
        await loadMessages({ locale: 'es_AR.UTF-8', languages: ['en', 'es', 'es_ES'] });
        expect(warn).toHaveBeenCalledOnce();
        expect(warn.mock.calls[0][0]).toBe('no messages for es_AR, using es; available: ' +
            "en, es, es_ES. Open a PR to add lang/es_AR.json or put it in the club's data/lang/web/");
        expect(t('hi', { name: 'Ana' })).toBe('Hola Ana');
    });

    it('uses English without a warning for the C locale', async () => {
        serve();
        const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
        await loadMessages({ locale: 'C.UTF-8', languages: ['en', 'es'] });
        expect(warn).not.toHaveBeenCalled();
        expect(t('hi', { name: 'Ana' })).toBe('Hi Ana');
    });

    it('keeps the last messages when the files cannot be fetched', async () => {
        serve();
        await loadMessages({ locale: 'es', languages: ['en', 'es'] });
        vi.stubGlobal('fetch', vi.fn(async () => { throw new Error('offline'); }));
        await loadMessages({ locale: 'en', languages: ['en', 'es'] });
        expect(t('hi', { name: 'Ana' })).toBe('Hola Ana');
    });
});

describe('web/lang', () => {
    const read = name => JSON.parse(readFileSync(`lang/${name}.json`, 'utf8'));

    it('words in every language the keys English words', () => {
        const english = Object.keys(read('en')).sort();
        for (const file of readdirSync('lang')) {
            const name = file.replace('.json', '');
            if (name.includes('_')) continue;
            expect(Object.keys(read(name)).sort(), name).toEqual(english);
        }
    });
});
