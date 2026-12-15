import { get } from '../api.js';
import { ready } from '../dates.js';
import { t } from '../i18n.js';
import { escHtml, buildHeadWithHelp, seasonLabel, statColumns } from './views.js';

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
    const rows = players.filter(p => p.matches_played > 0).map((p, i) => `<tr${i < 3 ? ` class="top top-${i + 1}"` : ''}>
      <td class="num">${i + 1}</td><td>${trend(p.points_rank_delta)} ${escHtml(p.name)}</td>
      ${[p.matches_played, p.wins, p.draws, p.losses, p.goals, p.assists].map(v => `<td class="num">${v}</td>`).join('')}
      <td class="num pts">${p.points}</td></tr>`);
    const heads = COLUMNS.map(key => `<th class="num">${t(key)}</th>`).join('');
    // The rank as wide as its digits; the record's columns as the player card has them.
    const digits = String(rows.length).length;
    const cols = `<col style="width:calc(${digits}ch + 8px)"><col>${statColumns()}`;
    return `<table class="stats-table standings"><colgroup>${cols}</colgroup><tr><th class="num">#</th><th>${t('manage.stats.player')}</th>
      ${heads}<th class="num pts">${t('manage.stats.points')}</th></tr>${rows.join('')}</table>`;
}

// The players with a count above zero, most first, then by name as the stats image does.
function ranked(players, count) {
    return players.filter(p => p[count] > 0)
        .sort((a, b) => b[count] - a[count] || a.name.localeCompare(b.name));
}

// The ranking of `count` as bars as long as each count is to the highest.
function buildRanking(players, count, delta) {
    const rows = ranked(players, count);
    const top = rows[0]?.[count];
    return `<ol class="bar-list">${rows.map(p => `<li>
      <span class="bar-name">${escHtml(p.name)} ${trend(p[delta])}</span><span class="num">${p[count]}</span>
      <span class="bar" style="width:${Math.round(p[count] / top * 100)}%"></span></li>`).join('')}</ol>`;
}

// The first letters of the first two words of `name`.
function initials(name) {
    return name.split(/\s+/).slice(0, 2).map(word => [...word][0] ?? '').join('').toUpperCase();
}

// Each pair with both players' initials, their names, one per line, and its count.
function buildPairs(pairs, a, b) {
    const rows = pairs.map(p => {
        const [first, second] = [p[`${a}_name`], p[`${b}_name`]];
        return `<li><span class="avatars" aria-hidden="true"><span>${escHtml(initials(first))}</span><span>${escHtml(initials(second))}</span></span>
          <span class="pair-names"><span>${escHtml(first)}</span><span>${escHtml(second)}</span></span><span class="num">${p.count}</span></li>`;
    });
    return `<ol class="pair-list">${rows.join('')}</ol>`;
}

// A card naming the leader of `count`: the first player, "+N" when N more share the value.
function buildLeader(title, players, count) {
    const [leader, ...rest] = players;
    if (!leader) return '';
    const tied = rest.filter(p => p[count] === leader[count]).length;
    return `<div class="leader-card">
      <span class="leader-title">${t(title)}</span>
      <span class="leader-name">${escHtml(leader.name)}${tied ? ` <span class="cand-score">+${tied}</span>` : ''}</span>
      <span class="leader-value">${leader[count]}</span>
    </div>`;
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
    const chips = [
        ...data.seasons.map(y => [String(y), seasonLabel(y), view === 'season' && y === data.season]),
        ['alltime', t('manage.stats.all_time'), view === 'alltime'],
    ].map(([value, label, selected]) => `<button class="season-chip" aria-pressed="${selected}"
        onclick="pickStatsSeason('${value}')">${escHtml(label)}</button>`);
    const stats = view === 'alltime' ? data.all_time : data.season_stats;
    const played = stats.players.filter(p => p.matches_played > 0);
    el.innerHTML = `${head}
      <div class="chip-row" id="stats-season" role="group" aria-label="${escHtml(t('manage.stats.season'))}">${chips.join('')}</div>
      <div class="leader-cards">
        ${buildLeader('manage.stats.most_points', played, 'points')}
        ${buildLeader('manage.stats.top_scorer', ranked(played, 'goals'), 'goals')}
        ${buildLeader('manage.stats.top_assister', ranked(played, 'assists'), 'assists')}
      </div>
      ${buildSection('manage.stats.standings', buildStandings(stats.players))}
      <div class="stats-halves">
        <div>${buildSection('manage.stats.scorers', buildRanking(stats.players, 'goals', 'goals_rank_delta'))}</div>
        <div>${buildSection('manage.stats.assisters', buildRanking(stats.players, 'assists', 'assists_rank_delta'))}</div>
      </div>
      <div class="stats-halves">
        <div>${buildSection('manage.stats.chemistry', buildPairs(stats.chemistry, 'scorer', 'assistant'))}</div>
        <div>${buildSection('manage.stats.winning_pairs', buildPairs(stats.winning_pairs, 'player_a', 'player_b'))}</div>
      </div>`;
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
