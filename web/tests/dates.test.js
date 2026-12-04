// The headers here are the ones core/src/meetups/callup.rs's tests read back.

import { readFileSync } from 'node:fs';

import { afterEach, describe, expect, it, vi } from 'vitest';

import { formatDate, loadSettings } from '../js/dates.js';
import { buildConvocatoriaHeader } from '../js/manage/views.js';

const SPANISH = { display_date_format: '%A %-d de %B · %H:%M', locale: 'es_ES.UTF-8' };
const ENGLISH = { display_date_format: '%A, %-d %B · %H:%M', locale: 'en_US.UTF-8' };

function serve(settings) {
    vi.stubGlobal('fetch', vi.fn(async path => new Response(path.startsWith('/lang/')
        ? readFileSync(`.${path}`, 'utf8')
        : JSON.stringify({ ...settings, languages: ['en', 'es'] }))));
}

afterEach(() => {
    vi.unstubAllGlobals();
    localStorage.clear();
});

describe('formatDate', () => {
    it('writes names in the locale language, its first letter in upper case', () => {
        expect(formatDate('2026-12-02T20:00', SPANISH)).toBe('Miércoles 2 de diciembre · 20:00');
        expect(formatDate('2026-12-02T20:00', ENGLISH)).toBe('Wednesday, 2 December · 20:00');
        expect(formatDate('2026-12-02T20:00', { ...ENGLISH, locale: 'C.UTF-8' }))
            .toBe('Wednesday, 2 December · 20:00');
    });

    it('cuts abbreviated names to the three letters the core reads', () => {
        const format = '%a %-d %b %H:%M';
        expect(formatDate('2026-09-05T09:05', { display_date_format: format, locale: 'es' }))
            .toBe('Sáb 5 sep 09:05');
        expect(formatDate('2026-09-05T09:05', { display_date_format: format, locale: 'en' }))
            .toBe('Sat 5 Sep 09:05');
    });

    it('pads numbers unless flagged and leaves other codes as written', () => {
        const settings = { display_date_format: '%d/%m/%y %-H:%M %% %Z', locale: 'en' };
        expect(formatDate('2026-01-05T09:05', settings)).toBe('05/01/26 9:05 % %Z');
    });

    it('writes nothing for no date or an invalid one', () => {
        expect(formatDate('', ENGLISH)).toBe('');
        expect(formatDate('not a date', ENGLISH)).toBe('');
    });
});

describe('loadSettings', () => {
    it('formats the copied callup header with the served settings', async () => {
        serve(SPANISH);
        await loadSettings();
        expect(buildConvocatoriaHeader('2026-12-02T20:00', 'Campo'))
            .toBe('📅 *Convocatoria: Miércoles 2 de diciembre · 20:00*\n📍 *Campo*');
        serve(ENGLISH);
        await loadSettings();
        expect(buildConvocatoriaHeader('2026-12-02T20:00'))
            .toBe('📅 *Callup: Wednesday, 2 December · 20:00*');
    });

    it('keeps the last settings while offline', async () => {
        serve(SPANISH);
        await loadSettings();
        vi.stubGlobal('fetch', vi.fn(async () => { throw new TypeError('offline'); }));
        await loadSettings();
        expect(formatDate('2026-12-02T20:00')).toBe('Miércoles 2 de diciembre · 20:00');
        expect(JSON.parse(localStorage.getItem('pyball-settings')))
            .toEqual({ ...SPANISH, languages: ['en', 'es'] });
    });
});
