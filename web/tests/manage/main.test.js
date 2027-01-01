// /manage end to end over jsdom: the real page, a stubbed API, user clicks.

import { readFileSync } from 'node:fs';

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { useMessages } from '../messages.js';
import {
    answer, click, dialogText, loadPage, reply, serveApi, startPage, stopPage, type,
} from '../page.js';

const DATE = '2026-12-02T20:00';
const meetupPath = date => `/api/meetups/${encodeURIComponent(date)}`;
const HEADER = '📅 *Convocatoria: 2026-12-02 20:00*\n📍 *Campo*';
const PLAYERS = [
    { id: 'p1', name: 'Ana' }, { id: 'p2', name: 'Bea' }, { id: 'p3', name: 'Carla' },
    { id: 'p4', name: 'Dani' }, { id: 'p5', name: 'Eva' }, { id: 'p6', name: 'Fran' },
];
const ROSTER = {
    date: DATE, location: 'Campo', capacity: 10, substituteSearch: false,
    players: PLAYERS.slice(0, 4),
};
const TEAMS = {
    nameA: 'Red', emojiA: '🔴', teamA: ['Ana', 'Bea'], goalkeeperA: 'p1',
    nameB: 'Blue', emojiB: '🔵', teamB: ['Carla', 'Dani'], goalkeeperB: 'p4',
    matchUrl: '/match?date=x', hasRecordedResults: false,
};
const TRIANGULAR = {
    ...TEAMS, nameC: 'Green', emojiC: '🟢', teamC: ['Eva', 'Fran'], goalkeeperC: null,
};

const $ = selector => document.querySelector(selector);
const current = () => $('#tab-current').textContent;
const buttons = () => [...document.querySelectorAll('#tab-current button')].map(b => b.textContent).join('|');
let clipboard;

beforeEach(() => {
    loadPage('manage');
    clipboard = [];
    Object.defineProperty(navigator, 'clipboard', {
        configurable: true, value: { writeText: async text => { clipboard.push(text); } },
    });
    // /manage asks and tells in its own dialog, never the browser's.
    for (const name of ['alert', 'confirm', 'prompt']) {
        vi.stubGlobal(name, () => { throw new Error(`native ${name}()`); });
    }
});

afterEach(() => {
    stopPage();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
    vi.useRealTimers();
    delete navigator.clipboard;
    localStorage.clear();
});

async function open(routes) {
    const requests = serveApi(routes);
    await startPage('../js/manage/main.js', '../js/manage/players.js', '../js/manage/stats.js');
    await vi.waitFor(() => expect($('.spinner')).toBeNull());
    return requests;
}

