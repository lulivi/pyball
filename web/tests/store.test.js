import { afterEach, describe, expect, it } from 'vitest';

import { createStore, loadPersisted, persistTo } from '../js/store.js';

afterEach(() => localStorage.clear());

describe('createStore', () => {
    it('merges each change and notifies subscribers', () => {
        const store = createStore({ a: 1 });
        const seen = [];
        store.subscribe(state => seen.push(state));
        store.set({ b: 2 });
        expect(store.get()).toEqual({ a: 1, b: 2 });
        expect(seen).toEqual([{ a: 1, b: 2 }]);
    });

    it('stops notifying after unsubscribe', () => {
        const store = createStore({});
        const seen = [];
        const unsubscribe = store.subscribe(state => seen.push(state));
        unsubscribe();
        store.set({ a: 1 });
        expect(seen).toEqual([]);
    });
});

describe('persistTo', () => {
    it('writes every change to localStorage', () => {
        const store = createStore({ a: 1 });
        persistTo(store, 'key');
        store.set({ a: 2 });
        expect(JSON.parse(localStorage.getItem('key'))).toEqual({ a: 2 });
    });

    it('skips changes while when() is false', () => {
        const store = createStore({ a: 1 });
        let enabled = false;
        persistTo(store, 'key', { when: () => enabled });
        store.set({ a: 2 });
        expect(localStorage.getItem('key')).toBeNull();
        enabled = true;
        store.set({ a: 3 });
        expect(JSON.parse(localStorage.getItem('key'))).toEqual({ a: 3 });
    });
});

describe('loadPersisted', () => {
    it('reads a stored value back', () => {
        localStorage.setItem('key', '{"a":2}');
        expect(loadPersisted('key')).toEqual({ a: 2 });
    });

    it('returns null for missing, empty or corrupt data', () => {
        expect(loadPersisted('key')).toBeNull();
        localStorage.setItem('key', '');
        expect(loadPersisted('key')).toBeNull();
        localStorage.setItem('key', '{not json');
        expect(loadPersisted('key')).toBeNull();
    });
});
