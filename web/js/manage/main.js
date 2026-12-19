import { get, post, put, patch, del, ApiError } from '../api.js';
import {
    chipClass, chipLabel, buildChip, buildPanel, buildCandidateList, buildSearch,
    buildAddPlayerPanel, buildAddResults,
    buildCancelTrigger, buildDangerZone, buildTeamButtonsRow, buildDateLocationEditor, openLinkButton, buildSharing,
    buildManualCreatePanel, buildMeetupRow, buildMeetupDetail,
    buildRosterText, buildTeamsText, buildTeamCards,
    escHtml, escAttr, _buildFreshFlowHTML, buildSteps, buildHeadWithHelp,
} from './views.js';
import { clubSettings, formatDate, loadSettings, ready } from '../dates.js';
import { ask, askNumber, askWithPicture, notify } from './dialog.js';
import { t as tr, translatePage } from '../i18n.js';
import { icon } from '../icons.js';
import '../tabs.js';

// ── STATE ────────────────────────────────────────────────────────────────────
let allPlayers = [];        // [{id, name}, ...] from /api/players
let parsedPlayers = [];     // [{raw, player_id, name, confidence, candidates, excluded}, ...]
let expandedIdx = null;     // which chip is expanded
let lastParsedDate = null;  // ISO date from callup header, e.g. "2026-05-25T20:00"
// state-driven page state (null = state 0; populated = state 1 or 2)
let activeMatchData = null;
let editTeams = { A: [], B: [], C: [], R: [] };  // {id, name}[] per team letter — working copies ('R' = teamless roster)
let editTeamLetters = ['A', 'B'];          // ['A','B'], ['A','B','C'] or ['R'] — set when panel opens
let editGoalkeepers = { A: null, B: null, C: null }; // playerId | null per team letter
let editReplacingPlayer = null; // {id, name, team: 'A'|'B'|'C'|'R'} | null
let editAddOpenTeam = null;     // edit panel: 'A' | 'B' | 'C' | 'R' | null — which column's add widget is open
let editAddQuery = '';          // edit panel: current add search text
let manualCreateOpen = false;   // manual create-date/location form open?
let pasteFlowOpen = false;      // paste-a-callup textarea revealed?
let dateLocationEditOpen = false; // date/location edit panel open?
let editPanelOpen = false; // edit panel open? (hides the other buttons of state 1 / state 2)
let expandedHistoryDate = null; // which History row is expanded, if any
let historyItems = {};      // date -> the closed meetup of that History row
let summaries = {};         // date -> the summary text of that closed meetup, once fetched

// ── TAB SWITCHING ────────────────────────────────────────────────────────────
const TABS = ['players', 'current', 'history', 'stats', 'settings'];

// Show a tab and keep it in the URL hash, so a reload stays on it.
function showTab(name) {
    document.querySelectorAll('.tab-view').forEach(v => v.classList.toggle('active', v.id === 'tab-' + name));
    document.querySelectorAll('.tab-btn').forEach(b => {
        const selected = b.dataset.tab === name;
        b.classList.toggle('active', selected);
        b.setAttribute('aria-selected', selected);
        b.tabIndex = selected ? 0 : -1;
    });
    history.replaceState(null, '', '#' + name);
}

function switchTab(name) {
    showTab(name);
    if (name === 'history') loadHistory();
    if (name === 'players') window.loadPlayers();
    if (name === 'stats') window.loadStats();
    if (name === 'settings') window.loadConfig();
}

// Open or close the help panel of a topic.
function toggleHelp(topic) {
    const panel = document.getElementById('help-' + topic);
    panel.hidden = !panel.hidden;
}

// Fill the help heads that sit in the markup of the History and Settings tabs.
function renderHelpSlots() {
    document.querySelectorAll('[data-help]').forEach(slot => {
        slot.innerHTML = buildHeadWithHelp(tr(slot.dataset.title), slot.dataset.help);
    });
}

// The tab the URL hash names, Current when it names none.
function hashTab() {
    const name = location.hash.slice(1);
    return TABS.includes(name) ? name : 'current';
}

// ── NO ACTIVE MEETUP: three creation actions ─────────────────────────────────
async function createNextMeetup() {
    let data;
    try {
        data = await post('/api/meetups/next', {});
    } catch (err) {
        notify(tr('common.error', { message: err.message }));
        return;
    }
    activeMatchData = data;
    manualCreateOpen = false;
    pasteFlowOpen = false;
    renderState1(activeMatchData);
}

function toggleManualCreate() {
    manualCreateOpen = !manualCreateOpen;
    if (manualCreateOpen) { pasteFlowOpen = false; _renderPasteContainer(); }
    _renderManualCreateContainer();
}

async function confirmManualCreate() {
    const date = document.getElementById('create-date-input').value;
    const time = document.getElementById('create-time-input').value;
    const location = document.getElementById('create-location-input').value.trim();
    if (!date || !time) {
        notify(tr('manage.meetup.fill_all'));
        return;
    }
    if (!_isValidTime24h(time)) {
        notify(tr('manage.meetup.time_invalid'));
        return;
    }
    const iso = `${date}T${time}`;
    let created;
    try {
        created = await post('/api/meetups', { date: iso, player_ids: [] });
        // An empty location keeps the club's, which the new meetup already has.
        if (location) created = await patch(_meetupPath(created.date), { location });
    } catch (err) {
        notify(tr('common.error', { message: err.message }));
        return;
    }
    activeMatchData = created;
    manualCreateOpen = false;
    pasteFlowOpen = false;
    renderState1(activeMatchData);
}

