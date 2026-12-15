import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import {
    clampMinutes, completedCycles, formatCountdown, hourWarnFireAt, nextHourWarn, periodMs,
    remainingMs,
} from '../../js/match/timer.js';

const MIN = 60000;
const HOUR = 60 * MIN;

describe('countdown arithmetic', () => {
    it('clamps minutes to 1..15, flooring, and defaults junk to 6', () => {
        expect([0, 1, 7.9, 15, 99, '4'].map(clampMinutes)).toEqual([1, 1, 7, 15, 15, 4]);
        expect(clampMinutes('x')).toBe(6);
        expect(clampMinutes(undefined)).toBe(6);
    });

    it('counts completed periods since the start', () => {
        expect(periodMs(6)).toBe(6 * MIN);
        expect(completedCycles(null, 6, 1000)).toBe(0);
        expect(completedCycles(1000, 6, 500)).toBe(0);
        expect(completedCycles(0, 6, 6 * MIN - 1)).toBe(0);
        expect(completedCycles(0, 6, 6 * MIN)).toBe(1);
        expect(completedCycles(0, 6, 13 * MIN)).toBe(2);
    });

    it('counts down within the current period, a full one on each boundary', () => {
        expect(remainingMs(null, 6, 0)).toBe(6 * MIN);
        expect(remainingMs(1000, 6, 0)).toBe(6 * MIN);
        expect(remainingMs(0, 6, MIN)).toBe(5 * MIN);
        expect(remainingMs(0, 6, 6 * MIN)).toBe(6 * MIN);
        expect(remainingMs(0, 6, 7 * MIN + 30000)).toBe(4 * MIN + 30000);
    });

    it('writes m:ss, rounding up and never below zero', () => {
        expect(formatCountdown(6 * MIN)).toBe('6:00');
        expect(formatCountdown(61001)).toBe('1:02');
        expect(formatCountdown(999)).toBe('0:01');
        expect(formatCountdown(-5)).toBe('0:00');
    });

    it('returns the next hour once within the warning window', () => {
        expect(hourWarnFireAt(10 * HOUR - 5 * MIN, 5)).toBe(10 * HOUR);
        expect(hourWarnFireAt(10 * HOUR - 1, 5)).toBe(10 * HOUR);
        expect(hourWarnFireAt(10 * HOUR - 5 * MIN - 1, 5)).toBeNull();
        expect(hourWarnFireAt(10 * HOUR, 5)).toBeNull();
    });

    it('tells when the hour warning rings next, always later than now', () => {
        const at = minutes => nextHourWarn(9 * HOUR + minutes * MIN, 5) - 9 * HOUR;
        expect([0, 50, 54].map(at)).toEqual([55 * MIN, 55 * MIN, 55 * MIN]);
        expect([55, 57].map(at)).toEqual([115 * MIN, 115 * MIN]);
    });
});

describe('side effects', () => {
    let timer;

    beforeEach(async () => {
        vi.resetModules();
        timer = await import('../../js/match/timer.js');
    });

    afterEach(() => {
        vi.unstubAllGlobals();
        delete window.AudioContext;
        delete navigator.wakeLock;
    });

    it('does nothing without audio support', () => {
        expect(() => { timer.startAudio(); timer.playCue(); timer.playHourCue(); })
            .not.toThrow();
    });

    it('unlocks audio once and schedules one tone per cue blast', () => {
        const ctx = fakeAudioContext();
        window.AudioContext = vi.fn(function AudioContext() { return ctx; });
        timer.playCue();
        expect(ctx.createOscillator).not.toHaveBeenCalled();
        timer.startAudio();
        timer.startAudio();
        expect(window.AudioContext).toHaveBeenCalledTimes(1);
        expect(ctx.resume).toHaveBeenCalled();
        expect(ctx.createBufferSource).toHaveBeenCalledTimes(2);

        timer.playCue();
        expect(ctx.createOscillator).toHaveBeenCalledTimes(1);
        ctx.createOscillator.mockClear();
        // Three trilled whistle blasts: a carrier and an LFO each.
        timer.playHourCue();
        expect(ctx.createOscillator).toHaveBeenCalledTimes(6);
    });

    it('holds one wake lock and lets it go', async () => {
        const lock = Object.assign(new EventTarget(), { release: vi.fn() });
        navigator.wakeLock = { request: vi.fn(async () => lock) };
        timer.requestWakeLock();
        timer.requestWakeLock();
        await Promise.resolve();
        timer.requestWakeLock();
        expect(navigator.wakeLock.request).toHaveBeenCalledTimes(1);
        timer.releaseWakeLock();
        expect(lock.release).toHaveBeenCalled();
        timer.requestWakeLock();
        expect(navigator.wakeLock.request).toHaveBeenCalledTimes(2);
    });

    it('asks again after a refused wake lock', async () => {
        navigator.wakeLock = { request: vi.fn(async () => { throw new Error('denied'); }) };
        timer.requestWakeLock();
        await new Promise(resolve => setTimeout(resolve));
        timer.requestWakeLock();
        expect(navigator.wakeLock.request).toHaveBeenCalledTimes(2);
    });
});

function fakeAudioContext() {
    const param = () => ({
        value: 0, setValueAtTime: vi.fn(), linearRampToValueAtTime: vi.fn(),
    });
    const node = extra => ({ connect: vi.fn(target => target), ...extra });
    return {
        state: 'suspended',
        currentTime: 0,
        sampleRate: 44100,
        destination: {},
        resume: vi.fn(async () => {}),
        createBuffer: vi.fn(() => ({})),
        createBufferSource: vi.fn(() => node({ start: vi.fn() })),
        createOscillator: vi.fn(() => node({ frequency: param(), start: vi.fn(), stop: vi.fn() })),
        createGain: vi.fn(() => node({ gain: param() })),
    };
}
