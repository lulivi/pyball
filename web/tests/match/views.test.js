// The /match views over a set ctx and store; dates use the default `%Y-%m-%d %H:%M`.

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { useMessages } from '../messages.js';
import { ctx, store } from '../../js/match/state.js';
import {
    renderApp, renderIdleScreen, renderNoMatch, renderOffline, renderStaleMatchChoice,
} from '../../js/match/views.js';

const INITIAL = store.get();
const NOW = new Date(2026, 11, 2, 20, 17, 30).getTime();
const $ = selector => document.querySelector(selector);
const $$ = selector => [...document.querySelectorAll(selector)];
const texts = selector => $$(selector).map(el => el.textContent.trim());

const GOAL = { type: 'gol', scorer: 'Ana', assistant: 'Bea', team: 'A', timestamp: '20:05' };
const OWN_GOAL = {
    scorer: 'Dani', assistant: null, team: 'A', timestamp: '20:09', is_own_goal: true,
};

beforeEach(async () => {
    await useMessages('es');
    vi.useFakeTimers({ toFake: ['Date'] });
    vi.setSystemTime(NOW);
    document.body.innerHTML = '<div id="app"></div>';
    Object.assign(ctx, {
        teamA: ['Ana', 'Bea'], teamB: ['Carla', 'Dani'], nameA: 'Red', nameB: 'Blue',
        meetupDate: '2026-12-02T20:00', isEditMode: false,
    });
});

afterEach(() => {
    vi.useRealTimers();
    store.set(INITIAL);
});

function show(state) {
    store.set(state);
    renderApp();
}

describe('players tab', () => {
    it('shows the score and every player to pick a scorer', () => {
        show({ activeTab: 'players', events: [GOAL, OWN_GOAL, { ...GOAL, team: 'B' }] });
        expect($('.match-date').textContent).toBe('2026-12-02 20:00');
        expect(texts('.team-name')).toEqual(['Red', 'Blue']);
        expect(texts('.score-number')).toEqual(['2', '1']);
        expect($('.instruction').textContent).toBe('¿Quién ha marcado gol?');
        expect(texts('.player-btn')).toEqual(['Ana', 'Bea', 'Carla', 'Dani']);
        expect($('.btn-b').getAttribute('onclick')).toBe("selectPlayer(this.dataset.player, 'B')");
        expect($('.btn-b').dataset.player).toBe('Carla');
    });

    it('shows names with quotes and HTML as plain text', () => {
        Object.assign(ctx, {
            teamA: ["D'Angelo", 'Say "hi"'], teamB: ['<b>Tom</b> & Co'],
            nameA: '<i>Red</i>', nameB: 'A&B',
        });
        show({ activeTab: 'players', currentStep: 2, tempScorer: 'Say "hi"', tempScorerTeam: 'A' });
        expect(texts('.team-name')).toEqual(['<i>Red</i>', 'A&B']);
        expect($('.instruction').textContent).toBe('Say "hi" marcó — ¿quién asistió?');
        expect($$('.team-col:first-child .player-btn').map(b => [b.textContent, b.dataset.player]))
            .toEqual([["D'Angelo", "D'Angelo"], ['Sin asistente', undefined]]);
        expect($$('b, i')).toEqual([]);
    });

    it('asks for the assistant among the scorer team and parks the other side', () => {
        show({ activeTab: 'players', currentStep: 2, tempScorer: 'Carla', tempScorerTeam: 'B' });
        expect($('.instruction').textContent).toBe('Carla marcó — ¿quién asistió?');
        const [colA, colB] = $$('.team-col');
        expect([...colA.querySelectorAll('button')].map(b => b.className))
            .toEqual(['own-goal-btn', 'cancel-full-btn']);
        expect(colA.querySelector('.own-goal-btn span').textContent).toBe('En propia de Carla');
        expect(colA.querySelector('.own-goal-btn small').textContent).toBe('cuenta para Red');
        expect([...colB.querySelectorAll('.player-btn')].map(b => b.textContent))
            .toEqual(['Sin asistente', 'Dani']);
        expect(colB.querySelector('.player-btn').getAttribute('onclick'))
            .toBe('registerGoal(null)');
    });

    it('shows the last goal with Undo, but not while correcting a past result', () => {
        show({ activeTab: 'players', events: [] });
        expect($('.last-goal').textContent).toBe('Aún no hay goles');
        show({ events: [GOAL, OWN_GOAL] });
        expect($('.last-goal-time').textContent).toBe('20:05');
        expect($('.last-goal-text').textContent).toBe('Gol de Ana, asiste Bea');
        show({ events: [{ ...GOAL, assistant: null }] });
        expect($('.last-goal-text').textContent).toBe('Gol de Ana');
        show({ events: [OWN_GOAL, GOAL] });
        expect($('.last-goal-text').textContent).toBe('En propia, Dani');
        ctx.isEditMode = true;
        show({});
        expect($('.last-goal')).toBeNull();
    });

    it('makes room for 11 players a side: a one-row scoreboard and names sized to fit', () => {
        const eleven = ['Juan Carlos Fernández', 'MAXIMILIANO', ...'abcdefghi'];
        Object.assign(ctx, { teamA: eleven, teamB: eleven.slice(0, 7) });
        show({ activeTab: 'players' });
        expect($('.scoreboard').className).toBe('scoreboard compact');
        expect(texts('.team-col:first-child .player-btn')).toEqual(eleven);
        expect($$('.player-btn-name').slice(0, 3).map(el => el.getAttribute('style')))
            .toEqual(['--lines:2;--chars:11', '--lines:1;--chars:11', '--lines:1;--chars:1']);
        ctx.teamA = eleven.slice(0, 7);
        show({});
        expect($('.scoreboard').className).toBe('scoreboard');
    });
});