function togglePasteFlow() {
    pasteFlowOpen = !pasteFlowOpen;
    if (pasteFlowOpen) { manualCreateOpen = false; _renderManualCreateContainer(); }
    _renderPasteContainer();
}

// ── STEP 1 → 2: PARSE CALLUP ─────────────────────────────────────────────────
async function parseCallup() {
    const text = document.getElementById('callup-input').value.trim();
    if (!text) { notify(tr('manage.callup.paste_first')); return; }
    try {
        const [playersRes, parseRes] = await Promise.all([
            get('/api/players'),
            post('/api/callups/parse', { text }),
        ]);
        allPlayers = playersRes;
        lastParsedDate = parseRes.date;
        document.getElementById('parsed-date-text').textContent = formatDate(lastParsedDate);
        document.getElementById('parsed-date-display').style.display = 'flex';
        parsedPlayers = [
            ...parseRes.titulars.map(p => ({ ...p, excluded: false })),
            ...parseRes.reserves.map(p => ({ ...p, excluded: true })),
        ];
        expandedIdx = null;
        showStep('review');
        renderChips();
    } catch (e) { notify(tr('manage.callup.parse_error', { message: e.message })); }
}

// ── CHIP RENDERING ────────────────────────────────────────────────────────────
function renderChips() {
    const container = document.getElementById('chip-container');
    container.innerHTML = '';
    parsedPlayers.forEach((p, i) => {
        if (expandedIdx === i) {
            container.appendChild(buildPanel(i, parsedPlayers[i]));
        } else {
            container.appendChild(buildChip(i, parsedPlayers[i], expandedIdx === i));
        }
    });
}

function toggleChipPanel(i) {
    expandedIdx = (expandedIdx === i ? null : i);
    renderChips();
}

function includeChip(i) {
    parsedPlayers[i].excluded = false;
    renderChips();
}

function renderSearchResults(i) {
    const query = document.getElementById('search-' + i).value.toLowerCase();
    const resultsEl = document.getElementById('search-results-' + i);
    if (!query) { resultsEl.innerHTML = ''; return; }
    const matches = allPlayers.filter(p => p.name.toLowerCase().includes(query)).slice(0, 6);
    resultsEl.innerHTML = matches.map(p =>
        `<div class="cand-item" onclick="pickCandidate(${i},'${p.id}')">${escHtml(p.name)}</div>`
    ).join('');
}

function pickCandidate(i, player_id) {
    const fromCandidates = parsedPlayers[i].candidates.find(c => c.player_id === player_id);
    const fromAllPlayers = allPlayers.find(p => p.id === player_id);
    const name = (fromCandidates && fromCandidates.name) || (fromAllPlayers && fromAllPlayers.name) || player_id;
    parsedPlayers[i].player_id = player_id;
    parsedPlayers[i].name = name;
    parsedPlayers[i].candidates = [];
    parsedPlayers[i].confidence = 1.0;
    closePanel();
}

function excludePlayer(i) {
    parsedPlayers[i].excluded = true;
    parsedPlayers[i].player_id = null;
    closePanel();
}

function closePanel() { expandedIdx = null; renderChips(); }

// ── STEP 2 → 3: GENERATE TEAMS ───────────────────────────────────────────────
async function generateTeams() {
    const confirmed = parsedPlayers.filter(p => !p.excluded && p.player_id);
    if (confirmed.length < 2) {
        notify(tr('manage.teams.need_two'));
        return;
    }
    const unresolved = parsedPlayers.filter(p => !p.excluded && !p.player_id);
    if (unresolved.length > 0) {
        const names = unresolved.map(p => p.raw).join(', ');
        if (!await ask(tr('manage.teams.unresolved', { count: unresolved.length, names }), 'common.continue', 'primary')) return;
    }

    let data;
    try {
        data = await post('/api/meetups', { date: lastParsedDate, player_ids: confirmed.map(p => p.player_id) });
    } catch (err) {
        notify(tr('common.error', { message: err.message }));
        return;
    }
    activeMatchData = data;
    renderState1(activeMatchData);
}

// ── STATE 1: match without teams ──────────────────────────────────────────
function renderState1(data) {
    if (editPanelOpen) {
        _renderEditMode(data);
        return;
    }
    document.getElementById('tab-current').innerHTML = buildSteps(2, `
    <div class="meetup-box">
      ${_buildCapacityRow(data)}
      <div id="roster-text" class="summary-box">${escHtml(buildRosterText(data))}</div>
    </div>
    <div class="action-row">
      <button class="btn btn-secondary" onclick="toggleEditPanel()">${tr('manage.edit.button')}</button>
      <button class="btn btn-secondary" onclick="copyRosterText()">${tr('manage.roster.copy')}</button>
    </div>
    ${buildTeamButtonsRow()}
    ${buildDangerZone([buildCancelTrigger()])}
  `, data);
}

async function createOrRegenerateTeams(teamCount, btn) {
    if (activeMatchData?.teams
        && !await ask(tr('manage.teams.regenerate_confirm'), 'manage.teams.regenerate')) return;
    const buttons = document.querySelectorAll('.gen-btn');
    const originalLabels = Array.from(buttons).map(b => b.textContent);
    buttons.forEach(b => { b.disabled = true; });
    if (btn) btn.textContent = tr('manage.teams.creating');
    try {
        activeMatchData = await _callGenerateTeams(teamCount);
        if (!activeMatchData.teams) {
            notify(tr('common.error', { message: tr('manage.teams.none_returned') }));
            buttons.forEach((b, i) => { b.disabled = false; b.textContent = originalLabels[i]; });
            return;
        }
        renderState2(activeMatchData);
    } catch (e) {
        notify(tr('common.error', { message: e.message }));
        buttons.forEach((b, i) => { b.disabled = false; b.textContent = originalLabels[i]; });
    }
}

