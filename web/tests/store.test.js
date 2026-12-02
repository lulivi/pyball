import { describe, expect, it } from 'vitest';

import { createStore, loadPersisted, persistTo } from '../js/store.js';

describe('store', () => {
    it('notifies subscribers of each change', () => {
        const store = createStore({ a: 1 });
        const seen = [];
        store.subscribe(state => seen.push(state));
        store.set({ b: 2 });
        expect(seen).toEqual([{ a: 1, b: 2 }]);
    });

    it('persists to localStorage and reads it back', () => {
        const store = createStore({ a: 1 });
        persistTo(store, 'key');
        store.set({ a: 2 });
        expect(loadPersisted('key')).toEqual({ a: 2 });
        localStorage.setItem('key', '{not json');
        expect(loadPersisted('key')).toBeNull();
    });
});
