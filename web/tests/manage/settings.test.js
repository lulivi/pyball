// The settings and the import review of /manage, over jsdom with a stubbed API.

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { useMessages } from '../messages.js';
import { answer, click, dialogText, loadPage, serveApi, startPage, stopPage } from '../page.js';

const CONFIG = {
    core: {
        name: { value: 'Club', pinned: false },
        location: { value: 'Campo', pinned: false },
        default_week_day: { value: 3, pinned: false },
        default_hour: { value: '20:00', pinned: false },
        team_colors: { value: ['red', 'blue'], pinned: false },
        locale: { value: 'es_ES', pinned: true, env: 'en_GB' },
        display_date_format: { value: '%Y', pinned: false },
        meetup_capacity: { value: null, pinned: false },
    },
    plugins: { tg: 'chat_id = 5\n' },
};
const $ = selector => document.querySelector(selector);
const flush = () => new Promise(resolve => setTimeout(resolve, 0));

beforeEach(async () => {
    await useMessages('es');
    loadPage('manage');
});
afterEach(() => {
    stopPage();
    vi.unstubAllGlobals();
});

describe('settings', () => {
    it('shows the settings, locks a pinned key and saves what changed in the form', async () => {
        const requests = serveApi({
            'GET /api/config': CONFIG,
            'PUT /api/config': CONFIG,
            'GET /api/players': [],
            'GET /api/meetups/active': null,
        });
        await startPage('../js/manage/main.js', '../js/manage/settings.js');
        click('.tab-btn', 'Ajustes');
        await flush();
        await flush();
        expect($('[data-key=locale]').disabled).toBe(true);
        expect($('[data-key=locale]').value).toBe('en_GB');
        $('[data-key=name]').value = 'Peña';
        $('[data-plugin=tg]').value = 'chat_id = 6\n';
        click('#settings-form button', 'Guardar');
        await flush();
        const [, body] = requests.find(([route]) => route === 'PUT /api/config');
        expect(body).toEqual({
            core: {
                name: 'Peña', location: 'Campo', default_week_day: 3, default_hour: '20:00',
                display_date_format: '%Y', meetup_capacity: null,
                team_colors: ['red', 'blue'],
            },
            plugins: { tg: 'chat_id = 6\n' },
        });
    });
});

describe('saving', () => {
    it('reloads the page once the server is back', async () => {
        const reload = vi.fn();
        vi.stubGlobal('location', { ...window.location, reload });
        serveApi({
            'GET /api/config': CONFIG,
            'PUT /api/config': CONFIG,
            'GET /api/players': [],
            'GET /api/meetups/active': null,
        });
        await startPage('../js/manage/main.js', '../js/manage/settings.js');
        click('.tab-btn', 'Ajustes');
        await vi.waitFor(() => expect($('[data-key=name]')).not.toBeNull());
        $('[data-key=name]').value = 'Peña';
        click('#settings-form button', 'Guardar');
        await vi.waitFor(() => expect(reload).toHaveBeenCalledOnce(), { timeout: 3000 });
    });
});

describe('export with secrets', () => {
    it('downloads only once confirmed', async () => {
        serveApi({ 'GET /api/players': [], 'GET /api/meetups/active': null });
        await startPage('../js/manage/main.js', '../js/manage/backup.js');
        const downloads = [];
        vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(function follow() {
            downloads.push(this.getAttribute('href'));
        });
        const link = $('a[href="/api/export/secrets"]');
        expect(link.closest('details:not([open])').querySelector('summary').textContent).toBe('Avanzado');
        const press = () => link.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
        expect(press()).toBe(false);
        expect(dialogText()).toContain('tokens');
        await answer('Volver');
        expect(downloads).toEqual([]);
        press();
        await answer('Exportar con secretos');
        expect(downloads).toEqual([`${window.location.origin}/api/export/secrets`]);
        vi.restoreAllMocks();
    });
});

describe('import', () => {
    const PLAN = {
        apply: { core: { name: 'Other' }, plugins: { tg: 'chat_id = 9\nnew = 1\n' } },
        before: { core: { name: 'Club' }, plugins: { tg: 'chat_id = 5\n' } },
        ignored: {
            core: [], tokens: 2, locked: { tg: ['command', 'scopes'] },
            unknown_plugins: [], alerts: false, pinned: [],
        },
    };

    it('lists what is applied and what is ignored before importing with the settings', async () => {
        const requests = serveApi({
            'POST /api/import/preview': PLAN,
            'POST /api/import?config=apply': { backup: 'b.zip', config: { applied: true } },
            'GET /api/players': [],
            'GET /api/meetups/active': null,
        });
        await startPage('../js/manage/main.js', '../js/manage/backup.js');
        const input = $('#import-file');
        Object.defineProperty(input, 'files', { value: [new File(['zip'], 'club.zip')] });
        window.importData(input);
        await flush();
        await flush();
        const review = $('#import-review').textContent;
        expect($('#import-review .diff-del').textContent).toBe('- name = "Club"');
        expect($('#import-review .diff-add').textContent).toBe('+ name = "Other"');
        const plugin = [...document.querySelectorAll('#import-review .diff span')].map(s => s.textContent);
        expect(plugin).toContain('- chat_id = 5');
        expect(plugin).toContain('+ chat_id = 9');
        expect(plugin).toContain('+ new = 1');
        expect(review).toContain('command, scopes de tg');
        expect(review).toContain('2 tokens');
        click('#import-review button', 'Importar los datos y los ajustes');
        await flush();
        await flush();
        expect(requests.map(([route]) => route)).toContain('POST /api/import?config=apply');
        expect($('#import-result').textContent).toContain('b.zip');
    });
});
