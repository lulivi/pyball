// /match end to end over jsdom: the real page, a stubbed API, user clicks, fake clocks.

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { useMessages } from '../messages.js';
import { click, loadPage, reply, serveApi, startPage, stopPage } from '../page.js';

const DATE = '2026-12-02T20:00';
const RESULT = `/api/matches/${encodeURIComponent(DATE)}/result`;
const FRESH_URL = `/match?date=${DATE}&teamA=Ana,Bea&teamB=Carla,Dani&nameA=Red&nameB=Blue`
    + '&colorA=%23f00&colorTextA=%23fff&colorB=%2300f&colorTextB=%23000';
const ACTIVE = {
    date: DATE, nameA: 'Red', nameB: 'Blue', teamA: ['Ana', 'Bea'], teamB: ['Carla', 'Dani'],
    colorA: '#f00', colorTextA: '#fff', colorB: '#00f', colorTextB: '#000',
};
const GOAL = { type: 'gol', scorer: 'Ana', assistant: 'Bea', team: 'A', timestamp: '20:05' };
const STATE_KEY = 'pyball_current_match';
const TEAMS_KEY = 'pyball_teams';

const $ = selector => document.querySelector(selector);
const texts = selector => [...document.querySelectorAll(selector)]
    .map(el => el.textContent.trim());
const score = () => texts('.score-number');
const saved = key => JSON.parse(localStorage.getItem(key));
const flush = () => vi.advanceTimersByTimeAsync(0);

beforeEach(async () => {
    await useMessages('es');
    vi.useFakeTimers();
    vi.setSystemTime(Date.UTC(2026, 11, 2, 20, 10));
});

afterEach(() => {
    stopPage();
    vi.useRealTimers();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
    localStorage.clear();
    document.documentElement.removeAttribute('style');
});

async function open(url, routes = {}) {
    loadPage('match', url);
    const requests = serveApi(routes);
    await startPage('../js/match/main.js');
    await flush();
    return requests;
}

// Pick `name` in the select of `field` of the goal whose ⋮ panel is open.
function choose(field, name) {
    const select = $(`select[data-field="${field}"]`);
    select.value = name;
    select.dispatchEvent(new Event('change'));
}

function save(state, teams = ACTIVE) {
    localStorage.setItem(STATE_KEY, JSON.stringify(state));
    localStorage.setItem(TEAMS_KEY, JSON.stringify({ ...teams, meetupDate: teams.date }));
}