describe('events tab', () => {
    it('says when there are no events yet', () => {
        show({ activeTab: 'events' });
        expect($('#event-list').textContent).toBe('Aún no hay goles');
        expect($('#save-btn').textContent).toBe('Terminar y guardar el partido');
        expect(texts('.score-number')).toEqual(['0', '0']);
    });

    it('lists goals with their time, scorer and assistant, and whom an own goal counts for', () => {
        show({ activeTab: 'events', events: [GOAL, OWN_GOAL, { ...GOAL, team: 'B', assistant: null }] });
        expect($$('.event-log').map(row => row.className))
            .toEqual(['event-log team-a', 'event-log team-a', 'event-log team-b']);
        expect(texts('.event-time')).toEqual(['20:05', '20:09', '20:05']);
        expect(texts('.event-scorer')).toEqual(['Ana', 'Dani', 'Ana']);
        expect(texts('.event-detail'))
            .toEqual(['Asiste Bea', 'En propia · cuenta para Red', 'Sin asistente']);
        expect($('.goal-menu')).toBeNull();
    });

    const options = field => texts(`select[data-field="${field}"] option`);
    const chosen = field => $(`select[data-field="${field}"]`).value;

    it('opens a goal to correct its scorer, assistant or none, or delete it', () => {
        show({ activeTab: 'events', events: [{ ...GOAL, assistant: null }], editingEvent: 0 });
        expect($('.menu-btn').getAttribute('aria-expanded')).toBe('true');
        expect([options('scorer'), chosen('scorer')]).toEqual([['Ana', 'Bea'], 'Ana']);
        expect([options('assistant'), chosen('assistant')]).toEqual([['Bea', 'Sin asistente'], '']);
        expect($('.goal-menu .delete-btn').getAttribute('onclick')).toBe('deleteEvent(0)');
    });

    it('offers the other team for an own goal, and keeps a scorer who left the team', () => {
        show({ activeTab: 'events', events: [OWN_GOAL], editingEvent: 0 });
        expect([options('scorer'), chosen('scorer')]).toEqual([['Carla', 'Dani'], 'Dani']);
        expect($('select[data-field="assistant"]')).toBeNull();
        show({ events: [{ ...GOAL, scorer: 'Zoe' }] });
        expect([options('scorer'), chosen('scorer')]).toEqual([['Zoe', 'Ana', 'Bea'], 'Zoe']);
    });

    it('labels the save button by state and shows the last error', () => {
        show({ activeTab: 'events', saveArmed: true });
        expect($('#save-btn').className).toBe('save-btn save-btn-armed');
        expect($('#save-btn').textContent).toBe('Pulsa otra vez para guardar el partido');
        show({ saveArmed: false, saving: true });
        expect($('#save-btn').disabled).toBe(true);
        expect($('#save-btn').textContent).toBe('Enviando datos...');
        show({ saving: false, saveError: '<500>' });
        expect($('.save-error').textContent).toBe('<500>');
    });

    it('in edit mode, drops the timer tab and saves a correction', () => {
        ctx.isEditMode = true;
        show({ activeTab: 'events', saveArmed: true, timerRunning: true, timerStartedAt: NOW });
        expect(texts('.tab-btn')).toEqual(['Jugadores', 'Resultados']);
        expect($('.edit-mode-banner')).not.toBeNull();
        expect($('#save-btn').textContent).toBe('Pulsa otra vez para guardar la corrección');
        show({ saveArmed: false });
        expect($('#save-btn').textContent).toBe('Guardar la corrección');
    });
});

