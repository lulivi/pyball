// Dates here use the default settings, `%Y-%m-%d %H:%M`; dates.test.js covers the rest.

import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';

import {
    _buildFreshFlowHTML, buildAddPlayerPanel, buildAddResults, buildCancelTrigger, buildChip,
    buildMeetupDetail, buildMeetupHeader, buildMeetupRow,
    buildDateLocationEditor, buildManualCreatePanel, buildPanel, buildRosterText,
    buildTeamButtonsRow, chipClass, chipLabel, copyLinkButton, escAttr, escHtml, openLinkButton,
} from '../../js/manage/views.js';
import { icon } from '../../js/icons.js';
import { useMessages } from '../messages.js';

const OK = { raw: 'juan', player_id: 'p1', name: 'Juan', candidates: [] };
const WARN = {
    raw: 'dav', player_id: null, name: null,
    candidates: [{ player_id: 'p2', name: 'David', confidence: 0.834 }],
};
const ERR = { raw: 'xyz', player_id: null, name: null, candidates: [] };
const EXCLUDED = { raw: 'manu', player_id: null, name: null, excluded: true };

function render(html) {
    const div = document.createElement('div');
    div.innerHTML = html;
    return div;
}

beforeAll(() => useMessages('es'));

afterEach(() => {
    vi.useRealTimers();
    document.body.innerHTML = '';
});

describe('copied text', () => {
    it('heads the callup with its date and, when set, its location', () => {
        expect(buildMeetupHeader('2026-12-02T20:00', 'Campo'))
            .toBe('📅 *Convocatoria: 2026-12-02 20:00*\n📍 *Campo*');
        expect(buildMeetupHeader('2026-12-02T20:00', ''))
            .toBe('📅 *Convocatoria: 2026-12-02 20:00*');
    });

    it('numbers the roster under the header', () => {
        const data = {
            date: '2026-12-02T20:00', location: 'Campo',
            players: [{ name: 'Ana' }, { name: 'Bea' }],
        };
        expect(buildRosterText(data)).toBe(
            '📅 *Convocatoria: 2026-12-02 20:00*\n📍 *Campo*\n\n1. Ana\n2. Bea',
        );
        expect(buildRosterText({ ...data, players: [] }))
            .toBe('📅 *Convocatoria: 2026-12-02 20:00*\n📍 *Campo*');
    });
});

describe('callup review chips', () => {
    it('classes and labels each recognition state', () => {
        expect([OK, WARN, ERR, EXCLUDED].map(chipClass)).toEqual(['ok', 'warn', 'err', 'excl']);
        expect([OK, WARN, ERR, EXCLUDED].map(chipLabel))
            .toEqual(['✓ Juan', '⚠\uFE0E dav', '✗ xyz', 'manu']);
    });

    it('opens a chip panel on click, or includes an excluded chip', () => {
        window.toggleChipPanel = vi.fn();
        window.includeChip = vi.fn();
        const chip = buildChip(2, { ...ERR, raw: '<b>' });
        expect(chip.querySelector('.chip-num').textContent).toBe('3.');
        expect(chip.querySelector('.chip-label').textContent).toBe('✗ <b>');
        chip.click();
        expect(window.toggleChipPanel).toHaveBeenCalledWith(2);

        const excluded = buildChip(0, EXCLUDED);
        expect(excluded.querySelector('.chev')).toBeNull();
        expect(excluded.title).toBe('Clic para incluir');
        excluded.click();
        expect(window.includeChip).toHaveBeenCalledWith(0);
    });

    it('lists candidates with their score for a doubtful chip', () => {
        const panel = buildPanel(1, WARN);
        expect(panel.className).toBe('chip-panel warn-panel');
        const item = panel.querySelector('.cand-item');
        expect(item.textContent.replace(/\s+/g, ' ').trim()).toBe('David 83%');
        expect(item.getAttribute('onclick')).toBe("pickCandidate(1,'p2')");
        expect(panel.querySelector('.skip-link').getAttribute('onclick')).toBe('excludePlayer(1)');
    });

    it('offers a search for an unknown chip', () => {
        const panel = buildPanel(4, ERR);
        expect(panel.className).toBe('chip-panel err-panel');
        expect(panel.querySelector('#search-4').getAttribute('oninput'))
            .toBe('renderSearchResults(4)');
        expect(panel.querySelector('#search-results-4')).not.toBeNull();
    });
});

