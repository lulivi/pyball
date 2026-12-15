import { get, post, patch, del } from '../api.js';
import { language, ready } from '../dates.js';
import { t } from '../i18n.js';
import { icon } from '../icons.js';
import { ask, notify } from './dialog.js';
import { escHtml, escAttr, buildHeadWithHelp, buildPlayerCard } from './views.js';

// ── STATE ────────────────────────────────────────────────────────────────
let players = [];          // [{id, name, group, position, skill?}, ...]
let createOpen = false;
let bulkOpen = false;      // the "add several" textarea open?
let bulkResult = '';       // what the last "add several" did, shown under the buttons
let cardId = null;         // id of the row whose card is open, or null
let cardStats = null;      // the /api/stats reply of the open card: its all-time stats and seasons
let cardSeasons = {};      // season year -> the stats of that season, for the open card
let cardAll = false;       // the open card shows every season, not just the latest ones
let editingId = null;      // id of the row currently in edit mode, or null
let searchQuery = '';      // current search-box filter text

// ── TAB: PLAYERS ──────────────────────────────────────────────────────
async function loadPlayers() {
    const el = document.getElementById('tab-players');
    el.innerHTML = `<div class="empty-state">${t('common.loading')}</div>`;
    try {
        players = await get('/api/players');
    } catch (e) {
        el.innerHTML = `<div class="empty-state">${t('manage.players.load_error')}</div>`;
        return;
    }
    render();
}

function render() {
    const createPanel = createOpen ? buildCreatePanel() : '';
    document.getElementById('tab-players').innerHTML = `
    ${buildHeadWithHelp(`<span id="player-count-label">${t('manage.players.title', { count: players.length })}</span>`, 'players')}
    <div class="edit-actions" style="margin-bottom:8px;">
      <button class="btn-sm secondary" onclick="togglePlayerCreate()">
        ${createOpen ? t('manage.players.close') : t('manage.players.new')}</button>
      <button class="btn-sm secondary" onclick="toggleBulkAdd()">
        ${bulkOpen ? t('manage.players.close') : t('manage.players.bulk')}</button>
    </div>
    ${createPanel}
    ${bulkOpen ? buildBulkPanel() : ''}
    ${bulkResult ? `<p class="data-help" id="bulk-result">${escHtml(bulkResult)}</p>` : ''}
    <input class="search-box" id="player-search" type="text" placeholder="${t('common.search_player')}"
      value="${escHtml(searchQuery)}" oninput="filterPlayers()">
    <div id="player-list">${_visiblePlayersHtml()}</div>
  `;
}

// Re-render only the player list (and its count), preserving the search box's
// current text/focus and the create-panel state — used by row-level actions
// (edit/save/delete) so they don't blow away an active search filter.
function renderList() {
    document.getElementById('player-list').innerHTML = _visiblePlayersHtml();
    const countLabel = document.getElementById('player-count-label');
    if (countLabel) countLabel.textContent = t('manage.players.title', { count: players.length });
}

function _visiblePlayersHtml() {
    const sorted = [...players].sort((a, b) => {
        if (a.group !== b.group) return a.group === 'regular' ? -1 : 1;
        return a.name.localeCompare(b.name, language());
    });
    const visible = searchQuery
        ? sorted.filter(p => p.name.toLowerCase().includes(searchQuery))
        : sorted;
    const row = p => editingId === p.id ? buildEditRow(p) : cardId === p.id
        ? buildPlayerCard(cardData(), p.id, p.name, 'togglePlayerCard(this.dataset.pid)', 'showAllSeasons()') : buildRow(p);
    return visible.map(row).join('');
}

function filterPlayers() {
    searchQuery = document.getElementById('player-search').value.trim().toLowerCase();
    renderList();
}

function buildRow(p) {
    const posLabel = p.position ? t(`position.${p.position}`) : '—';
    const groupLabel = t(`group.${p.group}`);
    return `
    <div class="edit-chip">
      <div class="chip-text-col">
        <div class="chip-primary">${escHtml(p.name)}</div>
        <div class="cand-score">${groupLabel} · ${posLabel}${p.skill ? ` · ${p.skill}/5` : ''}</div>
      </div>
      <button class="btn-sm secondary card-btn icon-btn" data-pid="${escHtml(p.id)}"
        data-name="${escHtml(p.name)}" aria-label="${escHtml(t('manage.tab.stats'))}"
        onclick="togglePlayerCard(this.dataset.pid)">${icon('chart-column')}</button>
      <button class="btn-sm secondary edit-btn icon-btn" data-pid="${escHtml(p.id)}"
        aria-label="${escHtml(t('manage.edit.button'))}"
        onclick="togglePlayerEdit(this.dataset.pid)">${icon('pencil')}</button>
      <button class="remove-btn icon-btn" data-pid="${escHtml(p.id)}" aria-label="${escHtml(t('common.delete'))}"
        onclick="deletePlayerRow(this.dataset.pid)">${icon('x')}</button>
    </div>`;
}