describe('a fresh match from the URL', () => {
    it('starts from the URL teams and saves them for offline use', async () => {
        const requests = await open(FRESH_URL);
        expect($('.match-date').textContent).toBe('2026-12-02 20:00');
        expect(texts('.team-name')).toEqual(['Red', 'Blue']);
        expect(texts('.player-btn')).toEqual(['Ana', 'Bea', 'Carla', 'Dani']);
        expect(document.documentElement.style.getPropertyValue('--color-light')).toBe('#f00');
        expect(saved(TEAMS_KEY)).toMatchObject({ teamB: ['Carla', 'Dani'], colorB: '#00f' });
        expect(saved(STATE_KEY).events).toEqual([]);
        expect(requests.map(([route]) => route)).toEqual(['GET /api/settings']);
    });

    it('scores goals, own goals and cancels a half-picked one', async () => {
        await open(FRESH_URL);
        click('.player-btn', 'Ana');
        click('.player-btn', 'Bea');
        click('.player-btn', 'Carla');
        click('.player-btn', 'Sin asistente');
        click('.player-btn', 'Dani');
        click('.own-goal-btn');
        click('.player-btn', 'Bea');
        click('.cancel-full-btn');
        expect(score()).toEqual(['2', '1']);
        expect($('.instruction').textContent).toBe('¿Quién ha marcado gol?');
        expect(saved(STATE_KEY).events.map(e => [e.scorer, e.assistant, e.team, !!e.is_own_goal]))
            .toEqual([
                ['Dani', null, 'A', true], ['Carla', null, 'B', false], ['Ana', 'Bea', 'A', false],
            ]);
    });

    it('undoes the last goal, then the one before, keeping a scorer being picked', async () => {
        await open(FRESH_URL);
        for (const name of ['Ana', 'Bea', 'Carla', 'Dani', 'Bea']) click('.player-btn', name);
        expect(score()).toEqual(['1', '1']);
        click('.undo-btn');
        expect(score()).toEqual(['1', '0']);
        expect($('.instruction').textContent).toBe('Bea marcó — ¿quién asistió?');
        click('.undo-btn');
        expect(saved(STATE_KEY).events).toEqual([]);
        expect($('.undo-btn')).toBeNull();
    });

    it('scores and corrects goals of players named with quotes and HTML', async () => {
        const names = ["D'Angelo", 'Say "hi"', '<b>Tom</b> & Co'];
        await open(`/match?date=${DATE}&teamA=${encodeURIComponent(names.slice(0, 2).join(','))}`
            + `&teamB=${encodeURIComponent(names[2])}&nameA=Red&nameB=Blue`);
        expect(texts('.player-btn')).toEqual(names);
        click('.player-btn', "D'Angelo");
        click('.player-btn', 'Say "hi"');
        click('.tab-btn', 'Resultados');
        click('.menu-btn');
        choose('scorer', 'Say "hi"');
        expect(saved(STATE_KEY).events.map(e => [e.scorer, e.assistant]))
            .toEqual([['Say "hi"', null]]);
    });

    it('corrects, deletes and saves events, then shows the next round', async () => {
        const requests = await open(FRESH_URL, {
            [`POST ${RESULT}`]: {
                next_round: { ...ACTIVE, nameA: 'Green', teamA: ['Eva', 'Fran'] },
            },
        });
        click('.player-btn', 'Ana');
        click('.player-btn', 'Bea');
        click('.player-btn', 'Carla');
        click('.player-btn', 'Dani');
        click('.tab-btn', 'Resultados');

        click('.event-log.team-b .menu-btn');
        choose('scorer', 'Dani');
        // The new scorer was the assistant: the goal loses its assistant.
        expect(texts('.event-log.team-b .event-text > *')).toEqual(['Dani', 'Sin asistente']);
        click('.event-log.team-a .menu-btn');
        choose('assistant', '');
        expect(texts('.event-log.team-a .event-text > *')).toEqual(['Ana', 'Sin asistente']);
        document.body.click();
        expect($('.goal-menu')).toBeNull();
        click('.event-log.team-b .menu-btn');
        click('.delete-btn');
        expect(document.querySelectorAll('.event-log.team-a, .event-log.team-b')).toHaveLength(1);

        click('#save-btn');
        expect($('#save-btn').textContent).toBe('Pulsa otra vez para guardar el partido');
        await vi.advanceTimersByTimeAsync(4000);
        expect($('#save-btn').textContent).toBe('Terminar y guardar el partido');
        click('#save-btn');
        click('#save-btn');
        await flush();
        expect(requests.at(-1)).toEqual([`POST ${RESULT}`, {
            finalScore: { A: 1, B: 0 },
            events: [{ ...GOAL, assistant: null, timestamp: expect.any(String) }],
        }]);
        click('.tab-btn', 'Jugadores');
        expect(texts('.team-name')).toEqual(['Green', 'Blue']);
        expect(score()).toEqual(['0', '0']);
        expect(saved(TEAMS_KEY).teamA).toEqual(['Eva', 'Fran']);
    });

    it('closes the match on the last save, and keeps it on a failed one', async () => {
        let up = false;
        await open(FRESH_URL, {
            [`POST ${RESULT}`]: () => {
                if (!up) throw reply(500, { code: 'internal_error', params: {} });
                return {};
            },
        });
        click('.tab-btn', 'Resultados');
        click('#save-btn');
        click('#save-btn');
        await flush();
        expect($('.save-error').textContent).toBe('Error del servidor: Error interno del servidor.');
        up = true;
        click('#save-btn');
        click('#save-btn');
        await flush();
        expect($('.success-banner').textContent).toBe('Partido guardado');
        expect([localStorage.getItem(STATE_KEY), localStorage.getItem(TEAMS_KEY)])
            .toEqual([null, null]);
    });

    it('reports a network failure on save', async () => {
        await open(FRESH_URL);
        vi.stubGlobal('fetch', vi.fn(async () => { throw new TypeError('offline'); }));
        click('.tab-btn', 'Resultados');
        click('#save-btn');
        click('#save-btn');
        await flush();
        expect($('.save-error').textContent)
            .toBe('Error de red. Revisa la conexión e inténtalo de nuevo.');
    });
});

