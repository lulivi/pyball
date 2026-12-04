import { readFileSync } from 'node:fs';

import { beforeAll, describe, expect, it, vi } from 'vitest';

import { errorText } from '../js/errors.js';
import { loadMessages } from '../js/i18n.js';

const spec = JSON.parse(readFileSync('openapi.json', 'utf8'));
const CODES = spec.components.schemas.ErrorOut.properties.code.enum;

it('lists the same codes in both schemas', () => {
    const plugins = JSON.parse(readFileSync('../plugins/openapi.json', 'utf8'));
    expect(plugins.components.schemas.ErrorOut.properties.code.enum).toEqual(CODES);
});

describe('errorText', () => {
    beforeAll(async () => {
        vi.stubGlobal('fetch', async path =>
            new Response(readFileSync(`.${path}`, 'utf8')));
        await loadMessages({ locale: 'en_US.UTF-8', languages: ['en', 'es'] });
    });

    it('words every code the page API documents, with no params to hand', () => {
        for (const code of CODES) {
            const text = errorText(code, {
                players: 1, capacity: 2, names: [], sizes: [], needed: 2,
            });
            expect(text, code).not.toContain('Unexpected error');
        }
    });

    it('words a field at fault by its location and type', () => {
        expect(errorText('invalid_field', { loc: ['body', 'name'], type: 'missing' }))
            .toBe('Missing required field: name.');
        expect(errorText('invalid_field', { loc: ['body', 'capacity'], type: 'int_type' }))
            .toBe('Invalid value in capacity.');
    });
});