describe('bootstrap', () => {
    it('keeps no offline copy inside the Android app', async () => {
        const register = vi.fn(async () => {});
        Object.defineProperty(navigator, 'serviceWorker', { value: { register }, configurable: true });
        await open({});
        expect(register).toHaveBeenCalledOnce();
        stopPage();
        vi.stubGlobal('PyBallApp', {});
        await open({});
        expect(register).toHaveBeenCalledOnce();
        delete navigator.serviceWorker;
    });

    it('writes the kept messages into the markup before the modules load', () => {
        const page = new DOMParser().parseFromString(readFileSync('manage.html', 'utf8'), 'text/html');
        localStorage.setItem('pyball-messages', JSON.stringify({ 'manage.tab.players': 'Jugadores' }));
        new Function(page.querySelector('script:not([src])').textContent)();
        expect($('[data-i18n="manage.tab.players"]').textContent).toBe('Jugadores');
        expect($('[data-i18n="manage.tab.settings"]').textContent).toBe('Settings');
    });

    it('keeps the active tab in the URL hash and reopens it on reload', async () => {
        await open({ 'GET /api/players': [{ id: 'p1', name: 'Ana', group: 'regular' }] });
        click('.tab-btn', 'Jugadores');
        expect(location.hash).toBe('#players');
        stopPage();
        loadPage('manage', '/manage#players');
        await open({ 'GET /api/players': [{ id: 'p1', name: 'Ana', group: 'regular' }] });
        await vi.waitFor(() => expect($('#player-list').textContent).toContain('Ana'));
        expect($('#tab-players').classList.contains('active')).toBe(true);
        expect($('#tab-current').classList.contains('active')).toBe(false);
    });

    it('selects tabs from the keyboard, the selected one the only one Tab reaches', async () => {
        await open({ 'GET /api/players': [{ id: 'p1', name: 'Ana', group: 'regular' }] });
        const tabs = () => [...document.querySelectorAll('[role="tab"]')]
            .map(tab => [tab.dataset.tab, tab.getAttribute('aria-selected'), tab.tabIndex]);
        expect(tabs()).toEqual([['players', 'false', -1], ['current', 'true', 0],
            ['history', 'false', -1], ['stats', 'false', -1], ['settings', 'false', -1]]);
        $('#tab-btn-current').focus();
        $('#tab-btn-current').dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft', bubbles: true }));
        expect(location.hash).toBe('#players');
        expect(document.activeElement.id).toBe('tab-btn-players');
        expect(tabs()[0]).toEqual(['players', 'true', 0]);
        expect($('#tab-players').getAttribute('aria-labelledby')).toBe('tab-btn-players');
        document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));
        expect(location.hash).toBe('#current');
        expect(document.activeElement.id).toBe('tab-btn-current');
    });

    it('offers the three ways to create a meetup when none is active', async () => {
        await open({});
        expect($('#step-paste').style.display).toBe('block');
        expect(current()).toContain('Siguiente convocatoria');
        expect($('.load-warning')).toBeNull();
    });

    it('shows a card per team with its goalkeeper, and tags the team waiting in a triangular', async () => {
        const cards = () => [...document.querySelectorAll('.team-card')].map(card => [
            card.querySelector('.team-card-head').textContent,
            [...card.querySelectorAll('li')].map(li => li.textContent),
        ]);
        await open({ 'GET /api/meetups/active': { ...ROSTER, teams: TEAMS } });
        expect(cards()).toEqual([['Red', ['Ana POR', 'Bea']], ['Blue', ['Carla', 'Dani POR']]]);
        expect($('#team-cards').classList.contains('stacked')).toBe(false);
        stopPage();
        await open({
            'GET /api/meetups/active': { ...ROSTER, teams: TRIANGULAR },
            'GET /api/matches/active': { nameA: 'Red', nameB: 'Green' },
        });
        expect($('#team-cards').classList.contains('stacked')).toBe(true);
        await vi.waitFor(() => expect($('.waiting-tag')).not.toBeNull());
        expect(cards().map(([head]) => head)).toEqual(['Red', 'BlueEspera', 'Green']);
    });

    it('shows the three steps: none done, signup, teams, triangular with results', async () => {
        const steps = () => [...document.querySelectorAll('.step')].map(el => el.className.replace('step ', ''));
        await open({});
        expect(steps()).toEqual(['active', 'todo', 'todo']);
        stopPage();
        await open({ 'GET /api/meetups/active': ROSTER });
        expect(steps()).toEqual(['done', 'active', 'todo']);
        expect(current()).toContain('✓ 1. Convocatoria · 2026-12-02 20:00 · Campo');
        expect(current()).toContain('Convocados: 4/10');
        expect([...document.querySelectorAll('.action-row')[1].children].map(b => b.textContent))
            .toEqual(['Editar', 'Copiar']);
        stopPage();
        await open({ 'GET /api/meetups/active': { ...ROSTER, teams: TEAMS } });
        expect(steps()).toEqual(['done', 'done', 'active']);
        expect(current()).toContain('✓ 2. Apuntarse · 4/10');
        expect(current()).toContain('Rehacer con 2');
        const danger = () => [...document.querySelectorAll('.danger-zone button')].map(b => b.textContent);
        expect(danger()).toEqual(['Destruir equipos', 'Cancelar partido']);
        expect($('.danger-zone').open).toBe(false);
        expect([...document.querySelectorAll('#tab-current .btn-primary')].map(b => b.textContent))
            .toEqual(['Abrir partido']);
        stopPage();
        await open({ 'GET /api/meetups/active': { ...ROSTER, teams: { ...TRIANGULAR, hasRecordedResults: true } } });
        expect(current()).toContain('Partido en juego');
        expect(current()).toContain('Cerrar triangular');
        expect(buttons()).not.toContain('Destruir equipos');
        expect(buttons()).not.toContain('Rehacer');
        expect(buttons()).not.toContain('Cancelar partido');
    });

    it('opens a help panel on every step and tab, linking its docs section', async () => {
        await open({ 'GET /api/players': [{ id: 'p1', name: 'Ana', group: 'regular' }] });
        const panel = topic => $(`#help-${topic}`);
        expect(document.querySelectorAll('.step .help-btn')).toHaveLength(3);
        expect(panel('meetup').hidden).toBe(true);
        click('.step[data-step="1"] .help-btn');
        expect(panel('meetup').hidden).toBe(false);
        expect(panel('meetup').querySelector('a').href)
            .toBe('https://github.com/lulivi/pyball/blob/main/docs/workflow.es.md#1-crear-un-partido');
        expect(panel('meetup').querySelector('a').textContent).toBe('Ayuda completa: Crear un partido');
        click('.step[data-step="1"] .help-btn');
        expect(panel('meetup').hidden).toBe(true);
        for (const [tab, topic] of [['history', 'history'], ['settings', 'settings']]) {
            expect($(`#tab-${tab} .help-btn`)).not.toBeNull();
            expect(panel(topic).querySelector('a').href).toContain('pages.es.md#');
        }
        click('.tab-btn', 'Jugadores');
        await vi.waitFor(() => expect(panel('players')).not.toBeNull());
        expect(panel('players').querySelector('a').href).toContain('pages.es.md#jugadores');
    });

    it('lists what to do first while the club has no players, and not after', async () => {
        await open({ 'GET /api/players': [] });
        expect($('.first-run').textContent).toContain('Añade a tus jugadores (0)');
        click('.first-run a', 'Jugadores');
        expect(location.hash).toBe('#players');
        stopPage();
        await open({ 'GET /api/players': [{ id: 'p1', name: 'Ana' }] });
        expect($('.first-run')).toBeNull();
    });

    it('warns and still offers creation when the active meetup fails to load', async () => {
        await open({ 'GET /api/meetups/active': () => { throw reply(500, { code: 'internal_error', params: {} }); } });
        expect($('.load-warning').textContent).toContain('Error al cargar el partido activo');
        expect(current()).toContain('Pegar convocatoria');
    });

    it('waits offline and loads once back online', async () => {
        await useMessages('es');
        const onLine = vi.spyOn(navigator, 'onLine', 'get').mockReturnValue(false);
        serveApi({ 'GET /api/meetups/active': ROSTER });
        await startPage('../js/manage/main.js');
        expect(current()).toContain('Sin conexión.');
        onLine.mockReturnValue(true);
        window.dispatchEvent(new Event('online'));
        await vi.waitFor(() => expect($('#roster-text')).not.toBeNull());
    });

    it('retries every 5 s while the server is unreachable', async () => {
        vi.useFakeTimers();
        let up = false;
        serveApi({ 'GET /api/meetups/active': () => ROSTER });
        const fetch = globalThis.fetch;
        vi.stubGlobal('fetch', vi.fn(async (...args) => {
            if (!up && args[0] === '/api/meetups/active') throw new TypeError('down');
            return fetch(...args);
        }));
        await startPage('../js/manage/main.js');
        await vi.advanceTimersByTimeAsync(0);
        expect(current()).toContain('Conectando con el servidor...');
        await vi.advanceTimersByTimeAsync(15000);
        expect(current()).toContain('Está tardando más de lo esperado...');
        up = true;
        await vi.advanceTimersByTimeAsync(5000);
        expect($('#roster-text')).not.toBeNull();
    });

    it('makes no other request once its token is refused', async () => {
        vi.useFakeTimers();
        const requests = serveApi({
            'GET /api/meetups/active': () => { throw reply(401, { code: 'unauthorized', params: {} }); },
        });
        await startPage('../js/manage/main.js');
        await vi.advanceTimersByTimeAsync(60000);
        expect(requests.map(([route]) => route)).toEqual(['GET /api/settings', 'GET /api/meetups/active']);
        expect(document.body.textContent).toBe('Acceso no autorizado');
    });
});