async function changeCapacity() {
    const value = await askNumber(tr('manage.capacity.prompt'), activeMatchData.capacity);
    if (value === null) return;
    const capacity = Number(value);
    if (!Number.isInteger(capacity) || capacity < 2) {
        notify(tr('manage.capacity.invalid'));
        return;
    }
    await _updateActiveMeetup(() => patch(_meetupPath(activeMatchData.date), { capacity }));
}

async function toggleSubstituteSearch() {
    const path = `${_meetupPath(activeMatchData.date)}/substitute-search`;
    await _updateActiveMeetup(() => activeMatchData.substituteSearch ? del(path) : put(path));
}

async function toggleDateLocationEdit() {
    if (!dateLocationEditOpen && activeMatchData.location === undefined) {
        try {
            const active = await get('/api/meetups/active');
            activeMatchData.location = active.location;
        } catch {
            activeMatchData.location = '';
        }
    }
    dateLocationEditOpen = !dateLocationEditOpen;
    _rerenderActiveState();
}

async function saveDateLocationEdit() {
    const newDate = document.getElementById('edit-date-input').value;
    const newTime = document.getElementById('edit-time-input').value;
    const newLocation = document.getElementById('edit-location-input').value.trim();
    if (!newDate || !newTime || !newLocation) {
        notify(tr('manage.meetup.fill_all'));
        return;
    }
    if (!_isValidTime24h(newTime)) {
        notify(tr('manage.meetup.time_invalid'));
        return;
    }
    const newIso = `${newDate}T${newTime}`;
    try {
        const body = { date: newIso, location: newLocation };
        await patch(_meetupPath(activeMatchData.date), body);
        Object.assign(activeMatchData, body);
    } catch (err) {
        notify(tr('common.error', { message: err.message }));
        return;
    }
    dateLocationEditOpen = false;
    _rerenderActiveState();
}

// ── STATE 2: match with teams ─────────────────────────────────────────────
function renderState2(data) {
    const teams = data.teams;
    if (editPanelOpen) {
        _renderEditMode(data);
        return;
    }
    const results = teams.hasRecordedResults;
    document.getElementById('tab-current').innerHTML = buildSteps(3, `
    ${buildTeamCards(data)}
    ${window.PyBallApp?.setSharing ? buildSharing(window.PyBallApp.sharing()) : ''}
    ${teams.matchUrl ? `
      ${openLinkButton(tr('manage.teams.open_link'), teams.matchUrl)}
      <button class="btn btn-ghost" onclick="showMatchQr()">${tr('manage.teams.show_qr')}</button>` : ''}
    <div class="action-row">
      <button class="btn btn-secondary" onclick="toggleEditPanel()">${tr('manage.edit.button')}</button>
      <button class="btn ${teams.matchUrl ? 'btn-secondary' : 'btn-primary'}" onclick="copyTeams()">${tr('manage.teams.copy')}</button>
    </div>
    ${results ? '' : buildTeamButtonsRow(true)}
    <p class="regen-note">${tr(results ? 'manage.teams.in_play' : 'manage.teams.saved_note')}</p>
    ${buildDangerZone([
        teams.teamC && `<button class="btn btn-danger" onclick="closeMeetup()">${tr('manage.teams.close_triangular')}</button>`,
        !results && `<button class="btn btn-danger" onclick="destroyTeams()">${tr('manage.teams.destroy')}</button>`,
        !results && buildCancelTrigger(),
    ])}
  `, data);
    if (teams.teamC) markWaitingTeam();
}

// Tag the team of a triangular that sits out the round being played; nothing when there is
// no round to ask about.
async function markWaitingTeam() {
    let playing;
    try {
        playing = await get('/api/matches/active');
    } catch {
        return;
    }
    const waiting = document.querySelector(`.team-card:not([data-name="${CSS.escape(playing.nameA)}"]):not([data-name="${CSS.escape(playing.nameB)}"])`);
    waiting?.querySelector('.team-card-head').insertAdjacentHTML('beforeend',
        `<span class="waiting-tag">${tr('manage.teams.waiting')}</span>`);
}

function copyTeams() {
    copyToClipboard(buildTeamsText(activeMatchData));
}

function copyRosterText() {
    copyToClipboard(document.getElementById('roster-text').textContent);
}

// The match link as a QR code with its text to copy, or why another device can't open it.
async function showMatchQr() {
    const { matchUrl, matchQr, matchQrProblem } = activeMatchData.teams;
    if (!matchQr) {
        const inApp = matchQrProblem === 'local' && window.PyBallApp?.setSharing;
        notify(tr(inApp ? 'manage.teams.qr_local_app' : `manage.teams.qr_${matchQrProblem}`));
        return;
    }
    if (await askWithPicture(matchUrl, matchQr, 'manage.teams.copy_link')) copyToClipboard(matchUrl);
}

// Ask the Android app to share the match or stop; it loads /manage again once the core answers.
function setSharing(box) {
    box.disabled = true;
    window.PyBallApp.setSharing(box.checked);
}

async function destroyTeams() {
    if (!await ask(tr('manage.teams.destroy_confirm'), 'manage.teams.destroy')) return;
    try {
        activeMatchData = await del(`${_meetupPath(activeMatchData.date)}/teams`);
    } catch (err) {
        notify(tr('common.error', { message: err.message }));
        return;
    }
    _rerenderActiveState();
}

