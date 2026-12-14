// Every field and choice of the bundled plugins' settings schemas has its name in the page's
// messages.

import { readFileSync } from 'node:fs';

import { describe, expect, it } from 'vitest';

const read = path => JSON.parse(readFileSync(path, 'utf8'));

describe.each(['activity', 'siesta', 'telegram'])('the schema of %s', name => {
    it.each(['en', 'es'])('is named in %s', locale => {
        const messages = read(`lang/${locale}.json`);
        const keys = read(`../plugins/${name}/settings.json`).fields.flatMap(({ key, choices = [] }) => [
            `manage.plugin.${name}.${key}`,
            ...choices.map(c => `manage.plugin.${name}.${key}.${c.value}`),
        ]);
        expect(keys.filter(key => !messages[key])).toEqual([]);
    });
});