describe('a saved match', () => {
    it('restores the saved events and refreshes the teams from the server', async () => {
        save({ events: [GOAL], activeTab: 'players', saving: true });
        const requests = await open('/match', {
            'GET /api/matches/active': { ...ACTIVE, nameB: 'Celeste' },
        });
        expect(requests.map(([route]) => route)).toContain('GET /api/matches/active');
        expect(texts('.team-name')).toEqual(['Red', 'Celeste']);
        expect(score()).toEqual(['1', '0']);
        expect(saved(STATE_KEY).saving).toBe(false);
    });

    it('drops the saved match once the server has none', async () => {
        save({ events: [GOAL] });
        await open('/match', {});
        expect($('.no-match-msg').textContent).toContain('No hay partido activo.');
        expect([localStorage.getItem(STATE_KEY), localStorage.getItem(TEAMS_KEY)])
            .toEqual([null, null]);
    });

    it('keeps a stale saved match on request', async () => {
        save({ events: [GOAL] }, { ...ACTIVE, date: '2026-11-25T20:00' });
        await open(FRESH_URL);
        expect($('.no-match-msg strong').textContent).toBe('2026-11-25 20:00');
        $('#stale-keep').click();
        expect($('.match-date').textContent).toBe('2026-11-25 20:00');
        expect(score()).toEqual(['1', '0']);
    });

    it('starts the URL match instead of a stale one on request', async () => {
        save({ events: [GOAL] }, { ...ACTIVE, date: '2026-11-25T20:00' });
        await open(FRESH_URL);
        $('#stale-fresh').click();
        expect($('.match-date').textContent).toBe('2026-12-02 20:00');
        expect(score()).toEqual(['0', '0']);
        expect(saved(TEAMS_KEY).meetupDate).toBe(DATE);
    });

    it('runs offline from the saved match', async () => {
        vi.spyOn(navigator, 'onLine', 'get').mockReturnValue(false);
        save({ events: [GOAL] });
        const requests = await open(`/match?date=${DATE}`);
        expect(requests.map(([route]) => route)).not.toContain('GET /api/matches/active');
        click('.player-btn', 'Carla');
        click('.player-btn', 'Dani');
        expect(score()).toEqual(['1', '1']);
        expect(saved(STATE_KEY).events).toHaveLength(2);
    });

    it('resumes a running timer muted until the next tap', async () => {
        save({
            events: [], activeTab: 'players', timerRunning: true, audioArmed: true,
            timerStartedAt: Date.now() - 60000, timerMinutes: 99,
        });
        await open('/match', { 'GET /api/matches/active': ACTIVE });
        expect($('.timer-pill').textContent).toBe('Sonido desactivado 14:00');
        document.body.click();
        expect($('.timer-pill').textContent).toBe('14:00');
    });
});

describe('no match yet', () => {
    it('waits offline, then loads the active match once online', async () => {
        const onLine = vi.spyOn(navigator, 'onLine', 'get').mockReturnValue(false);
        await open('/match', { 'GET /api/matches/active': ACTIVE });
        expect($('.no-match-msg').textContent).toContain('Sin conexión.');
        onLine.mockReturnValue(true);
        window.dispatchEvent(new Event('online'));
        await flush();
        expect(texts('.player-btn')).toEqual(['Ana', 'Bea', 'Carla', 'Dani']);
    });

    it('shows no match on 404 and retries on request', async () => {
        await open('/match');
        expect($('.no-match-msg').textContent).toContain('No hay partido activo.');
        serveApi({ 'GET /api/matches/active': ACTIVE });
        click('button', 'Reintentar');
        await flush();
        expect(saved(TEAMS_KEY).nameA).toBe('Red');
    });

    it('retries every 5 s while the server is unreachable', async () => {
        vi.stubGlobal('fetch', vi.fn(async () => { throw new TypeError('down'); }));
        loadPage('match', '/match');
        await startPage('../js/match/main.js');
        await flush();
        expect($('.no-match-msg').textContent).toBe('Conectando con el servidor...');
        await vi.advanceTimersByTimeAsync(15000);
        expect($('.no-match-msg').textContent).toBe('Está tardando más de lo esperado...');
        serveApi({ 'GET /api/matches/active': ACTIVE });
        await vi.advanceTimersByTimeAsync(5000);
        expect(texts('.team-name')).toEqual(['Red', 'Blue']);
    });

    it('does not retry once its token is refused', async () => {
        const requests = await open('/match', {
            'GET /api/matches/active': () => { throw reply(401, { code: 'unauthorized', params: {} }); },
        });
        await vi.advanceTimersByTimeAsync(60000);
        expect(requests.filter(([route]) => route === 'GET /api/matches/active')).toHaveLength(1);
        expect(document.body.textContent).toBe('Acceso no autorizado');
    });
});