// ── TEAMS EDIT PANEL ─────────────────────────────────────────────────────
async function toggleEditPanel() {
    if (editPanelOpen) {
        _resetEditPanelState();
        _rerenderActiveState();
        return;
    }
    const open = () => {
        const teams = activeMatchData.teams;
        if (!teams) {
            editTeamLetters = ['R'];
            editTeams.R = activeMatchData.players.map(p => ({ id: p.id, name: p.name }));
        } else {
            const byName = {};
            activeMatchData.players.forEach(p => { byName[p.name] = p; });
            editTeamLetters = teams.teamC ? ['A', 'B', 'C'] : ['A', 'B'];
            const namesByLetter = { A: teams.teamA, B: teams.teamB, C: teams.teamC };
            const gkByLetter = { A: teams.goalkeeperA, B: teams.goalkeeperB, C: teams.goalkeeperC };
            editTeamLetters.forEach(letter => { editGoalkeepers[letter] = gkByLetter[letter] || null; });
            editTeamLetters.forEach(letter => {
                editTeams[letter] = namesByLetter[letter].map(name => byName[name] || { id: null, name });
            });
            const missing = editTeamLetters
                .flatMap(letter => editTeams[letter])
                .filter(p => !p.id)
                .map(p => p.name);
            if (missing.length) {
                editTeamLetters.forEach(letter => { editTeams[letter] = []; });
                notify(tr('manage.edit.ids_missing', { names: missing.join(', ') }));
                return;
            }
        }
        editReplacingPlayer = null;
        dateLocationEditOpen = false;
        editPanelOpen = true;
        _rerenderActiveState();
    };
    if (!allPlayers.length) {
        try {
            allPlayers = await get('/api/players');
            open();
        } catch (e) { notify(tr('manage.edit.players_error', { message: e.message })); }
        return;
    }
    open();
}

function moveToOtherTeam(id, fromTeam, toTeam) {
    const fromArr = editTeams[fromTeam];
    const idx = fromArr.findIndex(p => p.id === id);
    if (idx === -1) return;
    const [player] = fromArr.splice(idx, 1);
    if (editGoalkeepers[fromTeam] === id) editGoalkeepers[fromTeam] = null;
    editTeams[toTeam].push(player);
    _renderEditPanel();
}

function swapEditTeams(x, y) {
    editReplacingPlayer = null;
    editAddOpenTeam = null;
    editAddQuery = '';
    [editTeams[x], editTeams[y]] = [editTeams[y], editTeams[x]];
    [editGoalkeepers[x], editGoalkeepers[y]] = [editGoalkeepers[y], editGoalkeepers[x]];
    _renderEditPanel();
}

function setEditGoalkeeper(team, playerId) {
    editGoalkeepers[team] = playerId || null;
}

function startReplacePlayer(id, team) {
    const player = editTeams[team].find(p => p.id === id);
    if (!player) return;
    editReplacingPlayer = { ...player, team };
    _renderEditPanel();
}

function pickReplacement(id, name) {
    if (!editReplacingPlayer) return;
    const arr = editTeams[editReplacingPlayer.team];
    const idx = arr.findIndex(p => p.id === editReplacingPlayer.id);
    if (idx !== -1) arr[idx] = { id, name };
    editReplacingPlayer = null;
    _renderEditPanel();
}

function cancelReplace() {
    editReplacingPlayer = null;
    _renderEditPanel();
}

function removeFromEditTeam(id, team) {
    const arr = editTeams[team];
    const idx = arr.findIndex(p => p.id === id);
    if (idx !== -1) arr.splice(idx, 1);
    if (editGoalkeepers[team] === id) editGoalkeepers[team] = null;
    _renderEditPanel();
}

function toggleEditAdd(team) {
    editAddOpenTeam = (editAddOpenTeam === team ? null : team);
    editAddQuery = '';
    _renderEditPanel();
}

function searchEditAdd() {
    const input = document.getElementById('edit-add-search');
    editAddQuery = input ? input.value.trim() : '';
    const resultsEl = document.getElementById('edit-add-results');
    if (!resultsEl) return;
    if (!editAddQuery) { resultsEl.innerHTML = ''; return; }
    const usedIds = new Set(editTeamLetters.flatMap(letter => editTeams[letter]).map(p => p.id));
    const q = editAddQuery.toLowerCase();
    const matches = allPlayers
        .filter(p => p.name.toLowerCase().includes(q) && !usedIds.has(p.id))
        .slice(0, 6);
    resultsEl.innerHTML = buildAddResults(matches, { pickFn: 'pickEditAdd', team: editAddOpenTeam });
}

function pickEditAdd(id, name, team) {
    editTeams[team].push({ id, name });
    editAddOpenTeam = null;
    editAddQuery = '';
    _renderEditPanel();
}

function renderReplaceSearchResults() {
    const query = document.getElementById('replace-search').value.toLowerCase();
    const resultsEl = document.getElementById('replace-results');
    if (!query) { resultsEl.innerHTML = ''; return; }
    const editIds = new Set(editTeamLetters.flatMap(letter => editTeams[letter]).map(p => p.id));
    const matches = allPlayers
        .filter(p => p.name.toLowerCase().includes(query) && !editIds.has(p.id))
        .slice(0, 6);
    resultsEl.innerHTML = matches
        .map(p => `<div class="cand-item" data-pid="${escHtml(p.id)}" data-pname="${escHtml(p.name)}" onclick="pickReplacement(this.dataset.pid, this.dataset.pname)">${escHtml(p.name)}</div>`)
        .join('');
}

