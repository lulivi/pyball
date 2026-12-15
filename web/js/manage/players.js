import { get, post, patch, del } from '../api.js';
import { language, ready } from '../dates.js';
import { t } from '../i18n.js';
import { icon } from '../icons.js';
import { notify, showUndo } from './dialog.js';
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
let menuId = null;         // id of the row whose ⋮ menu is open, or null
let pending = null;        // the deleted player whose DELETE waits for its Undo to expire:
                           // { player, timer, close }, or null
let searchQuery = '';      // current search-box filter text

// ── TAB: PLAYERS ──────────────────────────────────────────────────────
async function loadPlayers() {
    const el = document.getElementById('tab-players');
    el.innerHTML = `<div class="empty-state">${t('common.loading')}</div>`;
    try {
        // A player whose delete waits on its Undo stays hidden.
        players = (await get('/api/players')).filter(p => p.id !== pending?.player.id);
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

// A player's row: name and details, and one ⋮ button opening the card, edit and delete
// actions under it.
function buildRow(p) {
    const posLabel = p.position ? t(`position.${p.position}`) : '—';
    const groupLabel = t(`group.${p.group}`);
    const open = menuId === p.id;
    const pid = `data-pid="${escHtml(p.id)}"`;
    const menu = open ? `<div class="row-menu" id="row-menu-${escHtml(p.id)}">
        <button class="btn-sm secondary card-btn" ${pid} onclick="togglePlayerCard(this.dataset.pid)">${icon('chart-column', 16)} ${t('manage.players.card')}</button>
        <button class="btn-sm secondary edit-btn" ${pid} onclick="togglePlayerEdit(this.dataset.pid)">${icon('pencil', 16)} ${t('manage.edit.button')}</button>
        <button class="btn-sm danger remove-btn" ${pid} onclick="deletePlayerRow(this.dataset.pid)">${icon('trash-2', 16)} ${t('common.delete')}</button>
      </div>` : '';
    return `
    <div class="edit-chip">
      <div class="chip-text-col">
        <div class="chip-primary">${escHtml(p.name)}</div>
        <div class="cand-score">${groupLabel} · ${posLabel}${p.skill ? ` · ${p.skill}/5` : ''}</div>
      </div>
      <button class="menu-btn icon-btn" ${pid} aria-expanded="${open}" aria-controls="row-menu-${escHtml(p.id)}"
        aria-label="${escHtml(t('manage.players.actions', { name: p.name }))}"
        onclick="togglePlayerMenu(this.dataset.pid)">${icon('ellipsis-vertical')}</button>
      ${menu}
    </div>`;
}

// Open the ⋮ menu of a row, closing any other, or close it when it is open.
function togglePlayerMenu(id) {
    menuId = menuId === id ? null : id;
    renderList();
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
        menuId = null;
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
    menuId = null;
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

// How long the Undo of a delete stays offered before the player is deleted.
const UNDO_MS = 6000;

// Hide a player at once and offer Undo; the DELETE goes out only when the offer expires,
// since a player created again would get a new id. A second delete sends the first.
function deletePlayerRow(id) {
    const player = players.find(p => p.id === id);
    if (!player) return;
    sendPending();
    players = players.filter(p => p.id !== id);
    menuId = null;
    const close = showUndo(t('manage.players.deleted', { name: player.name }), undoDelete);
    pending = { player, close, timer: setTimeout(sendPending, UNDO_MS) };
    renderList();
}

// Put the player whose delete is pending back in the list.
function undoDelete() {
    if (!pending) return;
    clearTimeout(pending.timer);
    pending.close();
    players.push(pending.player);
    pending = null;
    renderList();
}

// Send the pending delete now; on a refusal the player comes back.
async function sendPending() {
    if (!pending) return;
    const { player, timer, close } = pending;
    pending = null;
    clearTimeout(timer);
    close();
    try {
        await del(`/api/players/${player.id}`);
    } catch (err) {
        players.push(player);
        renderList();
        notify(t('manage.players.delete_error', { message: err.message }));
    }
}

// Leaving the page sends the pending delete, which keepalive lets outlive the page.
addEventListener('pagehide', () => {
    if (!pending) return;
    clearTimeout(pending.timer);
    fetch(`/api/players/${pending.player.id}`, { method: 'DELETE', keepalive: true });
    pending = null;
});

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
    togglePlayerMenu,
    filterPlayers,
    selectField,
});

if (location.hash === '#players') ready().then(loadPlayers);
