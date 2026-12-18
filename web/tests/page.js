// Harness for the page-flow tests: the real page markup, a stubbed API, and a fresh import
// of the page's modules, which start the page as they load.

import { readFileSync } from 'node:fs';

import { vi } from 'vitest';

const SETTINGS = {
    display_date_format: '%Y-%m-%d %H:%M', locale: 'es', location: 'Campo', default_hour: '20:00',
    languages: ['en', 'es'],
};
const BASELINE = new Set(Object.keys(globalThis));
const HANDLER_WINDOW = _handlerWindow();
const ADDERS = [document, window].map(target => [target, target.addEventListener]);
const listeners = [];

// Put the body of web/<name>.html, without its scripts, in the document at `url`.
export function loadPage(name, url = `/${name}`) {
    // jsdom has <dialog> but cannot open or close it.
    HTMLDialogElement.prototype.showModal ??= function showModal() { this.open = true; };
    HTMLDialogElement.prototype.close ??= function close() { this.open = false; };
    // Vitest runs from web/.
    const html = readFileSync(`${name}.html`, 'utf8');
    const doc = new DOMParser().parseFromString(html, 'text/html');
    doc.querySelectorAll('script').forEach(script => script.remove());
    document.body.innerHTML = doc.body.innerHTML;
    window.history.replaceState(null, '', url);
}

// Stub fetch with `routes`, `'METHOD /path'` → a reply body, or a function of the request
// body returning one; a function may throw `reply(status, body)` to answer an error. Any
// other request answers 404. Returns the list of requests made, as [route, body].
export function serveApi(routes) {
    const requests = [];
    const all = { 'GET /api/settings': SETTINGS, ...routes };
    vi.stubGlobal('fetch', vi.fn(async (path, init = {}) => {
        if (path.startsWith('/lang/')) return _respond(200, JSON.parse(readFileSync(`.${path}`, 'utf8')));
        const route = `${init.method || 'GET'} ${path}`;
        const body = typeof init.body === 'string' ? JSON.parse(init.body) : init.body;
        requests.push([route, body]);
        if (!(route in all)) return _respond(404, { code: 'not_found', params: {} });
        const handler = all[route];
        try {
            return _respond(200, typeof handler === 'function' ? handler(body) : handler);
        } catch (err) {
            if (err instanceof Reply) return _respond(err.status, err.body);
            throw err;
        }
    }));
    return requests;
}

// An error reply for a serveApi route function to throw.
export function reply(status, body) {
    return new Reply(status, body);
}

// Import the page's modules afresh, starting the page, and expose the functions they put
// on window to the markup's onclick="" attributes. Listeners the page adds to document
// and window are kept for stopPage.
export async function startPage(...modules) {
    vi.resetModules();
    for (const [target, add] of ADDERS) {
        target.addEventListener = function addEventListener(...args) {
            listeners.push([target, args]);
            return add.apply(this, args);
        };
    }
    for (const module of modules) await import(/* @vite-ignore */ module);
    for (const key of Object.keys(globalThis)) {
        if (!BASELINE.has(key) && typeof globalThis[key] === 'function') {
            HANDLER_WINDOW[key] = globalThis[key];
        }
    }
}

// Remove the listeners of every page started, so a page's modules stop reacting once its
// test ends.
export function stopPage() {
    for (const [target, [type, listener, options]] of listeners) {
        target.removeEventListener(type, listener, options);
    }
    listeners.length = 0;
    for (const [target, add] of ADDERS) target.addEventListener = add;
}

// Click the first element matching `selector` whose text contains `text`.
export function click(selector, text = '') {
    const el = [...document.querySelectorAll(selector)].find(e => e.textContent.includes(text));
    if (!el) throw new Error(`no ${selector} with "${text}"`);
    el.click();
}

// The message of the dialog on top, '' when none is open.
export function dialogText() {
    return [...document.querySelectorAll('dialog p')].at(-1)?.textContent ?? '';
}

// Press the button of the dialog on top whose text contains `text`, and let what waited
// for it run.
export async function answer(text) {
    const dialog = [...document.querySelectorAll('dialog')].at(-1);
    const button = [...(dialog?.querySelectorAll('button') ?? [])].find(b => b.textContent.includes(text));
    if (!button) throw new Error(`no dialog button with "${text}"`);
    button.click();
    await new Promise(resolve => setTimeout(resolve, 0));
}

// Type `value` into the input `selector` and fire its input event.
export function type(selector, value) {
    const input = document.querySelector(selector);
    input.value = value;
    input.dispatchEvent(new Event('input'));
}

class Reply {
    constructor(status, body) {
        this.status = status;
        this.body = body;
    }
}

// jsdom runs onclick="" attributes against its inner window, not the test's globalThis.
function _handlerWindow() {
    const button = document.createElement('button');
    button.setAttribute('onclick', 'this.handlerWindow = window');
    button.click();
    return button.handlerWindow;
}

function _respond(status, body) {
    return new Response(JSON.stringify(body ?? null), { status });
}