async function saveTeams() {
    const saveBtn = document.querySelector('#teams-edit-panel .btn-primary');
    if (saveBtn) { saveBtn.disabled = true; saveBtn.textContent = tr('common.saving'); }
    const body = {
        team_a_ids: editTeams.A.map(p => p.id),
        team_b_ids: editTeams.B.map(p => p.id),
        team_a_goalkeeper_id: editGoalkeepers.A,
        team_b_goalkeeper_id: editGoalkeepers.B,
    };
    if (editTeamLetters.includes('C')) {
        body.team_c_ids = editTeams.C.map(p => p.id);
        body.team_c_goalkeeper_id = editGoalkeepers.C;
    }
    let data;
    try {
        data = await put(`${_meetupPath(activeMatchData.date)}/teams`, body);
    } catch (err) {
        notify(tr('common.error', { message: err.message }));
        if (saveBtn) { saveBtn.disabled = false; saveBtn.textContent = tr('manage.edit.save_teams'); }
        return;
    }
    activeMatchData = data;
    _resetEditPanelState();
    renderState2(activeMatchData);
}

async function saveRosterEdit() {
    const saveBtn = document.querySelector('#teams-edit-panel .btn-primary');
    if (saveBtn) { saveBtn.disabled = true; saveBtn.textContent = tr('common.saving'); }
    await _saveRoster(editTeams.R.map(p => p.id));
}

async function cancelMeetup() {
    if (!await ask(tr('manage.cancel_confirm'), 'manage.cancel_match')) return;
    try {
        await del('/api/meetups/active');
    } catch (err) {
        notify(tr('common.error', { message: err.message }));
        return;
    }
    activeMatchData = null;
    _resetEditPanelState();
    manualCreateOpen = false;
    pasteFlowOpen = false;
    await showFreshFlow();
}

async function closeMeetup() {
    if (!await ask(tr('manage.close_confirm'), 'manage.teams.close_triangular')) return;
    try {
        await post('/api/meetups/active/close');
    } catch (err) {
        notify(tr('common.error', { message: err.message }));
        return;
    }
    activeMatchData = null;
    _resetEditPanelState();
    manualCreateOpen = false;
    pasteFlowOpen = false;
    await showFreshFlow();
}

// ── TAB: CONVOCATORIAS ────────────────────────────────────────────────────────
async function loadHistory() {
    const el = document.getElementById('history-content');
    el.innerHTML = `<div class="empty-state">${tr('common.loading')}</div>`;
    let history;
    try {
        history = await get('/api/meetups/closed');
    } catch {
        el.innerHTML = `<div class="empty-state">${tr('manage.history.error')}</div>`;
        return;
    }
    if (!history.length) {
        el.innerHTML = `<div class="empty-state">${tr('manage.history.empty')}</div>`;
        return;
    }
    historyItems = Object.fromEntries(history.map(item => [item.date, item]));
    el.innerHTML = history.map(item => buildMeetupRow(item, item.date === expandedHistoryDate)).join('');
    if (expandedHistoryDate) await _loadHistoryDetail(expandedHistoryDate);
}

// Toggles one row's expand state in place (arrow + detail panel only) — never
// rebuilds the whole list, so the page never collapses to a loading
// placeholder and the browser has no reason to reset scroll position.
async function toggleHistoryRow(date) {
    const previous = expandedHistoryDate;
    if (previous && previous !== date) {
        _setHistoryExpanded(previous, false);
    }
    const opening = previous !== date;
    expandedHistoryDate = opening ? date : null;
    _setHistoryExpanded(date, opening);
    if (opening) await _loadHistoryDetail(date);
}

// Copy the chat text of a closed meetup's summary.
async function copySummary(date) {
    const text = await summaryOf(date);
    if (text !== null) copyToClipboard(text);
}

// The summary text of the closed meetup on `date`, fetched once; null, told, on an error.
async function summaryOf(date) {
    if (!(date in summaries)) {
        try {
            summaries[date] = (await get(`/api/matches/${encodeURIComponent(date)}/summary`)).message;
        } catch {
            notify(tr('manage.history.summary_error'));
            return null;
        }
    }
    return summaries[date];
}

async function downloadStats(date) {
    const url = `/api/matches/${encodeURIComponent(date)}/stats.png`;
    const a = document.createElement('a');
    a.href = url;
    a.download = `stats-${date}.png`;
    a.click();
}

async function shareStats(btn, date) {
    const url = `/api/matches/${encodeURIComponent(date)}/stats.png`;
    const summaryText = await summaryOf(date);
    if (summaryText === null) return;
    // A WebView has no navigator.share: the Android app fetches the image and shares it.
    if (window.PyBallApp) {
        window.PyBallApp.share(url, summaryText);
        return;
    }
    if (btn) { btn.disabled = true; btn.textContent = tr('manage.share.preparing'); }
    try {
        // binary response: raw fetch
        const res = await fetch(url);
        if (!res.ok) throw new Error(tr('manage.share.download_error'));
        const blob = await res.blob();
        const file = new File([blob], `stats-${date}.png`, { type: 'image/png' });
        if (navigator.canShare && navigator.canShare({ files: [file] })) {
            await navigator.share({ files: [file], text: summaryText });
        } else {
            notify(tr('manage.share.unavailable'));
        }
    } catch (e) {
        if (e.name !== 'AbortError') notify(tr('manage.share.error', { message: e.message }));
    } finally {
        if (btn) { btn.disabled = false; btn.textContent = tr('manage.detail.share'); }
    }
}

// ── HELPERS ───────────────────────────────────────────────────────────────────
// Step 1 of Current, with the first-run checklist while the club has no players.
async function showFreshFlow() {
    let playerCount = null;
    try {
        playerCount = (await get('/api/players')).length;
    } catch { /* no checklist without the count */ }
    _buildFreshFlowHTML(playerCount);
    showStep('paste');
}

