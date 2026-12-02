// Vitest runs web/tests/ over jsdom, so a test can render into a document.

import { defineConfig } from 'vitest/config';

export default defineConfig({
    test: {
        environment: 'jsdom',
        include: ['tests/**/*.test.js'],
    },
});
