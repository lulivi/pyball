// Pure HTML-builder and formatter functions for the manage page.
// No imports from main.js — receives any needed state as parameters.

import { formatDate } from '../dates.js';
import { t } from '../i18n.js';
import { icon } from '../icons.js';

// Where the "Full help" links of the help panels point.
const DOCS_URL = 'https://github.com/lulivi/pyball/blob/main/docs/';

// The help button that opens the help panel of `topic`.
function buildHelpButton(topic) {
    return `<button class="help-btn" aria-label="${escHtml(t('manage.help.button'))}" onclick="toggleHelp('${topic}')">${icon('circle-help')}</button>`;
}

// The help panel of `topic`, closed: a few sentences and a link to the docs section.
function buildHelpPanel(topic) {
    const doc = DOCS_URL + t(`manage.help.${topic}.doc`);
    const full = t('manage.help.full', { section: t(`manage.help.${topic}.section`) });
    return `<div class="help-panel" id="help-${topic}" hidden>
      ${escHtml(t(`manage.help.${topic}`))}
      <a href="${escHtml(doc)}" target="_blank" rel="noopener">${escHtml(full)}</a>
    </div>`;
}

// A title row with its "?" button, and the panel under it.
function buildHeadWithHelp(titleHtml, topic) {
    return `<div class="step-head"><span class="step-title">${titleHtml}</span>${buildHelpButton(topic)}</div>
    ${buildHelpPanel(topic)}`;
}

// The ids of the players that more than one included row of a callup review names.
function repeatedIds(players) {
    const ids = players.filter(p => !p.excluded && p.player_id).map(p => p.player_id);
    return new Set(ids.filter((id, i) => ids.indexOf(id) !== i));
}

function chipClass(p) {
    if (p.excluded) return 'excl';
    if (p.repeated) return 'warn';
    if (p.player_id) return 'ok';
    if (p.candidates && p.candidates.length > 0) return 'warn';
    return 'err';
}

function chipLabel(p) {
    if (p.excluded) return p.name || p.raw;
    if (p.repeated) return '= ' + p.name;
    if (p.player_id) return '✓ ' + p.name;
    if (p.candidates && p.candidates.length > 0) return '⚠\uFE0E ' + p.raw;
    return '✗ ' + p.raw;
}

function buildChip(i, p, isExpanded) {
    const el = document.createElement('div');
    el.className = 'chip ' + chipClass(p);
    el.innerHTML = `<span class="chip-num">${i + 1}.</span><span class="chip-label">${escHtml(chipLabel(p))}</span>${p.excluded ? '' : `<span class="chev">${icon('chevron-down', 16)}</span>`}`;
    if (!p.excluded) {
        el.onclick = () => { window.toggleChipPanel(i); };
    } else {
        el.onclick = () => { window.includeChip(i); };
        el.title = t('manage.chip.include');
    }
    return el;
}

function buildPanel(i, p) {
    const isWarn = p.candidates && p.candidates.length > 0;
    const div = document.createElement('div');
    div.className = 'chip-panel ' + (isWarn ? 'warn-panel' : 'err-panel');

    div.innerHTML = `
    <div class="panel-header">
      <div class="panel-raw">${t('manage.panel.original')} <span>${escHtml(p.raw)}</span></div>
      <button class="close-x icon-btn" aria-label="${escHtml(t('manage.edit.close'))}" onclick="closePanel()">${icon('x')}</button>
    </div>
    ${isWarn ? buildCandidateList(i, p) : buildSearch(i)}
    <button class="skip-link" onclick="excludePlayer(${i})">${t('manage.panel.skip')}</button>
  `;
    return div;
}

function buildCandidateList(i, p) {
    let html = `<div class="step-label" style="font-size:var(--fs-xs);margin-bottom:4px;">${t('manage.panel.candidates')}</div><div class="cand-list">`;
    p.candidates.forEach(c => {
        const pct = Math.round(c.confidence * 100);
        html += `<div class="cand-item" onclick="pickCandidate(${i},'${c.player_id}')">
      ${escHtml(c.name)} <span class="cand-score">${pct}%</span>
    </div>`;
    });
    html += '</div>';
    return html;
}