function showStep(name) {
    ['paste', 'review'].forEach(s =>
        document.getElementById('step-' + s).style.display = s === name ? 'block' : 'none'
    );
}

function openEditMode(date) {
    if (!date) { notify(tr('manage.date.select')); return; }
    window.location.href = '/match?edit=1&date=' + encodeURIComponent(date);
}

function showOffline() {
    document.getElementById('tab-current').innerHTML = `
      <div class="no-match">
        <div class="no-match-icon">${icon('wifi-off', 48)}</div>
        <div class="no-match-title">PyBall</div>
        <div class="no-match-msg">${tr('manage.offline')}</div>
      </div>
    `;
}

// ── BOOTSTRAP ─────────────────────────────────────────────────────────────
async function bootstrap() {
    if (!navigator.onLine) {
        showOffline();
        window.addEventListener('online', () => bootstrap(), { once: true });
        return;
    }

    let attempts = 0;

    const showConnecting = () => {
        const msg = attempts >= 3
            ? tr('manage.connecting.slow')
            : tr('manage.connecting');
        document.getElementById('tab-current').innerHTML = `
      <div class="no-match">
        <div class="no-match-title">PyBall</div>
        <div class="no-match-msg">${msg}</div>
        <div class="spinner"></div>
      </div>
    `;
    };

    showConnecting();
    // A copied header must carry the club's date format.
    await settingsLoaded;

    while (true) {
        if (!navigator.onLine) {
            showOffline();
            window.addEventListener('online', () => bootstrap(), { once: true });
            return;
        }
        try {
            let data;
            try {
                data = await get('/api/meetups/active');
            } catch (err) {
                if (err instanceof ApiError && err.status === 404) {
                    manualCreateOpen = false;
                    pasteFlowOpen = false;
                    await showFreshFlow();
                    return;
                }
                if (err instanceof ApiError && err.status !== 0) {
                    manualCreateOpen = false;
                    pasteFlowOpen = false;
                    await showFreshFlow();
                    document.getElementById('step-paste').insertAdjacentHTML(
                        'afterbegin',
                        `<div class="load-warning">${tr('manage.active.load_error')}</div>`
                    );
                    return;
                }
                throw err;
            }
            activeMatchData = data;
            if (activeMatchData.teams) {
                renderState2(activeMatchData);
            } else {
                renderState1(activeMatchData);
            }
            return;
        } catch {
            // network error — fall through to retry
        }
        attempts++;
        showConnecting();
        await new Promise(resolve => setTimeout(resolve, 5000));
    }
}

// ── PRIVATE HELPERS ───────────────────────────────────────────────────────────
async function _callGenerateTeams(teamCount) {
    try {
        return await post(`${_meetupPath(activeMatchData.date)}/teams`, {
            algorithm: 'balanced', team_count: teamCount,
        });
    } catch (err) {
        throw new Error(err.message);
    }
}

// Discard the edit panel's working copies and close it.
function _resetEditPanelState() {
    editTeamLetters.forEach(letter => { editTeams[letter] = []; editGoalkeepers[letter] = null; });
    editReplacingPlayer = null;
    editAddOpenTeam = null;
    editAddQuery = '';
    editPanelOpen = false;
}

// Persist the full roster (SetMeetupPlayers upsert: resets players, clears teams).
async function _saveRoster(playerIds) {
    let data;
    try {
        data = await post('/api/meetups', { date: activeMatchData.date, player_ids: playerIds });
    } catch (err) {
        notify(tr('common.error', { message: err.message }));
        if (err instanceof ApiError && err.status === 409) bootstrap();
        else renderState1(activeMatchData);
        return;
    }
    activeMatchData = data;
    _resetEditPanelState();
    renderState1(activeMatchData);
}

// Strict 24h "HH:MM" check — the time fields are plain text (not <input type="time">)
// so no browser can silently swap in a 12h AM/PM format.
// The page-API path of the meetup at `date`.
function _meetupPath(date) {
    return `/api/meetups/${encodeURIComponent(date)}`;
}

async function _updateActiveMeetup(send) {
    try {
        activeMatchData = await send();
    } catch (err) {
        notify(tr('common.error', { message: err.message }));
        return;
    }
    renderState1(activeMatchData);
}

function _buildCapacityRow(data) {
    const count = data.players.length;
    const searchLabel = data.substituteSearch
        ? tr('manage.capacity.close_search') : tr('manage.capacity.search');
    const full = !data.substituteSearch && count >= data.capacity;
    const counts = { count, capacity: data.capacity };
    const status = data.substituteSearch
        ? tr('manage.capacity.searching', counts)
        : tr('manage.capacity.players', counts);
    const statusText = full ? tr('manage.capacity.full', { status }) : status;
    return `
    <div class="meetup-status">${icon('users', 16)} ${escHtml(statusText)}</div>
    <div class="action-row">
      <button class="btn btn-secondary" onclick="changeCapacity()">${tr('manage.capacity.button')}</button>
      <button class="btn btn-secondary" onclick="toggleSubstituteSearch()" ${full ? 'disabled' : ''}>${searchLabel}</button>
    </div>`;
}

function _isValidTime24h(value) {
    return /^([01][0-9]|2[0-3]):[0-5][0-9]$/.test(value);
}

// Re-render whichever state matches the current activeMatchData.
function _rerenderActiveState() {
    if (!activeMatchData) return;
    if (activeMatchData.teams) renderState2(activeMatchData);
    else renderState1(activeMatchData);
}