describe('paste a callup through review to teams', () => {
    it('recognises players, resolves the doubtful ones, creates the meetup and generates teams', async () => {
        const requests = await open({
            'GET /api/players': PLAYERS,
            'POST /api/callups/parse': {
                date: DATE,
                titulars: [
                    { raw: 'ana', player_id: 'p1', name: 'Ana', candidates: [] },
                    {
                        raw: 'be', player_id: null, name: null,
                        candidates: [{ player_id: 'p2', name: 'Bea', confidence: 0.8 }],
                    },
                    { raw: 'krla', player_id: null, name: null, candidates: [] },
                    { raw: 'nadie', player_id: null, name: null, candidates: [] },
                ],
                reserves: [{ raw: 'dani', player_id: 'p4', name: 'Dani', candidates: [] }],
            },
            'POST /api/meetups': body => ({ ...ROSTER, players: body.player_ids.map(
                id => PLAYERS.find(p => p.id === id),
            ) }),
            [`POST ${meetupPath(DATE)}/teams`]: body => ({
                ...ROSTER, teams: body.team_count === 3 ? TRIANGULAR : TEAMS,
            }),
        });

        click('button', 'Pegar convocatoria');
        $('#callup-input').value = '📅 *Convocatoria: Miércoles 2*\n1. ana\n2. be';
        click('button', 'Reconocer jugadores');
        await vi.waitFor(() => expect($('#step-review').style.display).toBe('block'));
        expect($('#parsed-date-text').textContent).toBe('2026-12-02 20:00');
        const labels = () => [...document.querySelectorAll('.chip-label')]
            .map(el => el.textContent);
        expect(labels()).toEqual(['✓ Ana', '⚠\uFE0E be', '✗ krla', '✗ nadie', 'Dani']);

        click('.chip', 'be');
        click('.cand-item', 'Bea');
        click('.chip', 'krla');
        type('#search-2', 'car');
        click('.cand-item', 'Carla');
        click('.chip', 'nadie');
        click('.skip-link', 'No incluir');
        click('.chip.excl', 'Dani');
        expect(labels()).toEqual(['✓ Ana', '✓ Bea', '✓ Carla', 'nadie', '✓ Dani']);

        click('button', 'Crear convocatoria');
        await vi.waitFor(() => expect($('#roster-text')).not.toBeNull());
        expect(requests).toContainEqual(['POST /api/meetups',
            { date: DATE, player_ids: ['p1', 'p2', 'p3', 'p4'] }]);
        click('button', 'Copiar');
        await vi.waitFor(() => expect(clipboard).toHaveLength(1));
        expect(clipboard[0]).toBe(`${HEADER}\n\n1. Ana\n2. Bea\n3. Carla\n4. Dani`);
        expect(current()).toContain('Convocados: 4/10');

        click('button', 'Crear 3 equipos');
        await vi.waitFor(() => expect($('#team-cards')).not.toBeNull());
        click('[onclick="copyTeams()"]');
        await vi.waitFor(() => expect(clipboard).toHaveLength(2));
        expect(clipboard[1]).toBe(`${HEADER}\n\n🔴 *Red*\n🧤 Ana\nBea\n\n`
            + '🔵 *Blue*\nCarla\n🧤 Dani\n\n🟢 *Green*\nEva\nFran');
        expect(current()).toContain('Cerrar triangular');
    });

    it('asks before creating the meetup with unresolved players, and needs two', async () => {
        const requests = await open({
            'GET /api/players': PLAYERS,
            'POST /api/callups/parse': {
                date: DATE, reserves: [],
                titulars: [
                    { raw: 'ana', player_id: 'p1', name: 'Ana', candidates: [] },
                    { raw: 'bea', player_id: 'p2', name: 'Bea', candidates: [] },
                    { raw: 'x', player_id: null, name: null, candidates: [] },
                ],
            },
        });
        click('button', 'Pegar convocatoria');
        click('button', 'Reconocer jugadores');
        expect(dialogText()).toBe('Pega la convocatoria primero.');
        await answer('Aceptar');
        $('#callup-input').value = 'texto';
        click('button', 'Reconocer jugadores');
        await vi.waitFor(() => expect($('.chip')).not.toBeNull());

        click('button', 'Crear convocatoria');
        expect(dialogText()).toBe('Hay 1 jugador(es) sin resolver: x.\n¿Continuar igualmente?');
        await answer('Volver');
        click('.chip', 'Bea');
        click('.skip-link', 'No incluir');
        click('button', 'Crear convocatoria');
        expect(dialogText()).toBe('Necesitas al menos 2 jugadores reconocidos para crear la convocatoria.');
        expect(requests.map(([route]) => route)).not.toContain('POST /api/meetups');
    });

    it('refuses a player named twice until each one is there once', async () => {
        const row = (raw, n, name) => ({ raw, player_id: `p${n}`, name, candidates: [] });
        const requests = await open({
            'GET /api/players': PLAYERS,
            'POST /api/callups/parse': {
                date: DATE,
                titulars: [row('ana', 1, 'Ana'), row('bea', 2, 'Bea'), row('anaa', 1, 'Ana')],
                reserves: [row('bea', 2, 'Bea')],
            },
            'POST /api/meetups': ROSTER,
        });
        click('button', 'Pegar convocatoria');
        $('#callup-input').value = 'texto';
        click('button', 'Reconocer jugadores');
        await vi.waitFor(() => expect($('.chip')).not.toBeNull());
        const labels = () => [...document.querySelectorAll('.chip-label')]
            .map(el => el.textContent);
        // The reserve left out does not count.
        expect(labels()).toEqual(['= Ana', '✓ Bea', '= Ana', 'Bea']);

        click('button', 'Crear convocatoria');
        expect(dialogText()).toContain('Jugador(es) repetido(s): Ana.');
        await answer('Aceptar');
        expect(requests.map(([route]) => route)).not.toContain('POST /api/meetups');

        click('.chip.excl', 'Bea');
        expect(labels()).toEqual(['= Ana', '= Bea', '= Ana', '= Bea']);
        click('.chip', 'Bea');
        click('.skip-link', 'No incluir');
        document.querySelectorAll('.chip')[2].click();
        type('#search-2', 'car');
        click('.cand-item', 'Carla');
        expect(labels()).toEqual(['✓ Ana', 'Bea', '✓ Carla', '✓ Bea']);
        click('button', 'Crear convocatoria');
        await vi.waitFor(() => expect($('#roster-text')).not.toBeNull());
        expect(requests).toContainEqual(['POST /api/meetups',
            { date: DATE, player_ids: ['p1', 'p3', 'p2'] }]);
    });

    it('opens the next meetup or creates one by hand', async () => {
        const requests = await open({
            'POST /api/meetups/next': ROSTER,
            'POST /api/meetups': body => ({ ...ROSTER, date: body.date, players: [] }),
            [`PATCH ${meetupPath('2026-12-09T21:00')}`]: body => ({
                ...ROSTER, date: '2026-12-09T21:00', players: [], ...body,
            }),
        });
        click('button', 'Nueva convocatoria');
        expect($('#create-time-input').value).toBe('20:00');
        expect($('#create-location-input').value).toBe('Campo');
        type('#create-time-input', '8pm');
        $('#create-location-input').value = 'Parque';
        click('button', 'Crear');
        expect(dialogText()).toBe('Hora inválida. Usa formato 24h HH:MM (ej. 20:00).');
        await answer('Aceptar');
        $('#create-date-input').value = '2026-12-09';
        $('#create-time-input').value = '21:00';
        click('button', 'Crear');
        await vi.waitFor(() => expect($('#roster-text')).not.toBeNull());
        expect($('#roster-text').textContent)
            .toBe('📅 *Convocatoria: 2026-12-09 21:00*\n📍 *Parque*');
        expect(requests).toContainEqual([`PATCH ${meetupPath('2026-12-09T21:00')}`,
            { location: 'Parque' }]);

        await startPage('../js/manage/main.js');
        await vi.waitFor(() => expect($('#step-paste')).not.toBeNull());
        click('button', 'Siguiente convocatoria');
        await vi.waitFor(() => expect($('#roster-text').textContent).toContain('Campo'));
    });

    it('creates a meetup at the club\'s hour and location, an emptied location kept', async () => {
        const requests = await open({
            'POST /api/meetups': body => ({ ...ROSTER, date: body.date, players: [] }),
        });
        click('button', 'Nueva convocatoria');
        $('#create-date-input').value = '2026-12-09';
        $('#create-location-input').value = ' ';
        click('button', 'Crear');
        await vi.waitFor(() => expect($('#roster-text')).not.toBeNull());
        expect($('#roster-text').textContent)
            .toBe('📅 *Convocatoria: 2026-12-09 20:00*\n📍 *Campo*');
        expect(requests).toContainEqual(['POST /api/meetups',
            { date: '2026-12-09T20:00', player_ids: [] }]);
        expect(requests.map(([route]) => route).filter(r => r.startsWith('PATCH'))).toEqual([]);
    });
});

