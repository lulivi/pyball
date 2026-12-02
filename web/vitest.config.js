// Vitest runs web/tests/ over jsdom, so a test can render into a document. Coverage of
// js/ is reported, with no threshold.

import { defineConfig } from 'vitest/config';

export default defineConfig({
    test: {
        environment: 'jsdom',
        include: ['tests/**/*.test.js'],
        coverage: {
            enabled: true,
            provider: 'v8',
            include: ['js/**/*.js'],
            reporter: ['text'],
        },
    },
});