function _renderManualCreateContainer() {
    const el = document.getElementById('manual-create-container');
    if (el) el.innerHTML = buildManualCreatePanel(manualCreateOpen, clubSettings());
}

function _renderPasteContainer() {
    const el = document.getElementById('paste-flow-container');
    if (!el) return;
    el.innerHTML = pasteFlowOpen ? `
    <div class="step-label" style="margin-top:12px;">${tr('manage.paste.label')}</div>
    <textarea id="callup-input" class="paste-area" placeholder="${tr('manage.paste.placeholder')}"></textarea>
    <button class="btn btn-primary" onclick="parseCallup()">${tr('manage.paste.parse')}</button>` : '';
}

// Edit-mode shell shared by state 1 and state 2: date badge + edit panel.
function _renderEditMode(data) {
    if (dateLocationEditOpen) {
        document.getElementById('tab-current').innerHTML = buildDateLocationEditor(data, true);
        return;
    }
    document.getElementById('tab-current').innerHTML = `
      ${buildDateLocationEditor(data, false)}
      <div id="edit-panel-container"></div>
    `;
    _renderEditPanel();
}

function _renderEditPanel() {
    const sizes = editTeamLetters.map(letter => editTeams[letter].length);
    const tooUneven = Math.max(...sizes) - Math.min(...sizes) > 1;
    const teams = activeMatchData.teams;
    const isRoster = !teams;
    const nameByLetter = isRoster ? {} : { A: teams.nameA, B: teams.nameB, C: teams.nameC };
    const emojiByLetter = isRoster ? {} : { A: teams.emojiA, B: teams.emojiB, C: teams.emojiC };
    const blockTitle = (letter) => (isRoster
        ? tr('manage.edit.roster_title')
        : `${emojiByLetter[letter]} ${nameByLetter[letter]}`);

    const swapRow = (isRoster || teams.hasRecordedResults) ? '' : `
    <div style="display:flex;flex-wrap:wrap;gap:6px;margin-bottom:8px;">
      ${editTeamLetters.slice(0, -1).map((letter, i) => {
          const other = editTeamLetters[i + 1];
          return `<button class="btn-sm secondary" style="flex:1;padding:5px 8px;font-size:var(--fs-meta);white-space:nowrap;"
           onclick="swapEditTeams('${letter}','${other}')">${escHtml(nameByLetter[letter])} ↔ ${escHtml(nameByLetter[other])}</button>`;
      }).join('')}
    </div>`;

    const row = (p, team) => {
        const hl = editReplacingPlayer && editReplacingPlayer.id === p.id
            ? 'background:var(--rust-deep);border-color:var(--red-line);' : '';
        const nameBtn = `<span style="color:var(--sky);text-decoration:underline;cursor:pointer;flex:1;"
      onclick="startReplacePlayer('${escAttr(p.id)}','${team}')">${escHtml(p.name)}</span>`;
        const moveButtons = editTeamLetters
            .filter(letter => letter !== team)
            .map(letter => `<button class="btn-sm secondary" style="padding:3px 8px;font-size:var(--fs-body);"
           onclick="moveToOtherTeam('${escAttr(p.id)}','${team}','${letter}')">→ ${escHtml(nameByLetter[letter])}</button>`)
            .join('');
        const removeBtn = `<button class="remove-btn icon-btn" aria-label="${escHtml(tr('manage.edit.remove'))}"
      onclick="removeFromEditTeam('${escAttr(p.id)}','${team}')">${icon('x')}</button>`;
        return `<div class="edit-chip" style="${hl}">${nameBtn}${moveButtons}${removeBtn}</div>`;
    };

    const addBtn = (team) => `<button class="btn-sm secondary"
    style="width:100%;margin-top:4px;padding:4px;font-size:var(--fs-meta);"
    onclick="toggleEditAdd('${team}')">${editAddOpenTeam === team ? tr('manage.edit.close') : tr('manage.edit.add')}</button>`;

    const gkSelector = (letter) => {
        const options = editTeams[letter].map(p =>
            `<option value="${escHtml(p.id)}" ${editGoalkeepers[letter] === p.id ? 'selected' : ''}>${escHtml(p.name)}</option>`
        ).join('');
        return `
        <div class="gk-row" style="display:flex;align-items:center;gap:8px;margin-top:6px;">
          <span style="font-size:var(--fs-meta);color:var(--text-muted);white-space:nowrap;">${tr('manage.edit.goalkeeper')}</span>
          <select class="search-box" style="margin:0;" data-team="${letter}" onchange="setEditGoalkeeper('${letter}', this.value)">
            <option value="">${tr('common.none_m')}</option>
            ${options}
          </select>
        </div>`;
    };

    const addPanel = editAddOpenTeam ? `
    <div style="margin-bottom:8px;">
      <div class="step-label" style="font-size:var(--fs-xs);">
        ${isRoster ? tr('manage.edit.add_player') : tr('manage.edit.add_to', { team: escHtml(nameByLetter[editAddOpenTeam]) })}</div>
      ${buildAddPlayerPanel('edit-add', 'searchEditAdd()')}
    </div>` : '';

    const replaceSearch = editReplacingPlayer ? `
    <div style="background:var(--surface);border:1px solid var(--primary);border-radius:var(--radius-sm);padding:8px;margin-bottom:8px;">
      <div style="font-size:var(--fs-xs);color:var(--text-muted);margin-bottom:5px;">
        ${tr('manage.edit.replace', { name: `<strong style="color:var(--red-text);">${escHtml(editReplacingPlayer.name)}</strong>` })}</div>
      <input class="search-box" id="replace-search" type="text" placeholder="${tr('common.search_player')}"
        oninput="renderReplaceSearchResults()">
      <div id="replace-results" class="cand-list"></div>
      <button class="skip-link" style="margin-top:4px;" onclick="cancelReplace()">${tr('manage.edit.cancel_replace')}</button>
    </div>` : '';

    const saveLabel = isRoster ? tr('manage.edit.save_roster') : tr('manage.edit.save_teams');
    const saveFn = isRoster ? 'saveRosterEdit()' : 'saveTeams()';
    const saveBtn = tooUneven
        ? `<button class="btn btn-primary" style="margin-top:4px;opacity:0.5;cursor:not-allowed;"
         disabled>${saveLabel}</button>`
        : `<button class="btn btn-primary" style="margin-top:4px;"
         onclick="${saveFn}">${saveLabel}</button>`;

    const teamBlock = (letter) => `
        <div style="margin-bottom:10px;">
          <div class="step-label" style="font-size:var(--fs-xs);">${escHtml(blockTitle(letter))} (${editTeams[letter].length})</div>
          ${editTeams[letter].map(p => row(p, letter)).join('')}
          ${addBtn(letter)}
          ${isRoster ? '' : gkSelector(letter)}
        </div>`;

    const teamsSection = `<div style="margin-bottom:8px;">${editTeamLetters.map(teamBlock).join('')}</div>`;

    document.getElementById('edit-panel-container').innerHTML = `
    <div class="edit-panel" id="teams-edit-panel">
      ${swapRow}
      ${replaceSearch}
      ${teamsSection}
      ${addPanel}
      ${tooUneven ? `<div class="load-warning">${tr('manage.edit.uneven')}</div>` : ''}
      <button class="btn btn-secondary" onclick="toggleEditPanel()">${tr('manage.edit.cancel_edit')}</button>
      ${saveBtn}
    </div>
  `;
    if (editAddOpenTeam) {
        const input = document.getElementById('edit-add-search');
        input.value = editAddQuery;
        input.focus();
        searchEditAdd();
    }
}