describe('active meetup', () => {
    it('edits the date and location', async () => {
        const requests = await open({
            'GET /api/meetups/active': ROSTER,
            'GET /api/players': PLAYERS,
            [`PATCH ${meetupPath(DATE)}`]: body => ({ ...ROSTER, ...body }),
        });
        click('button', 'Editar');
        await vi.waitFor(() => expect($('.date-badge-btn')).not.toBeNull());
        expect($('.date-badge-btn').textContent).toContain('2026-12-02 20:00 · Campo');
        click('.date-badge-btn');
        await vi.waitFor(() => expect($('#edit-date-input')).not.toBeNull());
        $('#edit-location-input').value = '';
        click('button', 'Guardar');
        expect(dialogText()).toBe('Completa fecha, hora y ubicación.');
        await answer('Aceptar');
        $('#edit-date-input').value = '2026-12-03';
        $('#edit-time-input').value = '21:30';
        $('#edit-location-input').value = 'Pista 2';
        click('button', 'Guardar');
        await vi.waitFor(() => expect($('.date-badge-btn')).not.toBeNull());
        expect($('.date-badge-btn').textContent).toContain('2026-12-03 21:30 · Pista 2');
        expect(requests.at(-1)).toEqual([`PATCH ${meetupPath(DATE)}`,
            { date: '2026-12-03T21:30', location: 'Pista 2' }]);
        click('button', 'Cancelar edición');
        expect($('#roster-text').textContent).toContain('2026-12-03 21:30');
    });

    it('edits the roster: removes and adds players', async () => {
        const requests = await open({
            'GET /api/meetups/active': ROSTER,
            'GET /api/players': PLAYERS,
            'POST /api/meetups': body => ({ ...ROSTER, players: body.player_ids.map(
                id => PLAYERS.find(p => p.id === id),
            ) }),
        });
        click('button', 'Editar');
        await vi.waitFor(() => expect($('#teams-edit-panel')).not.toBeNull());
        $('.edit-chip:nth-child(3) .remove-btn').click();
        click('button', 'Añadir');
        type('#edit-add-search', 'e');
        expect([...document.querySelectorAll('#edit-add-results .cand-item')]
            .map(el => el.textContent)).toEqual(['Bea', 'Eva']);
        click('#edit-add-results .cand-item', 'Eva');
        click('button', 'Guardar convocatoria');
        await vi.waitFor(() => expect($('#roster-text')).not.toBeNull());
        expect(requests.at(-1)).toEqual(['POST /api/meetups',
            { date: DATE, player_ids: ['p1', 'p3', 'p4', 'p5'] }]);
    });

    it('changes capacity and the substitute search', async () => {
        const requests = await open({
            'GET /api/meetups/active': ROSTER,
            [`PATCH ${meetupPath(DATE)}`]: body => ({ ...ROSTER, capacity: body.capacity }),
            [`PUT ${meetupPath(DATE)}/substitute-search`]: { ...ROSTER, substituteSearch: true },
        });
        click('button', 'Capacidad');
        $('dialog input').value = '1';
        await answer('Guardar');
        expect(dialogText()).toBe('La capacidad debe ser un número entero de al menos 2.');
        await answer('Aceptar');
        click('button', 'Capacidad');
        $('dialog input').value = '12';
        await answer('Guardar');
        await vi.waitFor(() => expect(current()).toContain('Convocados: 4/12'));
        click('button', 'Buscar suplentes');
        await vi.waitFor(() => expect(current()).toContain('Buscando suplentes: 4/10'));
        expect(requests.map(([route]) => route)).toContain(
            `PUT ${meetupPath(DATE)}/substitute-search`,
        );
    });

    it('edits teams: moves a player, blocks uneven teams, saves goalkeepers', async () => {
        const requests = await open({
            'GET /api/meetups/active': { ...ROSTER, teams: TEAMS },
            'GET /api/players': PLAYERS,
            [`PUT ${meetupPath(DATE)}/teams`]: { ...ROSTER, teams: TEAMS },
        });
        click('button', 'Editar');
        await vi.waitFor(() => expect($('#teams-edit-panel')).not.toBeNull());
        // Ana, the Red goalkeeper, moves to Blue: Red loses its goalkeeper.
        click('.edit-chip button', '→ Blue');
        expect($('.load-warning').textContent).toContain('no pueden diferir en más de 1');
        expect($('#teams-edit-panel .btn-primary').disabled).toBe(true);
        // Red, now Carla, Dani and Ana, keeps Blue's goalkeeper Dani and sends Carla back.
        click('button', 'Red ↔ Blue');
        expect($('select[data-team="A"]').value).toBe('p4');
        click('.edit-chip button', '→ Blue');
        const select = $('select[data-team="A"]');
        select.value = 'p1';
        select.dispatchEvent(new Event('change'));
        click('button', 'Guardar equipos');
        await vi.waitFor(() => expect($('#team-cards')).not.toBeNull());
        expect(requests.at(-1)).toEqual([`PUT ${meetupPath(DATE)}/teams`, {
            team_a_ids: ['p4', 'p1'], team_b_ids: ['p2', 'p3'],
            team_a_goalkeeper_id: 'p1', team_b_goalkeeper_id: null,
        }]);
    });

    it('cancels a meetup after confirmation', async () => {
        const requests = await open({
            'GET /api/meetups/active': ROSTER, 'DELETE /api/meetups/active': {},
        });
        click('button', 'Cancelar partido');
        await answer('Volver');
        expect(requests.map(([route]) => route)).not.toContain('DELETE /api/meetups/active');
        click('button', 'Cancelar partido');
        await answer('Cancelar partido');
        await vi.waitFor(() => expect($('#step-paste')).not.toBeNull());
        expect(requests).toContainEqual(['DELETE /api/meetups/active', undefined]);
    });

    it('closes a triangular', async () => {
        const requests = await open({
            'GET /api/meetups/active': { ...ROSTER, teams: TRIANGULAR },
            'POST /api/meetups/active/close': {},
        });
        click('button', 'Cerrar triangular');
        await answer('Cerrar triangular');
        await vi.waitFor(() => expect($('#step-paste')).not.toBeNull());
        expect(requests.map(([route]) => route)).toContain('POST /api/meetups/active/close');
    });

    it('destroys teams back to the roster, and hides it once results exist', async () => {
        await open({
            'GET /api/meetups/active': { ...ROSTER, teams: TEAMS },
            [`DELETE ${meetupPath(DATE)}/teams`]: ROSTER,
        });
        click('button', 'Destruir equipos');
        await answer('Destruir equipos');
        await vi.waitFor(() => expect($('#roster-text')).not.toBeNull());

        await open({ 'GET /api/meetups/active': {
            ...ROSTER, teams: { ...TEAMS, hasRecordedResults: true },
        } });
        expect(buttons()).not.toContain('Destruir equipos');
        expect(buttons()).not.toContain('Cancelar partido');
        expect(buttons()).not.toContain('Copiar link partido');
    });

    it('shows the match link as a QR code to scan or copy', async () => {
        await open({ 'GET /api/meetups/active': {
            ...ROSTER, teams: { ...TEAMS, matchQr: '<svg id="qr"></svg>' },
        } });
        click('button', 'Mostrar QR partido');
        expect(dialogText()).toBe('/match?date=x');
        expect($('dialog #qr')).not.toBeNull();
        await answer('Copiar link partido');
        await vi.waitFor(() => expect(clipboard).toEqual(['/match?date=x']));
    });

    it('explains why another device cannot open a local match link', async () => {
        await open({ 'GET /api/meetups/active': {
            ...ROSTER, teams: { ...TEAMS, matchQrProblem: 'local' },
        } });
        click('button', 'Mostrar QR partido');
        expect(dialogText()).toContain('core.base_url apunta a esta máquina');
        expect($('dialog svg')).toBeNull();
    });

    it('shares the match from the Android app alone', async () => {
        await open({ 'GET /api/meetups/active': { ...ROSTER, teams: TEAMS } });
        expect($('.share-toggle')).toBeNull();
        stopPage();

        const setSharing = vi.fn();
        vi.stubGlobal('PyBallApp', { sharing: () => false, setSharing });
        await open({ 'GET /api/meetups/active': {
            ...ROSTER, teams: { ...TEAMS, matchQrProblem: 'local' },
        } });
        const box = $('.share-toggle input');
        expect(box.checked).toBe(false);
        box.click();
        expect(setSharing).toHaveBeenCalledWith(true);
        expect(box.disabled).toBe(true);
        click('button', 'Mostrar QR partido');
        expect(dialogText()).toContain('activa antes Compartir el partido en esta red');
    });
});

