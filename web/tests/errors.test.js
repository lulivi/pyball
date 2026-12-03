import { readFileSync } from 'node:fs';

import { describe, expect, it } from 'vitest';

import { errorText } from '../js/errors.js';

const spec = JSON.parse(readFileSync('openapi.json', 'utf8'));
const CODES = spec.components.schemas.ErrorOut.properties.code.enum;

it('lists the same codes in both schemas', () => {
    const plugins = JSON.parse(readFileSync('../plugins/openapi.json', 'utf8'));
    expect(plugins.components.schemas.ErrorOut.properties.code.enum).toEqual(CODES);
});

describe('errorText', () => {
    it('words every code the page API documents, with no params to hand', () => {
        for (const code of CODES) {
            const text = errorText(code, {
                players: 1, capacity: 2, names: [], sizes: [], needed: 2,
            });
            expect(text, code).not.toContain('Error inesperado');
        }
    });

    it('words a field at fault by its location and type', () => {
        expect(errorText('invalid_field', { loc: ['body', 'name'], type: 'missing' }))
            .toBe('Falta el campo obligatorio: name.');
        expect(errorText('invalid_field', { loc: ['body', 'capacity'], type: 'int_type' }))
            .toBe('Valor no válido en capacity.');
    });
});