// Flips one row's arrow icon and clears its detail panel on collapse.
// Does nothing to the rest of the list — no full-list rebuild, no scroll reset.
function _setHistoryExpanded(date, expanded) {
    const arrow = document.getElementById('history-arrow-' + date);
    if (arrow) arrow.innerHTML = icon(expanded ? 'chevron-down' : 'chevron-right');
    arrow?.parentElement.setAttribute('aria-expanded', expanded);
    if (!expanded) {
        const detail = document.getElementById('history-detail-' + date);
        if (detail) detail.innerHTML = '';
    }
}

// Draw the detail of the row on `date` and fetch its summary text, so that Copy and Share
// have it when pressed.
async function _loadHistoryDetail(date) {
    const container = document.getElementById('history-detail-' + date);
    if (!container) return;
    container.innerHTML = buildMeetupDetail(historyItems[date]);
    if (date in summaries) return;
    try {
        summaries[date] = (await get(`/api/matches/${encodeURIComponent(date)}/summary`)).message;
    } catch { /* Copy and Share fetch it again, and tell */ }
}

function copyToClipboard(text, onDone = () => notify(tr('common.copied'))) {
    if (navigator.clipboard) {
        navigator.clipboard.writeText(text).then(onDone);
        return;
    }
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.style.cssText = 'position:fixed;opacity:0';
    document.body.appendChild(ta);
    ta.focus();
    ta.select();
    try {
        document.execCommand('copy');
        onDone();
    } catch (e) {
        notify(tr('common.copy_failed'));
    }
    document.body.removeChild(ta);
}

// ── WINDOW BINDINGS ───────────────────────────────────────────────────────────
Object.assign(window, {
    switchTab,
    hashTab,
    toggleHelp,
    parseCallup,
    generateTeams,
    createOrRegenerateTeams,
    copyTeams,
    copyRosterText,
    showMatchQr,
    setSharing,
    destroyTeams,
    toggleEditPanel,
    moveToOtherTeam,
    swapEditTeams,
    setEditGoalkeeper,
    startReplacePlayer,
    pickReplacement,
    cancelReplace,
    removeFromEditTeam,
    toggleEditAdd,
    searchEditAdd,
    pickEditAdd,
    saveTeams,
    saveRosterEdit,
    createNextMeetup,
    toggleManualCreate,
    confirmManualCreate,
    togglePasteFlow,
    cancelMeetup,
    closeMeetup,
    copySummary,
    downloadStats,
    shareStats,
    loadHistory,
    toggleHistoryRow,
    pickCandidate,
    excludePlayer,
    closePanel,
    openEditMode,
    showStep,
    renderReplaceSearchResults,
    renderSearchResults,
    toggleChipPanel,
    includeChip,
    toggleDateLocationEdit,
    saveDateLocationEdit,
    changeCapacity,
    toggleSubstituteSearch,
});

// Not in the Android app, whose server is on the phone: the offline copy would only serve
// the previous version's files on the first open after an upgrade.
if ('serviceWorker' in navigator && !window.PyBallApp) {
    navigator.serviceWorker.register('/sw.js', { scope: '/manage' })
        .catch(err => console.warn('SW registration failed:', err));
}

// The Players, Stats and Settings modules load their own tab when the hash names it.
document.querySelectorAll('[data-icon]').forEach(el => { el.innerHTML = icon(el.dataset.icon, 24); });
showTab(hashTab());
translatePage();
const settingsLoaded = loadSettings();
// With no kept messages, what is drawn waits for them.
ready().then(() => {
    if (hashTab() === 'history') loadHistory();
    renderHelpSlots();
    bootstrap();
});
