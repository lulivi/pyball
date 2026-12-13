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
    return escHtml(name);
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

Object.assign(window, { loadStats, pickStatsSeason });

if (location.hash === '#stats') loadStats();
