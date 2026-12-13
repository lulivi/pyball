import { readFileSync } from 'node:fs';

import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';

import { ApiError, del, get, post } from '../js/api.js';
import { loadMessages } from '../js/i18n.js';

function serve(status, body, statusText = '') {
    const fetch = vi.fn(async () => new Response(
        body === undefined ? null : JSON.stringify(body), { status, statusText },
    ));
    vi.stubGlobal('fetch', fetch);
    return fetch;
}

async function rejection(promise) {
    try {
        await promise;
    } catch (err) {
        return err;
    }
    throw new Error('resolved');
}

beforeAll(async () => {
    vi.stubGlobal('fetch', async path => new Response(readFileSync(`.${path}`, 'utf8')));
    await loadMessages({ locale: 'en', languages: ['en'] });
});

afterEach(() => {
    vi.unstubAllGlobals();
    document.body.innerHTML = '';
});

describe('request', () => {
    it('sends a JSON body and resolves with the parsed reply', async () => {
        const fetch = serve(200, { ok: true });
        expect(await post('/api/x', { a: 1 })).toEqual({ ok: true });
        expect(fetch).toHaveBeenCalledWith('/api/x', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: '{"a":1}',
        });
    });

    it('sends no body or content type without one', async () => {
        const fetch = serve(200, []);
        await get('/api/players');
        await del('/api/players/1');
        expect(fetch.mock.calls.map(([path, init]) => [path, init])).toEqual([
            ['/api/players', { method: 'GET', headers: undefined, body: undefined }],
            ['/api/players/1', { method: 'DELETE', headers: undefined, body: undefined }],
        ]);
    });

    it('throws the reply code and params, worded in English, on a non-2xx status', async () => {
        serve(409, { code: 'player_name_taken', params: { name: 'Ana' } });
        const err = await rejection(get('/api/x'));
        expect(err).toBeInstanceOf(ApiError);
        expect(err).toMatchObject({
            status: 409,
            code: 'player_name_taken',
            params: { name: 'Ana' },
            message: 'A player named "Ana" already exists.',
        });
    });

    it('words a reply without a code, or with an unknown one, as unexpected', async () => {
        serve(502, undefined);
        expect(await rejection(get('/api/x')))
            .toMatchObject({ status: 502, code: 'http_502', message: 'Unexpected error (http_502)' });
        serve(409, { code: 'from_the_future', params: {} });
        expect((await rejection(get('/api/x'))).message)
            .toBe('Unexpected error (from_the_future)');
    });

    it('throws status 0 on a network failure', async () => {
        vi.stubGlobal('fetch', vi.fn(async () => { throw new TypeError('offline'); }));
        expect(await rejection(get('/api/x'))).toMatchObject({ status: 0, code: 'network' });
    });

    it('replaces the page with an unauthorized notice on 401', async () => {
        document.body.innerHTML = '<div id="app">match</div>';
        serve(401, { code: 'unauthorized', params: {} });
        expect(await rejection(get('/api/x'))).toMatchObject({ status: 401, code: 'unauthorized' });
        expect(document.body.textContent).toBe('Unauthorized access');
    });

    it('shows the unauthorized notice in the club\'s locale', async () => {
        vi.stubGlobal('fetch', async path => new Response(readFileSync(`.${path}`, 'utf8')));
        await loadMessages({ locale: 'es', languages: ['en', 'es'] });
        serve(401, { code: 'unauthorized', params: {} });
        await rejection(get('/api/x'));
        expect(document.body.textContent).toBe('Acceso no autorizado');
        vi.stubGlobal('fetch', async path => new Response(readFileSync(`.${path}`, 'utf8')));
        await loadMessages({ locale: 'en', languages: ['en'] });
    });
});