describe('convocatorias tab', () => {
    const COLORS = [
        { name: 'Red', color: '#b91c1c', colorText: '#fff1f2' }, { name: 'Blue', color: '#1d4ed8', colorText: '#fff' },
    ];
    const closed = (date, location) => ({
        date, location, players: 4, teams: COLORS,
        rounds: [{ teams: [0, 1], score: [3, 2], goals: [] }],
    });
    const summary = date => `GET /api/matches/${encodeURIComponent(date)}/summary`;

    it('lists closed meetups with their score and expands one into its result', async () => {
        await open({
            'GET /api/meetups/closed': [closed(DATE, 'Campo'), closed('2026-11-25T20:00', 'Pista')],
            [summary(DATE)]: { message: 'Red 3 - 2 Blue' },
        });
        click('.tab-btn', 'Historial');
        await vi.waitFor(() => expect(document.querySelectorAll('.history-row')).toHaveLength(2));
        expect($('.history-result').textContent).toBe('3 – 2');
        click('.history-row', '2026-12-02');
        expect($('.team-tiles').textContent.replace(/\s+/g, ' ').trim()).toBe('Red 3 Blue 2');
        expect($('.history-row').getAttribute('aria-expanded')).toBe('true');
        click('button', 'Copiar texto');
        await vi.waitFor(() => expect(clipboard).toEqual(['Red 3 - 2 Blue']));
        click('.history-row', '2026-11-25');
        expect($('#history-detail-2026-12-02T20\\:00').innerHTML).toBe('');
        click('#history-detail-2026-11-25T20\\:00 button', 'Copiar texto');
        await vi.waitFor(() => expect(dialogText()).toBe('Error al cargar el resumen.'));
        expect(clipboard).toHaveLength(1);
    });

    it('shares the stats through the Android app when the page runs in it', async () => {
        const share = vi.fn();
        vi.stubGlobal('PyBallApp', { share });
        const url = `/api/matches/${encodeURIComponent(DATE)}`;
        await open({
            'GET /api/meetups/closed': [closed(DATE, 'Campo')],
            [`GET ${url}/summary`]: { message: 'Red 3 - 2 Blue' },
        });
        click('.tab-btn', 'Historial');
        await vi.waitFor(() => expect($('.history-row')).not.toBeNull());
        click('.history-row', '2026-12-02');
        click('.btn-primary[onclick^="shareStats"]');
        await vi.waitFor(() => expect(share).toHaveBeenCalledWith(`${url}/stats.png`, 'Red 3 - 2 Blue'));
    });

    it('says when there is no history', async () => {
        await open({ 'GET /api/meetups/closed': [] });
        click('.tab-btn', 'Historial');
        await vi.waitFor(() => expect($('#history-content').textContent)
            .toBe('Aún no hay convocatorias cerradas.'));
    });
});

