// The "Signup page" card of /manage, over jsdom with a stubbed API.

import { afterEach, beforeEach, expect, it, vi } from 'vitest';

import { useMessages } from '../messages.js';
import { answer, click, dialogText, loadPage, reply, serveApi, startPage, stopPage } from '../page.js';

const OFF = { enabled: false, url: null, local: false, manage_token: true, pinned: [], claims: [] };
const ON = {
    ...OFF, enabled: true, url: 'http://club/signup?token=s',
    claims: [{ player_id: 'p1', name: 'Ana', claimed_at: '2026-12-23T18:02' }],
};
const card = () => document.getElementById('signup-page');
const box = () => card().querySelector('[role=switch]');
const flush = () => new Promise(resolve => setTimeout(resolve, 0));

async function start(routes) {
    const requests = serveApi({ 'GET /api/players': [], ...routes });
    await startPage('../js/manage/main.js', '../js/manage/settings.js');
    click('.tab-btn', 'Ajustes');
    await flush();
    return requests;
}

beforeEach(async () => {
    await useMessages('es');
    loadPage('manage');
});
afterEach(() => {
    stopPage();
    vi.unstubAllGlobals();
});

it('turns the page on and shows its link', async () => {
    const requests = await start({ 'GET /api/signup-page': OFF, 'PUT /api/signup-page': ON });
    expect([box().checked, card().querySelector('.signup-url')]).toEqual([false, null]);
    box().click();
    await flush();
    expect(requests.at(-1)).toEqual(['PUT /api/signup-page', { enabled: true }]);
    expect(card().querySelector('.signup-url').textContent).toBe('http://club/signup?token=s');
});

it('asks before replacing the link and before freeing a name', async () => {
    const requests = await start({
        'GET /api/signup-page': ON,
        'POST /api/signup-page/link': { ...ON, url: 'http://club/signup?token=new' },
        'DELETE /api/signup-page/claims/p1': { ...ON, claims: [] },
    });
    click('#signup-page button', 'Enlace nuevo');
    expect(dialogText()).toContain('dejará de funcionar');
    await answer('Enlace nuevo');
    await flush();
    expect(card().textContent).toContain('token=new');

    click('#signup-page button', 'Liberar');
    expect(dialogText()).toContain('Ana');
    await answer('Liberar');
    await flush();
    expect(requests.at(-1)[0]).toBe('DELETE /api/signup-page/claims/p1');
    expect(card().textContent).toContain('Nombres reclamados (0)');
});

it('locks the switch with no manage token or a variable, and says why', async () => {
    await start({ 'GET /api/signup-page': { ...OFF, manage_token: false, pinned: ['PYBALL_CORE_SIGNUP_TOKEN'] } });
    expect(box().disabled).toBe(true);
    expect(card().textContent).toContain('pon antes manage_token');
    expect(card().textContent).toContain('PYBALL_CORE_SIGNUP_TOKEN');
});

it('puts the switch back when the core refuses', async () => {
    await start({
        'GET /api/signup-page': OFF,
        'PUT /api/signup-page': () => { throw reply(500, { code: 'config_not_writable', params: { reason: 'ro' } }); },
    });
    box().click();
    await flush();
    expect([box().checked, box().disabled]).toEqual([false, false]);
    expect(dialogText()).not.toBe('');
});

it('stays out of the Android app', async () => {
    vi.stubGlobal('PyBallApp', {});
    const requests = await start({});
    expect(card().hidden).toBe(true);
    expect(requests.some(([route]) => route.includes('signup'))).toBe(false);
});
