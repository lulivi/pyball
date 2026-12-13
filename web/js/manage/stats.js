import { get } from '../api.js';
import { t } from '../i18n.js';
import { escHtml, buildHeadWithHelp } from './views.js';

// ── STATE ────────────────────────────────────────────────────────────────
let data = null;          // the last /api/stats reply
let view = 'season';      // 'season' or 'alltime': what the picker shows

// "2025-26" for the season that starts in 2025.
function seasonLabel(year) {
    return `${year}-${String(year + 1).slice(2)}`;
}

// The triangle, dash or nothing that shows how far a player moved in a ranking.
function trend(delta) {
    if (delta == null) return '';
    if (delta > 0) return '<span class="up">▲</span>';
    if (delta < 0) return '<span class="down">▼</span>';
    return '<span class="same">–</span>';
}

function nameLink(id, name) {
    return `<button class="link" data-pid="${escHtml(id)}" data-name="${escHtml(name)}"
      onclick="openPlayerCard(this.dataset.pid, this.dataset.name)">${escHtml(name)}</button>`;
}

function buildStandings(players) {
    const rows = players.filter(p => p.matches_played > 0).map((p, i) => `
      <tr><td>${i + 1}</td><td>${nameLink(p.player_id, p.name)} ${trend(p.points_rank_delta)}</td>
      <td>${p.points}</td><td>${p.matches_played}</td><td>${p.wins}-${p.draws}-${p.losses}</td></tr>`);
    return `<table class="stats-table"><tr><th></th><th>${t('manage.stats.player')}</th>
      <th>${t('manage.stats.points')}</th><th>${t('manage.stats.played')}</th>
      <th>${t('manage.stats.record')}</th></tr>${rows.join('')}</table>`;
}

// The players with a count above zero, most first, then by name as the stats image does.
function buildRanking(players, count, delta) {
    const rows = players.filter(p => p[count] > 0)
        .sort((a, b) => b[count] - a[count] || a.name.localeCompare(b.name))
        .map(p => `<tr><td>${nameLink(p.player_id, p.name)} ${trend(p[delta])}</td><td>${p[count]}</td></tr>`);
    return `<table class="stats-table">${rows.join('')}</table>`;
}

function buildPairs(pairs, a, b) {
    const rows = pairs.map(p => `<tr><td>${nameLink(p[`${a}_id`], p[`${a}_name`])} + ${nameLink(p[`${b}_id`], p[`${b}_name`])}</td><td>${p.count}</td></tr>`);
    return `<table class="stats-table">${rows.join('')}</table>`;
}

function buildSection(title, body) {
    return `<div class="step-label">${t(title)}</div>${body}`;
}

function render() {
    const el = document.getElementById('tab-stats');
    const head = buildHeadWithHelp(t('manage.tab.stats'), 'stats');
    if (!data.seasons.length) {
        el.innerHTML = `${head}<div class="empty-state">${t('manage.stats.empty')}</div>`;
        return;
    }
    const options = [
        ...data.seasons.map(y => [String(y), seasonLabel(y), view === 'season' && y === data.season]),
        ['alltime', t('manage.stats.all_time'), view === 'alltime'],
    ].map(([value, label, selected]) =>
        `<option value="${value}"${selected ? ' selected' : ''}>${escHtml(label)}</option>`);
    const stats = view === 'alltime' ? data.all_time : data.season_stats;
    el.innerHTML = `${head}
      <select class="search-box" id="stats-season" onchange="pickStatsSeason(this.value)">${options.join('')}</select>
      ${buildSection('manage.stats.standings', buildStandings(stats.players))}
      ${buildSection('manage.stats.scorers', buildRanking(stats.players, 'goals', 'goals_rank_delta'))}
      ${buildSection('manage.stats.assisters', buildRanking(stats.players, 'assists', 'assists_rank_delta'))}
      ${buildSection('manage.stats.chemistry', buildPairs(stats.chemistry, 'scorer', 'assistant'))}
      ${buildSection('manage.stats.winning_pairs', buildPairs(stats.winning_pairs, 'player_a', 'player_b'))}`;
}

async function fetchStats(season) {
    const el = document.getElementById('tab-stats');
    try {
        data = await get(season ? `/api/stats?season=${season}` : '/api/stats');
    } catch (e) {
        el.innerHTML = `<div class="empty-state">${t('manage.stats.load_error')}</div>`;
        return false;
    }
    return true;
}

// Open the tab on the current season, or the newest one with finished meetups.
async function loadStats() {
    document.getElementById('tab-stats').innerHTML = `<div class="empty-state">${t('common.loading')}</div>`;
    view = 'season';
    if (await fetchStats()) render();
}

// The picker's choice: a season starts in that year; all time is already in the reply.
async function pickStatsSeason(value) {
    if (value === 'alltime') {
        view = 'alltime';
    } else {
        view = 'season';
        if (!await fetchStats(value)) return;
    }
    render();
}

// The card of a player: the record in the season the Stats tab shows (the current one from
// any other tab) and in all time, with zeros for a player with no finished match.
async function openPlayerCard(id, name) {
    let stats = data;
    if (!document.getElementById('tab-stats').classList.contains('active')) {
        try {
            stats = await get('/api/stats');
        } catch (e) {
            alert(t('manage.stats.load_error'));
            return;
        }
    }
    const record = scope => scope.players.find(p => p.player_id === id) || {};
    const cell = (value = 0) => `<td>${value}</td>`;
    const [season, allTime] = [record(stats.season_stats), record(stats.all_time)];
    const rows = [
        ['played', 'matches_played'], ['wins', 'wins'], ['draws', 'draws'], ['losses', 'losses'],
        ['goals', 'goals'], ['assists', 'assists'], ['points', 'points'],
    ].map(([label, key]) => `<tr><td>${t(`manage.card.${label}`)}</td>${cell(season[key])}${cell(allTime[key])}</tr>`);
    const seasonTitle = stats.season == null ? t('manage.card.season') : seasonLabel(stats.season);
    closePlayerCard();
    const card = document.createElement('div');
    card.className = 'modal-backdrop';
    card.id = 'player-card';
    card.setAttribute('onclick', 'if (event.target === this) closePlayerCard()');
    card.innerHTML = `<div class="modal" role="dialog" aria-label="${escHtml(name)}">
      <div class="step-head"><span class="step-title">${escHtml(name)}</span>
        <button class="help-btn" aria-label="${escHtml(t('manage.card.close'))}" onclick="closePlayerCard()">✕</button></div>
      <table class="stats-table"><tr><th></th><th>${escHtml(seasonTitle)}</th><th>${t('manage.stats.all_time')}</th></tr>
      ${rows.join('')}</table></div>`;
    document.body.appendChild(card);
}

function closePlayerCard() {
    document.getElementById('player-card')?.remove();
}

Object.assign(window, { loadStats, pickStatsSeason, openPlayerCard, closePlayerCard });

if (location.hash === '#stats') loadStats();