describe('timer tab', () => {
    it('sets the period and the end warning while stopped', () => {
        show({ activeTab: 'timer', timerMinutes: 7, hourWarnMinutes: 4 });
        expect(texts('.timer-card-title')).toEqual(['Cambio de portero', 'Aviso de fin de partido']);
        expect(texts('.timer-step-value')).toEqual(['7min', '4min']);
        expect($('.timer-btn-start')).not.toBeNull();
        expect($('.switch').getAttribute('aria-checked')).toBe('false');
        expect($('.hourwarn-next').textContent).toBe('Próximo: 20:56');
        expect($('.timer-pill')).toBeNull();
    });

    it('counts down while running, offering sound until audio is armed', () => {
        show({
            activeTab: 'timer', timerRunning: true, timerMinutes: 6,
            timerStartedAt: NOW - 90000, hourWarnEnabled: true,
        });
        expect($('#timer-countdown-value').textContent).toBe('4:30');
        expect($$('.timer-sound-btn')).toHaveLength(2);
        expect($('.switch').getAttribute('aria-checked')).toBe('true');
        expect($$('.hourwarn-card .timer-step').every(step => step.disabled)).toBe(true);
        show({ audioArmed: true });
        expect($('.timer-sound-btn')).toBeNull();
    });

    it('shows a pill on the other tabs, muted until audio is armed', () => {
        show({ activeTab: 'players', timerRunning: true, timerStartedAt: NOW - 1000 });
        expect($('.timer-pill').className).toBe('timer-pill timer-pill-muted');
        expect($('.timer-pill').textContent).toBe('Sonido desactivado 5:59');
        show({ audioArmed: true });
        expect($('.timer-pill').textContent).toBe('5:59');
        expect($('.timer-pill').getAttribute('onclick')).toBe("setTab('timer')");
    });
});

describe('other screens', () => {
    it('renders no match and offline', () => {
        renderNoMatch();
        expect($('.no-match-msg').textContent).toContain('No hay partido activo.');
        expect($('button').getAttribute('onclick')).toBe('waitForMatch()');
        renderOffline();
        expect($('.no-match-msg').textContent).toContain('Sin conexión.');
    });

    it('offers to keep a stale saved match or start fresh', () => {
        const onKeep = vi.fn();
        const onFresh = vi.fn();
        renderStaleMatchChoice('<lunes>', onKeep, onFresh);
        expect($('strong').textContent).toBe('<lunes>');
        $('#stale-keep').click();
        $('#stale-fresh').click();
        expect([onKeep.mock.calls.length, onFresh.mock.calls.length]).toEqual([1, 1]);
    });

    it('draws the idle screen: clock, keeper change when running, teams and score', () => {
        store.set({ events: [GOAL] });
        document.body.innerHTML = renderIdleScreen();
        expect($('.idle-clock').textContent).toBe('20:17');
        expect($('.idle-minute').textContent).toBe('17');
        expect($('.idle-keeper')).toBeNull();
        expect(texts('.team-name')).toEqual(['Red', 'Blue']);
        expect(texts('.idle-goals')).toEqual(['1', '0']);
        expect($('.idle-hint').textContent).toBe('Toca en cualquier sitio para volver');
        store.set({ timerRunning: true, timerStartedAt: NOW - 60000 });
        document.body.innerHTML = renderIdleScreen();
        expect($('.idle-keeper').textContent).toBe('Cambio de portero5:00');
    });

    it('moves the idle screen a few px every minute, within its padding', () => {
        const places = [...Array(60).keys()].map(minute => {
            vi.setSystemTime(new Date(2026, 11, 2, 20, minute));
            document.body.innerHTML = renderIdleScreen();
            return $('.idle-screen').style.transform;
        });
        expect(places.every((place, i) => i === 0 || place !== places[i - 1])).toBe(true);
        expect(new Set(places).size).toBe(25);
        const px = places.flatMap(place => place.match(/-?\d+/g).map(Number));
        expect([Math.min(...px), Math.max(...px)]).toEqual([-6, 6]);
    });
});
