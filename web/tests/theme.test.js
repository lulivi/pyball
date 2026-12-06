import { afterEach, beforeEach, expect, it, vi } from 'vitest';

import { loadPage, serveApi, startPage, stopPage } from './page.js';

beforeEach(() => {
    loadPage('manage');
    document.head.innerHTML = `<meta name="theme-color" content="#0f172a">
        <link rel="manifest" href="/manifest-manage.json">`;
});
afterEach(() => {
    stopPage();
    vi.unstubAllGlobals();
});

it('paints the theme-color of the page with the one the manifest carries', async () => {
    serveApi({ 'GET /manifest-manage.json': { theme_color: '#112233' } });
    await startPage('../js/theme.js');
    await vi.waitFor(() =>
        expect(document.querySelector('meta[name=theme-color]').content).toBe('#112233'));
});

it('keeps the color in the markup when the manifest cannot be read', async () => {
    serveApi({});
    await startPage('../js/theme.js');
    await new Promise(resolve => setTimeout(resolve, 20));
    expect(document.querySelector('meta[name=theme-color]').content).toBe('#0f172a');
});
