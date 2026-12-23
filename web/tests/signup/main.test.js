// The flows of /signup, over jsdom with a stubbed API.

import { afterEach, beforeEach, expect, it, vi } from 'vitest';

import { click, loadPage, reply, serveApi, startPage, stopPage } from '../page.js';

const SETTINGS = { display_date_format: '%d/%m %H:%M', locale: 'es', languages: ['en', 'es'] };
const NAMES = {
    player: null, meetup: null,
    names: [{ id: 'p1', name: 'Ana <b>', claimed: false }, { id: 'p2', name: 'Bruno', claimed: true }],
};
const MEETUP = {
    id: 'm1', date: '2026-12-30T20:00', location: 'Campo', count: 1, capacity: 10,
    names: ['Bruno'], joined: false, refusal: null,
};
const player = meetup => ({ player: { id: 'p1', name: 'Ana <b>' }, names: null, meetup });
const text = () => document.getElementById('app').textContent.replace(/\s+/g, ' ');
const flush = () => new Promise(resolve => setTimeout(resolve, 0));

async function start(routes) {
    const requests = serveApi({ 'GET /api/signup/settings': SETTINGS, ...routes });
    await startPage('../js/signup/main.js');
    await flush();
    return requests;
}

beforeEach(() => loadPage('signup'));
afterEach(() => {
    stopPage();
    vi.unstubAllGlobals();
});

it('claims a name, then joins and leaves the meetup', async () => {
    const joined = { ...MEETUP, count: 2, names: ['Bruno', 'Ana <b>'], joined: true };
    const requests = await start({
        'GET /api/signup': NAMES,
        'PUT /api/signup/claim': player(MEETUP),
        'PUT /api/signup/meetups/m1': player(joined),
        'DELETE /api/signup/meetups/m1': player(MEETUP),
    });
    expect(text()).toContain('¿Quién eres?');
    const taken = [...document.querySelectorAll('.name')][1];
    expect([taken.disabled, taken.textContent]).toEqual([true, expect.stringContaining('Ya reclamado')]);

    click('.name', 'Ana <b>');
    await flush();
    expect(requests.at(-1)).toEqual(['PUT /api/signup/claim', { player_id: 'p1' }]);
    expect(text()).toContain('Hola, Ana <b>');
    const callup = () => document.querySelector('.summary-box');
    expect(callup().textContent).toBe('📅 Convocatoria: 30/12 20:00\n📍 Campo\n\n1. Bruno');
    expect(text()).toContain('Jugadores (1/10)');

    click('button', 'Apuntarme');
    await flush();
    expect(text()).toContain('Estás dentro');
    expect([...callup().querySelectorAll('mark')].map(el => el.textContent)).toEqual(['2. Ana <b>']);
    expect(text()).not.toContain('solo salen los suplentes');
    expect(document.activeElement.textContent).toBe('Borrarme');

    click('button', 'Borrarme');
    await flush();
    expect(text()).toContain('No estás apuntado');
});

it('says why a player cannot join and tells a substitute the regulars are missing', async () => {
    await start({ 'GET /api/signup': player({ ...MEETUP, names: [], refusal: 'substitute_search_closed' }) });
    expect(text()).toContain('Los suplentes solo pueden apuntarse');
    expect(text()).toContain('Jugadores (1/10). Aquí solo salen los suplentes.');
    expect(document.querySelector('.main')).toBeNull();
});

it('tells there is no meetup and lets the browser release its name', async () => {
    await start({ 'GET /api/signup': player(null), 'DELETE /api/signup/claim': NAMES });
    expect(text()).toContain('Ahora no hay ninguna convocatoria');
    click('button', '¿No eres tú?');
    await flush();
    expect(text()).toContain('¿Quién eres?');
});

it('tells a refusal and draws the page as it is now', async () => {
    let calls = 0;
    await start({
        'GET /api/signup': () => (calls++ ? player({ ...MEETUP, refusal: 'signup_closed' }) : player(MEETUP)),
        'PUT /api/signup/meetups/m1': () => { throw reply(409, { code: 'signup_closed', params: {} }); },
    });
    click('button', 'Apuntarme');
    await flush();
    await flush();
    expect(document.getElementById('error').textContent).toContain('ya tiene equipos');
    expect(document.querySelector('.main')).toBeNull();
});