function buildFieldsForm(idPrefix, values) {
    const groupPill = (value, label) => `
      <div class="pill${values.group === value ? ' sel' : ''}" data-value="${value}"
        onclick="selectField('${idPrefix}-group', this)">${label}</div>`;
    const posPill = (value, label) => `
      <div class="pill${values.position === value ? ' sel-pos' : ''}" data-value="${value || ''}"
        onclick="selectField('${idPrefix}-position', this)">${label}</div>`;
    const skillPill = value => `
      <div class="pill${(values.skill || '') === value ? ' sel' : ''}" data-value="${value}"
        onclick="selectField('${idPrefix}-skill', this)">${value || t('common.none_m')}</div>`;
    return `
    <input class="search-box" id="${idPrefix}-name" type="text" placeholder="${t('manage.players.name')}"
      value="${escHtml(values.name || '')}">
    <div class="field-label">${t('manage.players.group')}</div>
    <div class="pill-row" id="${idPrefix}-group" data-selected="${values.group}">
      ${groupPill('regular', t('group.regular'))}${groupPill('substitute', t('group.substitute'))}
    </div>
    <div class="field-label">${t('manage.players.position')}</div>
    <div class="pill-row" id="${idPrefix}-position" data-selected="${values.position || ''}">
      ${posPill('', t('common.none_f'))}${posPill('portero', t('position.portero'))}${posPill('defensa', t('position.defensa'))}
      ${posPill('centrocampista', t('position.centrocampista_short'))}${posPill('delantero', t('position.delantero'))}
    </div>
    <div class="field-label">${t('manage.players.skill')}</div>
    <div class="pill-row" id="${idPrefix}-skill" data-selected="${values.skill || ''}">
      ${['', 1, 2, 3, 4, 5].map(skillPill).join('')}
    </div>`;
}

function buildCreatePanel() {
    return `
    <div class="edit-panel">
      ${buildFieldsForm('create', { group: 'substitute', position: '', skill: null })}
      <button class="btn btn-primary" style="margin-top:8px;" onclick="createPlayer()">${t('common.create')}</button>
    </div>`;
}

function buildBulkPanel() {
    return `
    <div class="edit-panel">
      <textarea class="paste-area" id="bulk-names" placeholder="${t('manage.players.bulk_placeholder')}"></textarea>
      <button class="btn btn-primary" style="margin-top:8px;" onclick="addSeveralPlayers()">${t('manage.players.bulk_add')}</button>
    </div>`;
}

function buildEditRow(p) {
    return `
    <div class="edit-panel">
      ${buildFieldsForm('edit', p)}
      <div class="edit-actions" style="margin-top:8px;">
        <button class="btn-sm primary" data-pid="${escHtml(p.id)}"
          onclick="savePlayerEdit(this.dataset.pid)">${t('common.save')}</button>
        <button class="btn-sm secondary" onclick="togglePlayerEdit(null)">${t('common.cancel')}</button>
      </div>
    </div>`;
}

function selectField(containerId, el) {
    const container = document.getElementById(containerId);
    container.dataset.selected = el.dataset.value;
    Array.from(container.children).forEach(child => child.classList.remove('sel', 'sel-pos'));
    el.classList.add(containerId.endsWith('-position') ? 'sel-pos' : 'sel');
}

async function togglePlayerCreate() {
    createOpen = !createOpen;
    bulkOpen = false;
    render();
}

function toggleBulkAdd() {
    bulkOpen = !bulkOpen;
    createOpen = false;
    bulkResult = '';
    render();
}

