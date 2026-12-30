// The settings and the import review of /manage, over jsdom with a stubbed API.

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { useMessages } from '../messages.js';
import { answer, click, dialogText, loadPage, reply, serveApi, startPage, stopPage } from '../page.js';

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
    enabled: { tg: true },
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

describe('the plugin switch', () => {
    it('turns a plugin off at once, apart from the form', async () => {
        const requests = serveApi({
            'GET /api/config': CONFIG,
            'PUT /api/config': { ...CONFIG, enabled: { tg: false } },
            'GET /api/players': [],
            'GET /api/meetups/active': null,
        });
        await startPage('../js/manage/main.js', '../js/manage/settings.js');
        click('.tab-btn', 'Ajustes');
        await vi.waitFor(() => expect($('[data-switch=tg]')).not.toBeNull());
        expect(document.body.textContent).toContain('Un plugin apagado no se ejecuta; sus ajustes se conservan.');
        const box = $('[data-switch=tg]');
        expect(box.getAttribute('role')).toBe('switch');
        expect(box.getAttribute('aria-label')).toBe('Ejecutar tg');
        expect(box.checked).toBe(true);
        $('[data-key=name]').value = 'Peña';
        box.click();
        await flush();
        await flush();
        const [, body] = requests.find(([route]) => route === 'PUT /api/config');
        expect(body).toEqual({ enabled: { tg: false } });
        expect(box.checked).toBe(false);
        expect(box.disabled).toBe(false);
        expect($('[data-key=name]').value).toBe('Peña');
    });

    it('shows a plugin turned off and flips back when the save fails', async () => {
        serveApi({
            'GET /api/config': { ...CONFIG, enabled: { tg: false } },
            'GET /api/players': [],
            'GET /api/meetups/active': null,
        });
        await startPage('../js/manage/main.js', '../js/manage/settings.js');
        click('.tab-btn', 'Ajustes');
        await vi.waitFor(() => expect($('[data-switch=tg]')).not.toBeNull());
        const box = $('[data-switch=tg]');
        expect(box.checked).toBe(false);
        box.click();
        await flush();
        await flush();
        expect(box.checked).toBe(false);
    });
});

describe('the settings cards', () => {
    async function openSettings(config = CONFIG) {
        serveApi({ 'GET /api/config': config, 'GET /api/players': [], 'GET /api/meetups/active': null });
        await startPage('../js/manage/main.js', '../js/manage/settings.js');
        click('.tab-btn', 'Ajustes');
        await vi.waitFor(() => expect($('[data-key=name]')).not.toBeNull());
    }
    const change = (el, value) => {
        el.value = value;
        el.dispatchEvent(new Event('input', { bubbles: true }));
    };

    it('groups the settings in cards and names the variable that pins a key', async () => {
        await openSettings();
        expect([...document.querySelectorAll('#tab-settings .card-title')].map(el => el.textContent)).toEqual([
            'Club', 'Convocatoria por defecto', 'Colores de los equipos', 'Idioma y fechas', 'Plugins', 'Copia de seguridad',
        ]);
        expect($('[data-key=locale]').closest('label').querySelector('.pin-note').textContent.trim())
            .toBe('Fijado por PYBALL_CORE_LOCALE: cámbialo allí');
        expect($('[data-key=default_hour]').type).toBe('time');
        expect($('.plugin-row summary').textContent).toBe('tg');
    });

    it('counts the changes in a bar that discards or saves them', async () => {
        await openSettings();
        expect($('#settings-bar').hidden).toBe(true);
        change($('[data-key=name]'), 'Peña');
        change($('[data-plugin=tg]'), 'chat_id = 6\n');
        expect($('#settings-bar').hidden).toBe(false);
        expect($('#settings-count').textContent).toBe('Sin guardar: 2');
        change($('[data-key=name]'), 'Club');
        expect($('#settings-count').textContent).toBe('Sin guardar: 1');
        click('#settings-bar button', 'Descartar');
        expect($('[data-plugin=tg]').value).toBe('chat_id = 5\n');
        expect($('#settings-bar').hidden).toBe(true);
    });

    it('steps the capacity from its default and names each team color with its circle', async () => {
        await openSettings();
        expect($('[data-key=meetup_capacity]').value).toBe('');
        click('.stepper button', '');
        expect($('[data-key=meetup_capacity]').value).toBe('9');
        click('[aria-label="Uno más"]');
        click('[aria-label="Uno más"]');
        expect($('[data-key=meetup_capacity]').value).toBe('11');
        expect($('#settings-count').textContent).toBe('Sin guardar: 1');
        const shown = i => $(`[data-colors="${i}"]`).selectedOptions[0].textContent;
        expect(shown(0)).toBe('🔴 Rojo');
        expect(shown(2)).toBe('Sin tercer color');
    });
});

