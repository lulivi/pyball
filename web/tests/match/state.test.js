import { afterEach, describe, expect, it } from 'vitest';

import {
    applyTeamColors, clearSaved, ctx, enablePersistence, getGoals, persistStateNow,
    saveTeamsSnapshot, STATE_KEY, store, TEAMS_KEY,
} from '../../js/match/state.js';

afterEach(() => {
    localStorage.clear();
    ctx.isEditMode = false;
    store.set({ events: [] });
});

describe('match state', () => {
    it('counts goals per team', () => {
        store.set({ events: [{ team: 'A' }, { team: 'B' }, { team: 'A' }] });
        expect([getGoals('A'), getGoals('B')]).toEqual([2, 1]);
    });

    it('persists the store on change and on demand, but never in edit mode', () => {
        enablePersistence();
        store.set({ timerMinutes: 7 });
        expect(JSON.parse(localStorage.getItem(STATE_KEY)).timerMinutes).toBe(7);

        localStorage.clear();
        persistStateNow();
        expect(JSON.parse(localStorage.getItem(STATE_KEY)).timerMinutes).toBe(7);

        localStorage.clear();
        ctx.isEditMode = true;
        store.set({ timerMinutes: 8 });
        persistStateNow();
        expect(localStorage.getItem(STATE_KEY)).toBeNull();
    });

    it('snapshots the teams with their colours and clears both keys', () => {
        Object.assign(ctx, {
            teamA: ['Ana'], teamB: ['Bea'], nameA: 'Rojo', nameB: 'Azul',
            meetupDate: '2026-12-02T20:00',
        });
        saveTeamsSnapshot({ colorA: '#f00', colorTextA: '#fff' });
        expect(JSON.parse(localStorage.getItem(TEAMS_KEY))).toEqual({
            teamA: ['Ana'], teamB: ['Bea'], nameA: 'Rojo', nameB: 'Azul',
            meetupDate: '2026-12-02T20:00',
            colorA: '#f00', colorB: null, colorTextA: '#fff', colorTextB: null,
        });
        localStorage.setItem(STATE_KEY, '{}');
        clearSaved();
        expect([localStorage.getItem(STATE_KEY), localStorage.getItem(TEAMS_KEY)])
            .toEqual([null, null]);
    });

    it('sets the team colours only when there are some', () => {
        const style = document.documentElement.style;
        applyTeamColors(null, null, null, null);
        expect(style.getPropertyValue('--color-light')).toBe('');
        applyTeamColors('#f00', '#fff', '#00f', '#000');
        expect([
            style.getPropertyValue('--color-light'), style.getPropertyValue('--color-light-text'),
            style.getPropertyValue('--color-dark'), style.getPropertyValue('--color-dark-text'),
        ]).toEqual(['#f00', '#fff', '#00f', '#000']);
    });
});