describe('jugadores tab', () => {
    const SQUAD = [
        { id: 'p1', name: 'Zoe', group: 'regular', position: 'portero' },
        { id: 'p2', name: 'Ana', group: 'substitute', position: null },
        { id: 'p3', name: 'Bruno', group: 'regular', position: 'defensa' },
    ];
    const rows = () => [...document.querySelectorAll('#player-list .edit-chip')]
        .map(el => el.textContent.replace(/\s+/g, ' ').trim());

    it('adds one regular per non-empty line, skipping names already in the club', async () => {
        const requests = await open({
            'GET /api/players': [{ id: 'p1', name: 'Ana', group: 'substitute' }],
            'POST /api/players': body => ({ id: `n-${body.name}`, ...body }),
        });
        click('.tab-btn', 'Jugadores');
        await vi.waitFor(() => expect($('#player-list')).not.toBeNull());
        click('button', 'Añadir varios');
        $('#bulk-names').value = ' Bea \n\nana\nCarla\n';
        click('button', 'Añadir como titulares');
        await vi.waitFor(() => expect($('#bulk-result')).not.toBeNull());
        const posts = requests.filter(([route]) => route === 'POST /api/players').map(([, body]) => body);
        expect(posts).toEqual([
            { name: 'Bea', group: 'regular', position: null, skill: null },
            { name: 'Carla', group: 'regular', position: null, skill: null },
        ]);
        expect($('#bulk-result').textContent).toBe('Añadidos 2, omitidos 1 (ya están en el club)');
        expect($('#player-count-label').textContent).toBe('Jugadores (3)');
    });

    it('lists regulars first, filters, creates, edits and deletes', async () => {
        const requests = await open({
            'GET /api/players': SQUAD,
            'POST /api/players': body => ({ id: 'p9', ...body }),
            'PATCH /api/players/p3': body => ({ id: 'p3', ...body }),
            'DELETE /api/players/p2': {},
        });
        click('.tab-btn', 'Jugadores');
        await vi.waitFor(() => expect($('#player-list')).not.toBeNull());
        expect($('#player-count-label').textContent).toBe('Jugadores (3)');
        expect(rows()).toEqual([
            'Bruno Titular · Defensa', 'Zoe Titular · Portero',
            'Ana Suplente · —',
        ]);
        type('#player-search', ' BRU ');
        expect(rows()).toEqual(['Bruno Titular · Defensa']);
        type('#player-search', '');

        click('button', 'Nuevo jugador');
        click('#create-position .pill', 'Delantero');
        click('button', 'Crear');
        expect(dialogText()).toBe('El nombre no puede estar vacío.');
        await answer('Aceptar');
        $('#create-name').value = 'Carmen';
        click('button', 'Crear');
        await vi.waitFor(() => expect($('#player-count-label').textContent)
            .toBe('Jugadores (4)'));
        expect(requests.at(-1)).toEqual(['POST /api/players',
            { name: 'Carmen', group: 'substitute', position: 'delantero', skill: null }]);

        $('.menu-btn[data-pid="p3"]').click();
        expect($('.menu-btn[data-pid="p3"]').getAttribute('aria-expanded')).toBe('true');
        $('#player-list .edit-btn[data-pid="p3"]').click();
        click('#edit-group .pill', 'Suplente');
        click('#edit-position .pill', 'Ninguna');
        click('#edit-skill .pill', '4');
        click('button', 'Guardar');
        await vi.waitFor(() => expect(rows()).toContain('Bruno Suplente · — · 4/5'));

    });

    describe('deleting', () => {
        const deletes = requests => requests.filter(([route]) => route.startsWith('DELETE'));
        const remove = id => {
            $(`.menu-btn[data-pid="${id}"]`).click();
            $(`.remove-btn[data-pid="${id}"]`).click();
        };
        const start = async routes => {
            vi.useFakeTimers({ shouldAdvanceTime: true });
            const requests = await open({ 'GET /api/players': SQUAD, ...routes });
            click('.tab-btn', 'Jugadores');
            await vi.waitFor(() => expect($('#player-list')).not.toBeNull());
            return requests;
        };

        it('hides the row at once and sends the delete when its Undo expires', async () => {
            const requests = await start({ 'DELETE /api/players/p2': {} });
            remove('p2');
            expect(rows()).toEqual(['Bruno Titular · Defensa', 'Zoe Titular · Portero']);
            expect($('#player-count-label').textContent).toBe('Jugadores (2)');
            expect($('.toast').textContent).toBe('Borrado: AnaDeshacer');
            expect(dialogText()).toBe('');
            await vi.advanceTimersByTimeAsync(5900);
            expect(deletes(requests)).toEqual([]);
            await vi.advanceTimersByTimeAsync(200);
            expect(deletes(requests)).toEqual([['DELETE /api/players/p2', undefined]]);
            expect($('.toast')).toBeNull();
        });

        it('brings the player back on Undo and never sends the delete', async () => {
            const requests = await start({ 'DELETE /api/players/p2': {} });
            remove('p2');
            click('.toast button', 'Deshacer');
            expect(rows()).toContain('Ana Suplente · —');
            expect($('.toast')).toBeNull();
            await vi.advanceTimersByTimeAsync(10000);
            expect(deletes(requests)).toEqual([]);
        });

        it('sends a pending delete at once when another player is deleted', async () => {
            const requests = await start({ 'DELETE /api/players/p2': {}, 'DELETE /api/players/p3': {} });
            remove('p2');
            remove('p3');
            await vi.waitFor(() => expect(deletes(requests)).toEqual([['DELETE /api/players/p2', undefined]]));
            expect($('.toast').textContent).toBe('Borrado: BrunoDeshacer');
        });

        it('sends the pending delete when the page is left', async () => {
            const requests = await start({ 'DELETE /api/players/p2': {} });
            remove('p2');
            window.dispatchEvent(new Event('pagehide'));
            expect(deletes(requests)).toEqual([['DELETE /api/players/p2', undefined]]);
            await vi.advanceTimersByTimeAsync(10000);
            expect(deletes(requests)).toHaveLength(1);
        });

        it('brings the player back when the delete is refused', async () => {
            await start({ 'DELETE /api/players/p2': () => { throw reply(500, { code: 'boom' }); } });
            remove('p2');
            await vi.advanceTimersByTimeAsync(6000);
            await vi.waitFor(() => expect(dialogText()).not.toBe(''));
            expect(rows()).toContain('Ana Suplente · —');
        });
    });

    it('shows a load error and alerts on a refused change', async () => {
        await open({ 'GET /api/players': () => { throw reply(500, {}); } });
        click('.tab-btn', 'Jugadores');
        await vi.waitFor(() => expect($('#tab-players').textContent)
            .toBe('Error al cargar jugadores.'));

        serveApi({
            'GET /api/players': SQUAD,
            'POST /api/players': () => { throw reply(409, { code: 'player_name_taken', params: { name: 'Ana' } }); },
        });
        await window.loadPlayers();
        click('button', 'Nuevo jugador');
        $('#create-name').value = 'Ana';
        click('button', 'Crear');
        await vi.waitFor(() => expect(dialogText())
            .toBe('Error al crear jugador: Ya existe un jugador llamado "Ana".'));
    });
});