// Add one regular per non-empty line, skipping the names the club already has.
async function addSeveralPlayers() {
    const known = new Set(players.map(p => p.name.toLowerCase()));
    const names = document.getElementById('bulk-names').value.split('\n')
        .map(line => line.trim()).filter(Boolean);
    let added = 0;
    let skipped = 0;
    for (const name of names) {
        if (known.has(name.toLowerCase())) { skipped++; continue; }
        try {
            players.push(await post('/api/players', { name, group: 'regular', position: null, skill: null }));
        } catch (err) {
            notify(t('manage.players.create_error', { message: err.message }));
            break;
        }
        known.add(name.toLowerCase());
        added++;
    }
    bulkOpen = false;
    bulkResult = t('manage.players.bulk_result', { added, skipped });
    render();
}

// The seasons a card shows when it is not asked for all: the latest ones.
const CARD_SEASONS = 5;

// What the open card draws: the seasons it shows, newest first, all time and how many older
// seasons are left out.
function cardData() {
    const years = cardStats.seasons.slice(0, cardAll ? undefined : CARD_SEASONS);
    return {
        seasons: years.map(year => [year, cardSeasons[year]]),
        all_time: cardStats.all_time,
        hidden: cardStats.seasons.length - years.length,
    };
}

// Fetch the stats of the seasons the open card shows and does not have yet.
async function loadCardSeasons() {
    const years = cardData().seasons.map(([year]) => year).filter(year => !cardSeasons[year]);
    const replies = await Promise.all(years.map(year => get(`/api/stats?season=${year}`)));
    years.forEach((year, i) => { cardSeasons[year] = replies[i].season_stats; });
}

// Open the card of a player in place of their row, or close it when it is open; one at a time.
async function togglePlayerCard(id) {
    if (cardId === id) {
        cardId = null;
    } else {
        try {
            cardStats = await get('/api/stats');
            cardSeasons = cardStats.season == null ? {} : { [cardStats.season]: cardStats.season_stats };
            cardAll = false;
            await loadCardSeasons();
        } catch (e) {
            notify(t('manage.stats.load_error'));
            return;
        }
        cardId = id;
        editingId = null;
    }
    renderList();
}

// Show every season on the open card, fetching the older ones.
async function showAllSeasons() {
    cardAll = true;
    try {
        await loadCardSeasons();
    } catch (e) {
        cardAll = false;
        notify(t('manage.stats.load_error'));
        return;
    }
    renderList();
}

function togglePlayerEdit(id) {
    editingId = id;
    cardId = null;
    renderList();
}

async function createPlayer() {
    const name = document.getElementById('create-name').value.trim();
    if (!name) { notify(t('error.player_name_empty')); return; }
    const group = document.getElementById('create-group').dataset.selected;
    const position = document.getElementById('create-position').dataset.selected || null;
    const skill = Number(document.getElementById('create-skill').dataset.selected) || null;
    try {
        const created = await post('/api/players', { name, group, position, skill });
        players.push(created);
    } catch (err) {
        notify(t('manage.players.create_error', { message: err.message }));
        return;
    }
    createOpen = false;
    render();
}

async function savePlayerEdit(id) {
    const name = document.getElementById('edit-name').value.trim();
    if (!name) { notify(t('error.player_name_empty')); return; }
    const group = document.getElementById('edit-group').dataset.selected;
    const position = document.getElementById('edit-position').dataset.selected || null;
    const skill = Number(document.getElementById('edit-skill').dataset.selected) || null;
    let updated;
    try {
        updated = await patch(`/api/players/${id}`, { name, group, position, skill });
    } catch (err) {
        notify(t('manage.players.save_error', { message: err.message }));
        return;
    }
    players = players.map(p => p.id === id ? updated : p);
    editingId = null;
    renderList();
}

async function deletePlayerRow(id) {
    const player = players.find(p => p.id === id);
    if (!player) return;
    if (!await ask(t('manage.players.confirm_delete', { name: player.name }), 'common.delete')) return;
    try {
        await del(`/api/players/${id}`);
    } catch (err) {
        notify(t('manage.players.delete_error', { message: err.message }));
        return;
    }
    players = players.filter(p => p.id !== id);
    renderList();
}

Object.assign(window, {
    loadPlayers,
    togglePlayerCreate,
    toggleBulkAdd,
    addSeveralPlayers,
    createPlayer,
    togglePlayerEdit,
    togglePlayerCard,
    showAllSeasons,
    savePlayerEdit,
    deletePlayerRow,
    filterPlayers,
    selectField,
});

if (location.hash === '#players') ready().then(loadPlayers);