describe('a first visit straight to a tab', () => {
    it('draws it only once the messages arrive', async () => {
        localStorage.clear();
        loadPage('manage', '/manage#settings');
        serveApi({ 'GET /api/config': CONFIG, 'GET /api/meetups/active': null });
        // Hold the message files back, as a slow network would.
        let release;
        const held = new Promise(resolve => { release = resolve; });
        const serve = window.fetch;
        vi.stubGlobal('fetch', async (path, init) => {
            if (path.startsWith('/lang/')) await held;
            return serve(path, init);
        });
        await startPage('../js/manage/main.js', '../js/manage/settings.js');
        await new Promise(resolve => setTimeout(resolve, 20));
        expect($('#settings-form').textContent).toBe('');
        release();
        await vi.waitFor(() => expect($('[data-key=name]')).not.toBeNull());
        expect($('#settings-form').textContent).not.toContain('manage.settings');
    });
});

describe('a plugin with a schema', () => {
    const FORM = {
        fields: [
            { key: 'chat.id', type: 'number', label: { en: 'Chat', es: 'ID del <chat>' }, required: true },
            { key: 'ids', type: 'numbers', label: { en: 'Admins' }, required: false },
            { key: 'day', type: 'weekday', label: {}, required: false },
            { key: 'on', type: 'boolean', label: {}, required: false, default: false },
            { key: 'zone', type: 'text', label: {}, required: false, default: 'Europe/Madrid' },
            { key: 'how', type: 'choice', label: {}, required: false,
                choices: [{ value: 'a', label: { es: 'La A' } }] },
            { key: 'time', type: 'time', label: {}, required: false },
        ],
        values: { 'chat.id': -1001234567890, ids: [1, '2'], day: '3', how: 'a', time: '10:00' },
        toml: 'extra = 1\n',
    };

    async function openSettings(form = FORM) {
        const config = { ...CONFIG, plugins: { tg: 'chat_id = 5\n' }, forms: { tg: form } };
        config.core = { ...CONFIG.core, locale: { value: 'es_ES.UTF-8', pinned: false } };
        const requests = serveApi({
            'GET /api/config': config, 'PUT /api/config': config,
            'GET /api/players': [], 'GET /api/meetups/active': null,
        });
        await startPage('../js/manage/main.js', '../js/manage/settings.js');
        click('.tab-btn', 'Ajustes');
        await vi.waitFor(() => expect($('[data-form=tg]')).not.toBeNull());
        return requests;
    }

    const field = key => $(`[data-field="${key}"]`);

    it('draws its fields and saves their values with the other keys', async () => {
        const requests = await openSettings();
        expect($('[data-form=tg]').textContent).toContain('ID del <chat> (obligatorio)');
        expect($('[data-form=tg] details:not([open]) textarea').value).toBe('extra = 1\n');
        expect(field('ids').value).toBe('1, 2');
        expect(field('day').selectedOptions[0].textContent).toBe('Miércoles');
        expect(field('how').selectedOptions[0].textContent).toBe('La A');
        expect(field('on').value).toBe('');
        expect(field('on').selectedOptions[0].textContent).toBe('Por defecto: No');
        expect([field('zone').value, field('zone').placeholder]).toEqual(['', 'Europe/Madrid']);
        field('on').value = 'false';
        field('time').value = '';
        click('#settings-form button', 'Guardar');
        await flush();
        const [, body] = requests.find(([route]) => route === 'PUT /api/config');
        expect(body.plugins.tg).toEqual({
            toml: 'extra = 1\n',
            values: { 'chat.id': -1001234567890, ids: [1, 2], day: 3, on: false, how: 'a' },
        });
    });

    it('names a field from the page\'s messages before the schema', async () => {
        const fields = [
            { key: 'timezone', type: 'text', label: {}, required: false },
            { key: 'team_algorithm', type: 'choice', label: {}, required: false,
                choices: [{ value: 'random', label: {} }] },
        ];
        const config = { ...CONFIG, plugins: { siesta: '' }, forms: { siesta: { fields, values: {}, toml: '' } } };
        serveApi({ 'GET /api/config': config, 'GET /api/players': [], 'GET /api/meetups/active': null });
        await startPage('../js/manage/main.js', '../js/manage/settings.js');
        click('.tab-btn', 'Ajustes');
        await vi.waitFor(() => expect($('[data-form=siesta]')).not.toBeNull());
        const text = $('[data-form=siesta]').textContent;
        expect(text).toContain('Zona horaria');
        expect(text).toContain('Al azar');
    });

    it('hides the other keys when there are none, and still saves their tables', async () => {
        const requests = await openSettings({ ...FORM, toml: '[telegram]\n' });
        expect($('[data-form=tg] details').hidden).toBe(true);
        click('#settings-form button', 'Guardar');
        await flush();
        const [, body] = requests.find(([route]) => route === 'PUT /api/config');
        expect(body.plugins.tg.toml).toBe('[telegram]\n');
    });

    it('does not save a value it cannot read', async () => {
        const requests = await openSettings();
        field('ids').value = '1, ana';
        click('#settings-form button', 'Guardar');
        await flush();
        expect($('#settings-result').textContent).toBe('Revisa el valor de "Admins".');
        expect(requests.map(([route]) => route)).not.toContain('PUT /api/config');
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

    it('stops waiting for the server once its token is refused', async () => {
        let refused = false;
        const requests = serveApi({
            'GET /api/config': () => {
                if (refused) throw reply(401, { code: 'unauthorized', params: {} });
                return CONFIG;
            },
            'PUT /api/config': () => { refused = true; return CONFIG; },
            'GET /api/players': [],
            'GET /api/meetups/active': null,
        });
        await startPage('../js/manage/main.js', '../js/manage/settings.js');
        click('.tab-btn', 'Ajustes');
        await vi.waitFor(() => expect($('[data-key=name]')).not.toBeNull());
        vi.useFakeTimers();
        click('#settings-form button', 'Guardar');
        await vi.advanceTimersByTimeAsync(15000);
        vi.useRealTimers();
        const routes = requests.map(([route]) => route);
        expect(routes.slice(routes.indexOf('PUT /api/config'))).toEqual(['PUT /api/config', 'GET /api/config']);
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
        apply: { core: { name: 'Other' }, plugins: { tg: 'chat_id = 9\nnew = 1\n' }, enabled: { tg: false } },
        before: { core: { name: 'Club' }, plugins: { tg: 'chat_id = 5\n' }, enabled: { tg: true } },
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
        expect(plugin).toContain('- enabled = true');
        expect(plugin).toContain('+ enabled = false');
        expect(review).toContain('command, scopes de tg');
        expect(review).toContain('2 tokens');
        click('#import-review button', 'Importar los datos y los ajustes');
        await flush();
        await flush();
        expect(requests.map(([route]) => route)).toContain('POST /api/import?config=apply');
        expect($('#import-result').textContent).toContain('b.zip');
    });
});