describe('edit mode', () => {
    const URL = `/match?edit=1&date=${encodeURIComponent(DATE)}`;
    const EVENTS = `/api/matches/${encodeURIComponent(DATE)}`;

    it('loads the recorded events and saves a correction, never to localStorage', async () => {
        const requests = await open(URL, {
            [`GET ${EVENTS}/events`]: { ...ACTIVE, events: [GOAL] },
            [`PUT ${EVENTS}/result`]: {},
        });
        expect(texts('.tab-btn')).toEqual(['Jugadores', 'Resultados']);
        click('.tab-btn', 'Resultados');
        expect($('.edit-mode-banner')).not.toBeNull();
        click('#save-btn');
        click('#save-btn');
        await flush();
        expect(requests.at(-1)).toEqual([`PUT ${EVENTS}/result`, {
            events: [GOAL], finalScore: { A: 1, B: 0 },
        }]);
        expect($('.success-banner').textContent).toBe('Corrección guardada');
        expect(localStorage.getItem(STATE_KEY)).toBeNull();
    });

    it('shows no match without a date or when it cannot load', async () => {
        await open('/match?edit=1');
        expect($('.no-match-title')).not.toBeNull();
        await open(URL);
        expect($('.no-match-msg').textContent).toContain('No hay partido activo.');
    });
});

describe('tab bar', () => {
    const selected = () => texts('[role="tab"][aria-selected="true"]');
    const press = key => document.activeElement.dispatchEvent(
        new KeyboardEvent('keydown', { key, bubbles: true }));

    it('moves between tabs with the arrow keys, Home and End, keeping the focus', async () => {
        await open(FRESH_URL);
        expect(texts('[role="tab"]')).toEqual(['Tiempo', 'Jugadores', 'Resultados']);
        expect(selected()).toEqual(['Jugadores']);
        expect([...document.querySelectorAll('[role="tab"]')].map(tab => tab.tabIndex))
            .toEqual([-1, 0, -1]);
        $('[role="tab"][aria-selected="true"]').focus();
        for (const [key, tab] of [['ArrowRight', 'Resultados'], ['ArrowRight', 'Tiempo'],
            ['ArrowLeft', 'Resultados'], ['Home', 'Tiempo'], ['End', 'Resultados']]) {
            press(key);
            expect(selected()).toEqual([tab]);
            expect(document.activeElement.textContent).toBe(tab);
        }
        expect($('.save-btn')).not.toBeNull();
    });
});

describe('screen wake lock', () => {
    let locks;

    beforeEach(() => {
        locks = { held: 0 };
        navigator.wakeLock = {
            request: vi.fn(async () => {
                locks.held += 1;
                return { addEventListener() {}, release() { locks.held -= 1; } };
            }),
        };
    });

    afterEach(() => { delete navigator.wakeLock; });

    it('holds it while the match shows, timer or not, until it is saved', async () => {
        await open(FRESH_URL, { [`POST ${RESULT}`]: {} });
        await vi.advanceTimersByTimeAsync(3000);
        expect(locks.held).toBe(1);
        expect(navigator.wakeLock.request).toHaveBeenCalledTimes(1);
        click('.tab-btn', 'Tiempo');
        click('.timer-btn-start');
        click('.timer-btn-reset');
        await vi.advanceTimersByTimeAsync(1000);
        expect(locks.held).toBe(1);
        click('.tab-btn', 'Resultados');
        click('#save-btn');
        click('#save-btn');
        await vi.advanceTimersByTimeAsync(1000);
        expect($('.success-banner')).not.toBeNull();
        expect(locks.held).toBe(0);
    });

    it('leaves the screen alone with no match', async () => {
        await open('/match');
        await vi.advanceTimersByTimeAsync(2000);
        expect($('.no-match')).not.toBeNull();
        expect(navigator.wakeLock.request).not.toHaveBeenCalled();
    });

    it('leaves the screen alone while correcting a past match', async () => {
        await open(`/match?edit=1&date=${encodeURIComponent(DATE)}`, {
            [`GET /api/matches/${encodeURIComponent(DATE)}/events`]: { ...ACTIVE, events: [GOAL] },
        });
        await vi.advanceTimersByTimeAsync(2000);
        expect($('.tab-bar')).not.toBeNull();
        expect(navigator.wakeLock.request).not.toHaveBeenCalled();
    });
});