describe('estadísticas tab', () => {
    const line = (id, name, wins, goals, assists, delta) => ({
        player_id: id, name, matches_played: wins + 1, wins, draws: 0, losses: 1, points: wins * 3,
        goals, assists, own_goals: 0, points_rank_delta: delta, goals_rank_delta: null,
        assists_rank_delta: null,
    });
    const scope = (scopeName, players) => ({
        scope: scopeName, latest_match_date: '2026-12-09T20:00:00', players,
        chemistry: [{ scorer_id: 'p1', scorer_name: 'Ana', assistant_id: 'p2', assistant_name: 'Bea', count: 2 }],
        winning_pairs: [{ player_a_id: 'p1', player_a_name: 'Ana', player_b_id: 'p2', player_b_name: 'Bea', count: 3 }],
    });
    const SEASON = scope('season', [line('p1', 'Ana', 2, 3, 0, 1), line('p2', 'Bea', 1, 0, 2, -1)]);
    const ALL_TIME = scope('alltime', [line('p2', 'Bea', 5, 1, 4, 0), line('p1', 'Ana', 4, 6, 0, null)]);
    const REPLY = { seasons: [2026, 2025], season: 2026, season_stats: SEASON, all_time: ALL_TIME };
    // Each table as its rows, the cells of a row joined by a space.
    const tables = () => [...document.querySelectorAll('#tab-stats .stats-table')].map(table =>
        [...table.rows].map(row => [...row.cells].map(c => c.textContent.trim()).join(' ').trim()).join('|'));
    const text = el => el.textContent.replace(/\s+/g, ' ').trim();
    const chips = () => [...document.querySelectorAll('.season-chip')].map(text);
    const pressed = () => text($('.season-chip[aria-pressed="true"]'));
    const lists = selector => [...document.querySelectorAll(`${selector} li`)].map(text);
    const leaders = () => [...document.querySelectorAll('.leader-card')].map(text);

    it('names a tie on a leader card by its count', async () => {
        const tied = scope('season', [line('p1', 'Ana', 2, 3, 0, null), line('p2', 'Bea', 2, 3, 0, null), line('p3', 'Carla', 2, 1, 0, null)]);
        await open({ 'GET /api/stats': { ...REPLY, season_stats: tied } });
        click('.tab-btn', 'Estadísticas');
        await vi.waitFor(() => expect($('#stats-season')).not.toBeNull());
        expect(leaders()).toEqual(['Más puntos Ana +2 6', 'Máx. goleador Ana +1 3']);
    });

    it('shows the season and, on pick, a past season or all time, with no request for all time', async () => {
        const past = scope('season', [line('p3', 'Carla', 1, 1, 1, null)]);
        const requests = await open({
            'GET /api/stats': REPLY,
            'GET /api/stats?season=2025': { ...REPLY, season: 2025, season_stats: past },
        });
        click('.tab-btn', 'Estadísticas');
        await vi.waitFor(() => expect($('#stats-season')).not.toBeNull());
        expect(chips()).toEqual(['2026-27', '2025-26', 'Histórico']);
        expect(pressed()).toBe('2026-27');
        expect(tables()[0]).toContain('1 ▲ Ana 3 2 0 1 3 0 6');
        expect(tables()[0]).toContain('2 ▼ Bea 2 1 0 1 0 2 3');
        expect([...document.querySelectorAll('.standings tr.top')]).toHaveLength(2);
        expect(lists('.bar-list')).toEqual(['Ana 3', 'Bea 2']);
        expect(lists('.pair-list')).toEqual(['AB AnaBea2', 'AB AnaBea3']);
        expect(leaders()).toEqual(['Más puntos Ana 6', 'Máx. goleador Ana 3', 'Máx. asistente Bea 2']);
        click('.season-chip', '2025-26');
        await vi.waitFor(() => expect(tables()[0]).toContain('Carla'));
        expect(pressed()).toBe('2025-26');
        click('.season-chip', 'Histórico');
        expect(tables()[0]).toContain('1 – Bea 6 5 0 1 1 4 15');
        expect(requests.filter(([route]) => route.startsWith('GET /api/stats'))).toHaveLength(2);
    });

    it('opens a card in place of a row in Players, one at a time', async () => {
        const requests = await open({
            'GET /api/players': [
                { id: 'p1', name: 'Ana', group: 'regular' }, { id: 'p9', name: 'Nuevo', group: 'regular' },
            ],
            'GET /api/stats': REPLY,
            'GET /api/stats?season=2025': { ...REPLY, season: 2025, season_stats: scope('season', [line('p1', 'Ana', 1, 1, 1, null)]) },
        });
        const card = root => [...document.querySelectorAll(`${root} .edit-panel tr`)]
            .map(row => [...row.cells].map(c => c.textContent.trim()).join(' '));
        click('.tab-btn', 'Jugadores');
        await vi.waitFor(() => expect($('#player-list')).not.toBeNull());
        click('.menu-btn[data-pid="p1"]');
        click('#player-list .card-btn[data-pid="p1"]');
        await vi.waitFor(() => expect($('#player-list .edit-panel')).not.toBeNull());
        expect($('#player-list .edit-panel .chip-primary').textContent).toBe('Ana');
        expect(card('#player-list')).toEqual([
            ' PJ G E P Gol Ast Pts', '2026-27 3 2 0 1 3 0 6', '2025-26 2 1 0 1 1 1 3', 'Histórico 5 4 0 1 6 0 12',
        ]);
        expect($('#player-list .menu-btn[data-pid="p1"]')).toBeNull();
        click('#player-list .edit-panel button', 'Cerrar');
        expect($('#player-list .edit-panel')).toBeNull();
        click('.menu-btn[data-pid="p9"]');
        click('#player-list .card-btn[data-pid="p9"]');
        await vi.waitFor(() => expect($('#player-list .edit-panel')).not.toBeNull());
        expect(card('#player-list').slice(1)).toEqual([
            '2026-27 0 0 0 0 0 0 0', '2025-26 0 0 0 0 0 0 0', 'Histórico 0 0 0 0 0 0 0',
        ]);
        click('.menu-btn[data-pid="p1"]');
        click('#player-list .edit-btn[data-pid="p1"]');
        expect($('#player-list .stats-table')).toBeNull();
        expect(requests.filter(([route]) => route === 'GET /api/stats')).toHaveLength(2);
        expect(requests.filter(([route]) => route === 'GET /api/stats?season=2025')).toHaveLength(2);
    });

    it('shows the latest five seasons on a card and the older ones on request', async () => {
        const years = [2026, 2025, 2024, 2023, 2022, 2021, 2020];
        const routes = { 'GET /api/players': [{ id: 'p1', name: 'Ana', group: 'regular' }] };
        for (const year of years) {
            routes[`GET /api/stats${year === 2026 ? '' : `?season=${year}`}`] = {
                ...REPLY, seasons: years, season: year, season_stats: scope('season', [line('p1', 'Ana', 1, 0, 0, null)]),
            };
        }
        const requests = await open(routes);
        const labels = () => [...document.querySelectorAll('#player-list .edit-panel tr')]
            .map(row => row.cells[0].textContent).slice(1);
        click('.tab-btn', 'Jugadores');
        await vi.waitFor(() => expect($('#player-list')).not.toBeNull());
        click('.menu-btn');
        click('#player-list .card-btn');
        await vi.waitFor(() => expect($('#player-list .edit-panel')).not.toBeNull());
        expect(labels()).toEqual(['2026-27', '2025-26', '2024-25', '2023-24', '2022-23', 'Histórico']);
        expect(requests.some(([route]) => route.endsWith('2021'))).toBe(false);
        click('#player-list .edit-panel button', 'Todas (+2)');
        await vi.waitFor(() => expect(labels()).toHaveLength(8));
        expect(labels().slice(5)).toEqual(['2021-22', '2020-21', 'Histórico']);
        expect($('#player-list .edit-panel').textContent).not.toContain('Todas');
    });

    it('draws the scorers and assisters side by side, with nothing to tap', async () => {
        await open({ 'GET /api/stats': REPLY });
        click('.tab-btn', 'Estadísticas');
        await vi.waitFor(() => expect($('#stats-season')).not.toBeNull());
        const halves = [...document.querySelectorAll('.stats-halves > div')].slice(0, 2);
        expect(halves.map(h => h.querySelector('.step-label').textContent)).toEqual(['Máximos goleadores', 'Máximos asistentes']);
        expect($('#tab-stats button:not(.help-btn):not(.season-chip)')).toBeNull();
    });

    it('says so when no meetup has finished, and has its help panel', async () => {
        await open({ 'GET /api/stats': { seasons: [], season: null, season_stats: SEASON, all_time: ALL_TIME } });
        click('.tab-btn', 'Estadísticas');
        await vi.waitFor(() => expect($('#tab-stats').textContent).toContain('Aún no hay convocatorias terminadas.'));
        expect($('#stats-season')).toBeNull();
        click('#tab-stats .help-btn');
        expect($('#help-stats').hidden).toBe(false);
        expect($('#help-stats a').href).toContain('pages.es.md#estad');
    });
});