describe('meetup rows and editors', () => {
    it('renders a history row, arrow by open state, and its detail', () => {
        const item = { date: '2026-12-02T20:00', location: 'Campo' };
        const row = render(buildMeetupRow(item, false));
        expect(row.querySelector('.chip-primary').textContent).toBe('2026-12-02 20:00');
        expect(row.querySelector('.cand-score').textContent).toBe('Campo');
        expect(row.querySelector('#history-arrow-2026-12-02T20\\:00').innerHTML).toBe(render(icon('chevron-right')).innerHTML);
        expect(render(buildMeetupRow(item, true)).innerHTML).toContain(render(icon('chevron-down')).innerHTML);

        const detail = render(buildMeetupDetail(item.date, 'A 2 - 1 B <ok>'));
        expect(detail.querySelector('.summary-box').textContent).toBe('A 2 - 1 B <ok>');
        expect([...detail.querySelectorAll('button')].map(b => b.dataset.date))
            .toEqual(Array(4).fill(item.date));
    });

    it('shows the date badge closed and the date, time and location fields open', () => {
        const data = { date: '2026-12-02T20:00', location: 'Campo & co' };
        expect(render(buildDateLocationEditor(data, false)).textContent)
            .toContain('2026-12-02 20:00 · Campo & co');
        const open = render(buildDateLocationEditor(data, true));
        expect([
            open.querySelector('#edit-date-input').value,
            open.querySelector('#edit-time-input').value,
            open.querySelector('#edit-location-input').value,
        ]).toEqual(['2026-12-02', '20:00', 'Campo & co']);
        const empty = render(buildDateLocationEditor({ date: null }, true));
        expect(empty.querySelector('#edit-date-input').value).toBe('');
        expect(empty.querySelector('#edit-location-input').value).toBe('');
    });

    it('prefills a new meetup with today at 20:00, and renders nothing closed', () => {
        vi.useFakeTimers({ toFake: ['Date'] });
        vi.setSystemTime(new Date(2026, 0, 5, 12));
        const panel = render(buildManualCreatePanel(true));
        expect(panel.querySelector('#create-date-input').value).toBe('2026-01-05');
        expect(panel.querySelector('#create-time-input').value).toBe('20:00');
        expect(buildManualCreatePanel(false)).toBe('');
    });

    it('renders add-player results, gloves on goalkeepers, with the team argument', () => {
        const panel = render(buildAddPlayerPanel('edit-add', 'searchEditAdd()'));
        expect(panel.querySelector('#edit-add-search').getAttribute('oninput'))
            .toBe('searchEditAdd()');
        expect(panel.querySelector('#edit-add-results')).not.toBeNull();

        const players = [{ id: 'p1', name: 'Ana', position: 'portero' }, { id: 'p2', name: 'Bea' }];
        const rows = render(buildAddResults(players, { pickFn: 'pickEditAdd', team: 'B' }))
            .querySelectorAll('.cand-item');
        expect([...rows].map(r => r.textContent)).toEqual(['Ana · Portero', 'Bea']);
        expect(rows[0].dataset).toMatchObject({ pid: 'p1', pname: 'Ana' });
        expect(rows[0].getAttribute('onclick'))
            .toBe("pickEditAdd(this.dataset.pid, this.dataset.pname, 'B')");
        expect(render(buildAddResults(players, { pickFn: 'pick' }))
            .querySelector('.cand-item').getAttribute('onclick'))
            .toBe('pick(this.dataset.pid, this.dataset.pname)');
    });

    it('renders the action buttons', () => {
        expect(render(buildCancelTrigger()).textContent).toBe('Cancelar partido');
        const gen = render(buildTeamButtonsRow()).querySelectorAll('.gen-btn');
        expect([...gen].map(b => b.getAttribute('onclick')))
            .toEqual(['createOrRegenerateTeams(2, this)', 'createOrRegenerateTeams(3, this)']);
        const link = render(copyLinkButton('Link', '/match?a=1&b=2')).querySelector('button');
        expect([link.dataset.url, link.textContent]).toEqual(['/match?a=1&b=2', 'Link']);
        const open = render(openLinkButton('↗️ Open', '/match?a=1&b=2')).querySelector('a');
        expect([open.getAttribute('href'), open.target, open.textContent])
            .toEqual(['/match?a=1&b=2', '', '↗️ Open']);
    });

    it('builds the fresh flow: creation buttons, then a hidden review step', () => {
        document.body.innerHTML = '<div id="tab-current"></div>';
        _buildFreshFlowHTML();
        expect(document.querySelector('#step-paste').textContent).toContain('Pegar convocatoria');
        expect(document.querySelector('#step-review').style.display).toBe('none');
        expect(document.querySelector('#chip-container')).not.toBeNull();
    });
});

describe('escaping', () => {
    it('escapes HTML and quotes for attributes', () => {
        expect(escHtml('<a href="x">&</a>')).toBe('&lt;a href=&quot;x&quot;&gt;&amp;&lt;/a&gt;');
        expect(escHtml(7)).toBe('7');
        expect(escAttr("D'Angelo")).toBe("D\\'Angelo");
    });
});
