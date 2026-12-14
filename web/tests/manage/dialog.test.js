// The in-page dialog of /manage, over jsdom.

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { useMessages } from '../messages.js';
import { answer, loadPage, stopPage } from '../page.js';

const $ = selector => document.querySelector(selector);
let dialog;

beforeEach(async () => {
    vi.resetModules();
    await useMessages('en');
    loadPage('manage');
    dialog = await import('../../js/manage/dialog.js');
});
afterEach(() => stopPage());

describe('dialog', () => {
    it('counts Escape as going back, and removes itself', async () => {
        const asked = dialog.ask('Sure?', 'common.delete');
        $('dialog').dispatchEvent(new Event('cancel', { cancelable: true }));
        await expect(asked).resolves.toBe(false);
        expect($('dialog')).toBeNull();
        const number = dialog.askNumber('How many?', 10);
        $('dialog').dispatchEvent(new Event('cancel', { cancelable: true }));
        await expect(number).resolves.toBeNull();
    });

    it('saves the number on Enter', async () => {
        const number = dialog.askNumber('How many?', 10);
        $('dialog input').dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter' }));
        await expect(number).resolves.toBe('10');
    });

    it('shows a message as text, never as markup', async () => {
        const told = dialog.notify('<b>Ana</b>');
        expect($('dialog p').textContent).toBe('<b>Ana</b>');
        await answer('OK');
        await told;
    });
});
