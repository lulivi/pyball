import { get } from '../api.js';
import { ready } from '../dates.js';
import { t } from '../i18n.js';
import { escHtml, buildHeadWithHelp, seasonLabel } from './views.js';

// ── STATE ────────────────────────────────────────────────────────────────
let data = null;          // the last /api/stats reply
let view = 'season';      // 'season' or 'alltime': what the picker shows

// The triangle, dash or nothing that shows how far a player moved in a ranking.
function trend(delta) {
    if (delta == null) return '';
    if (delta > 0) return '<span class="up">▲</span>';
    if (delta < 0) return '<span class="down">▼</span>';
    return '<span class="same">–</span>';
}

const COLUMNS = ['manage.stats.played', 'manage.card.won', 'manage.card.drawn', 'manage.card.lost',
    'manage.card.goals', 'manage.card.assists'];

// The standings as the stats image draws them: rank, player with their rank change, the
// record, goals and assists, and the points last and highlighted.
function buildStandings(players) {
    const rows = players.filter(p => p.matches_played > 0).map((p, i) => `<tr>
      <td class="num">${i + 1}</td><td>${trend(p.points_rank_delta)} ${escHtml(p.name)}</td>
      ${[p.matches_played, p.wins, p.draws, p.losses, p.goals, p.assists].map(v => `<td class="num">${v}</td>`).join('')}
      <td class="num pts">${p.points}</td></tr>`);
    const heads = COLUMNS.map(key => `<th class="num">${t(key)}</th>`).join('');
    // Fixed widths, so that the columns do not depend on the names.
    const widths = ['1.8rem', '', '2.2rem', '1.8rem', '1.8rem', '1.8rem', '2.4rem', '2.4rem', '2.4rem'];
    const cols = widths.map(w => `<col${w ? ` style="width:${w}"` : ''}>`).join('');
    return `<table class="stats-table standings"><colgroup>${cols}</colgroup><tr><th class="num">#</th><th>${t('manage.stats.player')}</th>
      ${heads}<th class="num pts">${t('manage.stats.points')}</th></tr>${rows.join('')}</table>`;
}

// The players with a count above zero, most first, then by name as the stats image does.
function buildRanking(players, count, delta) {
    const rows = players.filter(p => p[count] > 0)
        .sort((a, b) => b[count] - a[count] || a.name.localeCompare(b.name))
        .map(p => `<tr><td>${escHtml(p.name)} ${trend(p[delta])}</td><td class="num">${p[count]}</td></tr>`);
    return `<table class="stats-table"><colgroup><col><col style="width:3rem"></colgroup>${rows.join('')}</table>`;
}

function buildPairs(pairs, a, b) {
    const rows = pairs.map(p => `<tr><td>${escHtml(p[`${a}_name`])} + ${escHtml(p[`${b}_name`])}</td><td class="num">${p.count}</td></tr>`);
    return `<table class="stats-table"><colgroup><col><col style="width:3rem"></colgroup>${rows.join('')}</table>`;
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
      <div class="stats-halves">
        <div>${buildSection('manage.stats.scorers', buildRanking(stats.players, 'goals', 'goals_rank_delta'))}</div>
        <div>${buildSection('manage.stats.assisters', buildRanking(stats.players, 'assists', 'assists_rank_delta'))}</div>
      </div>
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

if (location.hash === '#stats') ready().then(loadStats);