function buildSearch(i) {
    return `
    <div class="step-label" style="font-size:var(--fs-xs);margin-bottom:4px;">${t('manage.panel.search')}</div>
    <input class="search-box" id="search-${i}" type="text" placeholder="${t('manage.panel.search_placeholder')}"
      oninput="renderSearchResults(${i})">
    <div id="search-results-${i}" class="cand-list"></div>
  `;
}

function escHtml(s) {
    return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

function escAttr(s) {
    return String(s).replace(/'/g, "\\'");
}

function buildMeetupHeader(date, location) {
    return location
        ? `📅 *${t('callup.title')}: ${formatDate(date)}*\n📍 *${location}*`
        : `📅 *${t('callup.title')}: ${formatDate(date)}*`;
}

function buildRosterText(data) {
    const header = buildMeetupHeader(data.date, data.location);
    const roster = data.players.map((p, i) => `${i + 1}. ${p.name}`).join('\n');
    return roster ? `${header}\n\n${roster}` : header;
}

// The teams of meetup `data` as letters with their fields in the reply: 'A', 'B' and, in a
// triangular, 'C'.
function teamLetters(teams) {
    return teams.teamC ? ['A', 'B', 'C'] : ['A', 'B'];
}

// The name of the goalkeeper of team `letter`, or null.
function goalkeeperName(data, letter) {
    const id = data.teams[`goalkeeper${letter}`];
    return id ? data.players.find(p => p.id === id)?.name ?? null : null;
}

// The teams as the chat text Copy gives: the meetup header, then each team's emoji and name
// over its players, the goalkeeper after 🧤.
function buildTeamsText(data) {
    const teams = data.teams;
    const blocks = teamLetters(teams).map(letter => {
        const keeper = goalkeeperName(data, letter);
        const names = teams[`team${letter}`].map(name => name === keeper ? `🧤 ${name}` : name);
        return `${teams[`emoji${letter}`]} *${teams[`name${letter}`]}*\n${names.join('\n')}`;
    });
    return `${buildMeetupHeader(data.date, data.location)}\n\n${blocks.join('\n\n')}`;
}

// A card per team, in its colour, with its players and the goalkeeper's badge: two side by
// side, a triangular's three stacked.
function buildTeamCards(data) {
    const teams = data.teams;
    const letters = teamLetters(teams);
    const cards = letters.map(letter => {
        const keeper = goalkeeperName(data, letter);
        const name = teams[`name${letter}`];
        const players = teams[`team${letter}`].map(player => `<li>${escHtml(player)}${player === keeper
            ? ` <span class="gk-badge">${t('manage.teams.goalkeeper')}</span>` : ''}</li>`).join('');
        return `<div class="team-card" data-name="${escHtml(name)}">
          <div class="team-card-head"><span class="swatch" style="background:${escHtml(teams[`color${letter}`])}"></span>${escHtml(name)}</div>
          <ul>${players}</ul>
        </div>`;
    }).join('');
    return `<div id="team-cards" class="team-cards${letters.length === 3 ? ' stacked' : ''}">${cards}</div>`;
}

// The steps of the Current tab. `active` is 1, 2 or 3: the steps before it fold into one
// ✓ line with their summary, the ones after it show only their title, greyed out.
// `data` is the meetup, absent in step 1.
function buildSteps(active, body, data) {
    const summaries = {
        1: () => t('manage.step.meetup_done', {
            summary: [formatDate(data.date), data.location].filter(Boolean).join(' · '),
        }),
        2: () => t('manage.step.signup_done', { count: data.players.length, capacity: data.capacity }),
    };
    const titles = { 1: 'manage.step.meetup', 2: 'manage.step.signup', 3: 'manage.step.teams' };
    const topics = { 1: 'meetup', 2: 'signup', 3: 'teams' };
    return [1, 2, 3].map(n => {
        const state = n < active ? 'done' : n === active ? 'active' : 'todo';
        const title = state === 'done' ? escHtml(summaries[n]()) : t(titles[n]);
        return `<section class="step ${state}" data-step="${n}">
      ${buildHeadWithHelp(title, topics[n])}
      ${state === 'active' ? `<div class="step-body">${body}</div>` : ''}
    </section>`;
    }).join('');
}

// What a club with no players still has to do, for the top of step 1; empty otherwise.
function buildFirstRun(playerCount) {
    if (playerCount !== 0) return '';
    const go = tab => `onclick="switchTab('${tab}'); return false;"`;
    return `<div class="first-run">
      <div class="step-label">${t('manage.first_run.title')}</div>
      <ol>
        <li><a href="#settings" ${go('settings')}>${t('manage.first_run.settings')}</a></li>
        <li><a href="#players" ${go('players')}>${t('manage.first_run.players', { count: playerCount })}</a></li>
        <li>${t('manage.first_run.meetup')}</li>
      </ol>
    </div>`;
}

// Step 1 of Current, with no meetup: the creation buttons, then the callup review.
function _buildFreshFlowHTML(playerCount = null) {
    document.getElementById('tab-current').innerHTML = buildSteps(1, `
    <div id="step-paste">
      ${buildFirstRun(playerCount)}
      <button class="btn btn-primary" onclick="createNextMeetup()">${t('manage.fresh.next')}</button>
      <button class="btn btn-secondary" onclick="toggleManualCreate()">${t('manage.fresh.new')}</button>
      <button class="btn btn-secondary" onclick="togglePasteFlow()">${t('manage.fresh.paste')}</button>
      <div id="manual-create-container"></div>
      <div id="paste-flow-container"></div>
    </div>
    <div id="step-review" style="display:none">
      <div class="step-label">${t('manage.review.title')}</div>
      <div id="parsed-date-display" class="date-badge" style="display:none">${icon('calendar', 16)} <span id="parsed-date-text"></span></div>
      <div id="review-legend" class="legend">
        <span class="legend-chip ok">${t('manage.review.legend.ok')}</span>
        <span class="legend-chip warn">${t('manage.review.legend.warn')}</span>
        <span class="legend-chip warn">${t('manage.review.legend.repeated')}</span>
        <span class="legend-chip err">${t('manage.review.legend.err')}</span>
        <span class="legend-chip excl">${t('manage.review.legend.excl')}</span>
      </div>
      <div id="chip-container"></div>
      <button class="btn btn-primary" onclick="confirmReview()">${t('manage.review.create')}</button>
    </div>
  `);
}

// The wins, draws, losses and points of each team of a closed meetup, 3 a win and 1 a draw.
function standings(item) {
    const table = item.teams.map(() => ({ wins: 0, draws: 0, losses: 0, points: 0 }));
    for (const { teams: [a, b], score: [goalsA, goalsB] } of item.rounds) {
        if (goalsA === goalsB) {
            for (const i of [a, b]) { table[i].draws++; table[i].points++; }
            continue;
        }
        const [winner, loser] = goalsA > goalsB ? [a, b] : [b, a];
        table[winner].wins++;
        table[winner].points += 3;
        table[loser].losses++;
    }
    return table;
}

// A team's tile in its colour, with `value` large under its name.
function teamTile(team, value, sub = '') {
    return `<div class="team-tile" style="background:${escHtml(team.color)};color:${escHtml(team.colorText)}">
      <span class="team-tile-name">${escHtml(team.name)}</span>
      <span class="team-tile-value">${escHtml(String(value))}</span>${sub ? `
      <span class="team-tile-sub">${escHtml(sub)}</span>` : ''}
    </div>`;
}

// A coloured dot for `team`, hidden from screen readers.
function dot(team) {
    return `<span class="swatch" style="background:${escHtml(team.color)}" aria-hidden="true"></span>`;
}

// What a collapsed row shows on its right: a classic's score, a triangular's points per
// team, or nothing without a round played.
function rowResult(item) {
    if (!item.rounds.length) return '';
    if (item.teams.length === 3) {
        return standings(item).map((row, i) => `${dot(item.teams[i])}${row.points}`).join(' ');
    }
    const { teams: [a, b], score: [goalsA, goalsB] } = item.rounds[0];
    return `${dot(item.teams[a])}${goalsA} – ${goalsB}${dot(item.teams[b])}`;
}

// One collapsed row of the History list: the date, the location and how many played, and
// the result. `open` = detail panel expanded.
function buildMeetupRow(item, open) {
    const date = escHtml(item.date);
    return `
    <button class="edit-chip history-row" data-date="${date}" aria-expanded="${open}"
      onclick="toggleHistoryRow(this.dataset.date)">
      <div class="chip-text-col">
        <div class="chip-primary">${escHtml(formatDate(item.date))}</div>
        <div class="cand-score">${escHtml([item.location, t('manage.history.players', { count: item.players })].filter(Boolean).join(' · '))}</div>
      </div>
      <span class="history-result">${rowResult(item)}</span>
      <span id="history-arrow-${date}">${icon(open ? 'chevron-down' : 'chevron-right')}</span>
    </button>
    <div class="history-detail" id="history-detail-${date}"></div>`;
}

// A round's score tiles and its goals in order: time, team colour, scorer · assistant.
function buildRound(item, round, label) {
    const [a, b] = round.teams.map(i => item.teams[i]);
    const goals = round.goals.map(goal => {
        const team = goal.team === 'A' ? a : b;
        const who = [goal.scorer, goal.assistant].filter(Boolean).map(escHtml).join(' · ');
        const own = goal.is_own_goal ? ` <span class="cand-score">(${t('manage.history.own_goal')})</span>` : '';
        return `<li><span class="goal-time">${escHtml(goal.timestamp)}</span>${dot(team)}<span>${who}${own}</span></li>`;
    }).join('');
    return `<section class="round">
      ${label ? `<div class="step-label">${escHtml(label)}</div>` : ''}
      <div class="team-tiles">${teamTile(a, round.score[0])}${teamTile(b, round.score[1])}</div>
      ${goals ? `<ol class="goal-timeline">${goals}</ol>` : ''}
    </section>`;
}

// The expanded detail of a closed meetup: a triangular's standings, then each round's
// score and goals, and the actions: share the image and text first, then copy the text,
// the image alone and correcting the result.
function buildMeetupDetail(item) {
    const date = escHtml(item.date);
    const triangular = item.teams.length === 3;
    const table = triangular ? `<div class="team-tiles three">${standings(item).map((row, i) =>
        teamTile(item.teams[i], t('manage.history.points', { points: row.points }),
            t('manage.history.record', row))).join('')}</div>` : '';
    const rounds = item.rounds.map((round, i) =>
        buildRound(item, round, triangular ? t('manage.history.round', { number: i + 1 }) : '')).join('');
    return `
    ${table}
    ${rounds || `<p class="data-help">${t('manage.history.no_result')}</p>`}
    <button class="btn btn-primary" data-date="${date}" onclick="shareStats(this, this.dataset.date)">${t('manage.detail.share')}</button>
    <div class="action-row wrap">
      <button class="btn btn-secondary" data-date="${date}" onclick="copySummary(this.dataset.date)">${t('manage.detail.copy')}</button>
      <button class="btn btn-secondary" data-date="${date}" onclick="downloadStats(this.dataset.date)">${t('manage.detail.download')}</button>
      <button class="btn btn-secondary" data-date="${date}" onclick="openEditMode(this.dataset.date)">${t('manage.detail.fix')}</button>
    </div>`;
}

// Date/location editor for "Convocatoria actual". `data` is activeMatchData
// ({date, location, ...}); `open` toggles edit mode. The closed state is the pencil
// badge shown at the top of the "Editar convocatoria" edit mode (states 1 and 2).
function buildDateLocationEditor(data, open) {
    if (!open) {
        return `<button class="date-badge-btn" onclick="toggleDateLocationEdit()">
      <span>${escHtml(formatDate(data.date))} · ${escHtml(data.location || '')}</span>
      ${icon('pencil', 16)}
    </button>`;
    }
    const [datePart, timePart] = (data.date || '').split('T');
    return `
    <div class="edit-panel">
      <div class="field-label">${t('manage.form.date')}</div>
      <input class="search-box" id="edit-date-input" type="date" value="${escHtml(datePart || '')}">
      <div class="field-label">${t('manage.form.time')}</div>
      <input class="search-box" id="edit-time-input" type="text" inputmode="numeric"
        placeholder="HH:MM" pattern="([01][0-9]|2[0-3]):[0-5][0-9]" value="${escHtml(timePart || '')}">
      <div class="field-label">${t('manage.form.location')}</div>
      <input class="search-box" id="edit-location-input" type="text" value="${escHtml(data.location || '')}">
      <div class="edit-actions">
        <button class="btn-sm primary" onclick="saveDateLocationEdit()">${t('common.save')}</button>
        <button class="btn-sm secondary" onclick="toggleDateLocationEdit()">${t('common.cancel')}</button>
      </div>
    </div>`;
}

// Manual date/hour/location entry for creating a brand-new (empty) meetup.
// Mirrors buildDateLocationEditor's open-state fields, but for creation, not editing.
// The form of a meetup created by hand: today, at the club's `default_hour` and `location`.
function buildManualCreatePanel(open, { location = '', default_hour = '' } = {}) {
    if (!open) return '';
    const today = new Date();
    const pad = n => String(n).padStart(2, '0');
    const defaultDate = `${today.getFullYear()}-${pad(today.getMonth() + 1)}-${pad(today.getDate())}`;
    return `
    <div class="edit-panel">
      <div class="field-label">${t('manage.form.date')}</div>
      <input class="search-box" id="create-date-input" type="date" value="${escHtml(defaultDate)}">
      <div class="field-label">${t('manage.form.time')}</div>
      <input class="search-box" id="create-time-input" type="text" inputmode="numeric"
        placeholder="HH:MM" pattern="([01][0-9]|2[0-3]):[0-5][0-9]" value="${escHtml(default_hour)}">
      <div class="field-label">${t('manage.form.location')}</div>
      <input class="search-box" id="create-location-input" type="text" placeholder="${t('manage.form.location_placeholder')}" value="${escHtml(location)}">
      <div class="edit-actions">
        <button class="btn-sm primary" onclick="confirmManualCreate()">${t('common.create')}</button>
        <button class="btn-sm secondary" onclick="toggleManualCreate()">${t('common.cancel')}</button>
      </div>
    </div>`;
}

// Search input + results container for the add-player widget.
// idPrefix yields #<idPrefix>-search and #<idPrefix>-results; searchFn is the
// oninput handler call as a string, e.g. 'searchEditAdd()'.
function buildAddPlayerPanel(idPrefix, searchFn) {
    return `
    <div style="margin-top:6px;">
      <input class="search-box" id="${idPrefix}-search" type="text" autocomplete="off"
        placeholder="${t('common.search_player')}" oninput="${searchFn}">
      <div id="${idPrefix}-results" class="cand-list"></div>
    </div>`;
}

// Result rows for the add-player widget. opts: { pickFn, team? }.
// pickFn is called as pickFn(id, name[, team]).
function buildAddResults(results, opts) {
    const teamArg = opts.team ? `, '${opts.team}'` : '';
    return results.map(p => {
        const label = p.position === 'portero' ? `${p.name} · ${t('position.portero')}` : p.name;
        return `<div class="cand-item" data-pid="${escHtml(p.id)}" data-pname="${escHtml(p.name)}"
       onclick="${opts.pickFn}(this.dataset.pid, this.dataset.pname${teamArg})">${escHtml(label)}</div>`;
    }).join('');
}

function buildCancelTrigger() {
    return `<button class="btn btn-danger" onclick="cancelMeetup()">${t('manage.cancel_match')}</button>`;
}

// The actions that undo a meetup's work, folded away under the step: empty without any.
function buildDangerZone(buttons) {
    const body = buttons.filter(Boolean).join('');
    if (!body) return '';
    return `<details class="danger-zone">
      <summary>${t('manage.danger_zone')}${icon('chevron-down', 16)}</summary>
      <div class="danger-zone-body">${body}</div>
    </details>`;
}

// The match-sharing switch of the Android app, `on` or off, with its help.
function buildSharing(on) {
    return `<div class="step-head">
      <label class="share-toggle">${escHtml(t('manage.teams.share'))}<input type="checkbox" role="switch" ${on ? 'checked' : ''} onchange="setSharing(this)"></label>
      ${buildHelpButton('sharing')}
    </div>
    ${buildHelpPanel('sharing')}`;
}

function openLinkButton(label, url) {
    return `<a class="btn btn-primary" href="${escHtml(url)}">${escHtml(label)}</a>`;
}

// Create buttons, 2 teams the primary one, reading "Redo" and both secondary once the
// meetup has teams.
function buildTeamButtonsRow(redo = false) {
    const key = redo ? 'redo' : 'create';
    const two = redo ? 'btn-secondary' : 'btn-primary';
    return `
    <div class="action-row">
      <button class="btn ${two} gen-btn" onclick="createOrRegenerateTeams(2, this)">${t(`manage.teams.${key}2`)}</button>
      <button class="btn btn-secondary gen-btn" onclick="createOrRegenerateTeams(3, this)">${t(`manage.teams.${key}3`)}</button>
    </div>`;
}

// "2025-26" for the season that starts in 2025.
function seasonLabel(year) {
    return `${year}-${String(year + 1).slice(2)}`;
}

// The fixed widths of a record's columns, played to points, shared by the standings and
// the player card so that neither depends on the names.
function statColumns() {
    return ['2.2rem', '1.8rem', '1.8rem', '1.8rem', '2.4rem', '2.4rem', '2.4rem']
        .map(width => `<col style="width:${width}">`).join('');
}

// The card of a player, a panel for the place of their row: a line for each of
// `card.seasons`, `[year, scope]` pairs newest first, and for all time, with zeros for a
// player with no finished match. A button runs `moreFn` to show the `card.hidden` older
// seasons left out, and the close button `closeFn`, both with `this.dataset.pid`.
function buildPlayerCard(card, id, name, closeFn, moreFn) {
    const record = scope => scope.players.find(p => p.player_id === id) || {};
    const num = (value, i, all) => `<td class="num${i === all.length - 1 ? ' pts' : ''}">${value ?? 0}</td>`;
    const line = (label, scope) => {
        const p = record(scope);
        return `<tr><td class="label">${escHtml(label)}</td>${[
            p.matches_played, p.wins, p.draws, p.losses, p.goals, p.assists, p.points,
        ].map(num).join('')}</tr>`;
    };
    const heads = ['manage.stats.played', 'manage.card.won', 'manage.card.drawn', 'manage.card.lost',
        'manage.card.goals', 'manage.card.assists', 'manage.stats.points']
        .map((key, i, all) => `<th class="num${i === all.length - 1 ? ' pts' : ''}">${t(key)}</th>`).join('');
    const more = card.hidden > 0
        ? `<button class="btn-sm secondary" data-pid="${escHtml(id)}" onclick="${moreFn}">${t('manage.card.more', { count: card.hidden })}</button>`
        : '';
    return `<div class="edit-panel">
      <div class="chip-primary">${escHtml(name)}</div>
      <table class="stats-table"><colgroup><col>${statColumns()}</colgroup><tr><th></th>${heads}</tr>
        ${card.seasons.map(([year, scope]) => line(seasonLabel(year), scope)).join('')}
        ${line(t('manage.stats.all_time'), card.all_time)}</table>
      <div class="edit-actions">
        ${more}
        <button class="btn-sm secondary" data-pid="${escHtml(id)}"
          onclick="${closeFn}">${t('manage.players.close')}</button>
      </div>
    </div>`;
}

export {
    seasonLabel, statColumns, buildPlayerCard,
    repeatedIds, chipClass, chipLabel, buildChip, buildPanel, buildCandidateList, buildSearch,
    buildAddPlayerPanel, buildAddResults,
    buildCancelTrigger, buildDangerZone, buildTeamButtonsRow, buildDateLocationEditor, openLinkButton, buildSharing,
    buildManualCreatePanel, buildMeetupRow, buildMeetupDetail,
    buildMeetupHeader, buildRosterText, buildTeamsText, buildTeamCards,
    escHtml, escAttr, _buildFreshFlowHTML, buildSteps, buildFirstRun, buildHeadWithHelp,
};