describe('timers', () => {
    it('counts down, flashes on each period and resets', async () => {
        await open(FRESH_URL);
        click('.tab-btn', 'Tiempo');
        for (const step of [0, 1, 1]) document.querySelectorAll('.timer-step')[step].click();
        expect(texts('.timer-step-value')[0]).toBe('7min');
        click('.timer-btn-start');
        expect($('#timer-countdown-value').textContent).toBe('7:00');
        await vi.advanceTimersByTimeAsync(2000);
        expect($('#timer-countdown-value').textContent).toBe('6:58');

        await vi.advanceTimersByTimeAsync(5 * 60000);
        click('.tab-btn', 'Jugadores');
        expect($('#timer-pill-time').textContent).toBe('1:58');
        await vi.advanceTimersByTimeAsync(118000);
        expect($('#timer-flash-overlay')).not.toBeNull();
        expect(saved(STATE_KEY).lastCycleFired).toBe(1);
        await vi.advanceTimersByTimeAsync(1200);
        expect($('#timer-flash-overlay')).toBeNull();

        click('.timer-pill');
        click('.timer-btn-reset');
        expect($('.timer-btn-start')).not.toBeNull();
    });

    it('warns once before the hour while the end warning is on', async () => {
        vi.setSystemTime(Date.UTC(2026, 11, 2, 20, 54));
        await open(FRESH_URL);
        click('.tab-btn', 'Tiempo');
        click('.switch');
        expect(texts('.timer-step-value')[1]).toBe('5min');
        await vi.advanceTimersByTimeAsync(59000);
        expect($('#timer-flash-overlay')).toBeNull();
        await vi.advanceTimersByTimeAsync(1000);
        expect($('#timer-flash-overlay')).not.toBeNull();
        expect(saved(STATE_KEY).hourWarnLastFired).toBe(Date.UTC(2026, 11, 2, 21));
        await vi.advanceTimersByTimeAsync(2000);
        expect($('#timer-flash-overlay')).toBeNull();
        click('.switch');
        expect($('.switch').getAttribute('aria-checked')).toBe('false');
    });

    it('waits for the next hour when the end warning is turned on within its minutes', async () => {
        vi.setSystemTime(Date.UTC(2026, 11, 2, 20, 57));
        await open(FRESH_URL);
        click('.tab-btn', 'Tiempo');
        click('.switch');
        const next = $('#hourwarn-next-time').textContent;
        expect(next.slice(-2)).toBe('55');
        await vi.advanceTimersByTimeAsync(57 * 60000);
        expect($('#timer-flash-overlay')).toBeNull();
        await vi.advanceTimersByTimeAsync(60000);
        expect($('#timer-flash-overlay')).not.toBeNull();
        expect($('#hourwarn-next-time').textContent).not.toBe(next);
    });

    it('covers an idle page with the clock and score until tapped', async () => {
        await open(FRESH_URL);
        click('.player-btn', 'Ana');
        click('.player-btn', 'Bea');
        await vi.advanceTimersByTimeAsync(20000);
        expect($('#idle-overlay .idle-minute').textContent)
            .toBe(String(new Date().getMinutes()).padStart(2, '0'));
        expect(texts('#idle-overlay .idle-goals')).toEqual(['1', '0']);
        $('#idle-overlay').click();
        expect($('#idle-overlay')).toBeNull();
    });
});
