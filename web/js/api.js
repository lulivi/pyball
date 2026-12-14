// Minimal JSON API client shared by the match and manage pages.

import { errorText } from './errors.js';
import { has, t } from './i18n.js';

// A refusal: `message` is its text in the club's language, `code` and `params` what the core sent.
export class ApiError extends Error {
    constructor(status, code, params = {}) {
        super(errorText(code, params));
        this.status = status;
        this.code = code;
        this.params = params;
    }
}

// Perform a JSON request. Resolves with the parsed body; throws ApiError on
// any non-2xx response (status 0 = network failure).
export async function request(method, path, body = undefined) {
    let res;
    try {
        res = await fetch(path, {
            method,
            headers: body === undefined ? undefined
                : { 'Content-Type': body instanceof Blob ? body.type : 'application/json' },
            body: body instanceof Blob || body === undefined ? body : JSON.stringify(body),
        });
    } catch {
        throw new ApiError(0, 'network');
    }
    if (res.status === 401) {
        renderUnauthorized();
        throw new ApiError(401, 'unauthorized');
    }
    if (!res.ok) {
        let body = {};
        try { body = await res.json(); } catch { /* no body: an unexpected error */ }
        throw new ApiError(res.status, body.code || `http_${res.status}`, body.params);
    }
    return res.json();
}

export const get = (path) => request('GET', path);
export const post = (path, body) => request('POST', path, body);
// A file (a Blob) sent as it is, as the body of a POST.
export const upload = (path, file) => request('POST', path, file);
export const put = (path, body) => request('PUT', path, body);
export const patch = (path, body) => request('PATCH', path, body);
export const del = (path) => request('DELETE', path);

function renderUnauthorized() {
    // English when no messages were ever loaded: the locale is behind the refused API.
    const title = has('unauthorized.title') ? t('unauthorized.title') : 'Unauthorized access';
    document.body.innerHTML = `<h1 style="font-family:system-ui;color:var(--text);background:var(--bg);height:100vh;display:flex;align-items:center;justify-content:center;margin:0;">${title}</h1>`;
}
