import { ctx, store, getGoals } from './state.js';
import { remainingMs, formatCountdown, nextHourWarn, clockTime } from './timer.js';
import { formatDate } from '../dates.js';
import { t as tr } from '../i18n.js';
import { icon } from '../icons.js';

function escHtml(s) {
    return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;');
}

function renderPickerDropdown(eventIndex, field) {
    const state = store.get();
    const e = state.events[eventIndex];
    const scorerTeam = e.is_own_goal ? (e.team === 'A' ? ctx.teamB : ctx.teamA) : (e.team === 'A' ? ctx.teamA : ctx.teamB);
    const opts = field === 'scorer' ? scorerTeam : (e.team === 'A' ? ctx.teamA : ctx.teamB).filter(p => p !== e.scorer);

    let html = `<div class="picker-dropdown" onclick="event.stopPropagation()">`;
    opts.forEach(p => {
        const sel = field === 'scorer' ? p === e.scorer : p === e.assistant;
        html += `<div class="picker-item ${sel ? 'selected' : ''}" data-player="${escHtml(p)}" onclick="event.stopPropagation();updateEventPlayer(${eventIndex},'${field}',this.dataset.player)">${escHtml(p)}</div>`;
    });

    if (field === 'assistant') {
        html += `<div class="picker-item no-assist ${e.assistant === null ? 'selected' : ''}" onclick="event.stopPropagation();clearAssist(${eventIndex})">${tr('match.no_assist')}</div>`;
    }
    html += `</div>`;
    return html;
}

function renderEventRow(e, i) {
    const state = store.get();
    const teamClass = e.team === 'A' ? 'team-a' : 'team-b';
    const scorerOpen = state.editingEvent?.eventIndex === i && state.editingEvent?.field === 'scorer';

    if (e.is_own_goal) {
        const scorerChip = `
                <button class="player-chip ${scorerOpen ? 'active' : ''}" onclick="event.stopPropagation();togglePicker(${i},'scorer')">
                    <span class="truncate-text">${escHtml(e.scorer)}</span> <span class="chevron">${icon(scorerOpen ? 'chevron-up' : 'chevron-down', 16)}</span>
                </button>`;
        return `
                <div class="event-log ${teamClass} ${scorerOpen ? 'editing' : ''}" onclick="event.stopPropagation()" style="display:flex;align-items:center;gap:4px;">
                    <span class="event-time" style="flex: 0 0 42px; text-align:center;">${escHtml(e.timestamp)}</span>
                    <span style="flex: 1; min-width: 0; display: flex; justify-content: center;">${scorerChip}</span>
                    <span style="flex: 1; min-width: 0; display: flex; justify-content: center;">
                        <span class="own-goal-badge">${tr('match.own_goal_badge')}</span>
                    </span>
                    <button class="delete-btn icon-btn" style="flex: 0 0 44px;" aria-label="${escHtml(tr('common.delete'))}" onclick="event.stopPropagation();deleteEvent(${i})">${icon('trash-2')}</button>
                    ${scorerOpen ? renderPickerDropdown(i, 'scorer') : ''}
                </div>`;
    }

    const assistOpen = state.editingEvent?.eventIndex === i && state.editingEvent?.field === 'assistant';

    const scorerChip = `
            <button class="player-chip ${scorerOpen ? 'active' : ''}" onclick="event.stopPropagation();togglePicker(${i},'scorer')">
                <span class="truncate-text">${escHtml(e.scorer)}</span> <span class="chevron">${icon(scorerOpen ? 'chevron-up' : 'chevron-down', 16)}</span>
            </button>`;

    const assistLabel = e.assistant ? e.assistant : tr('match.no_assist');
    const assistChip = `
            <button class="player-chip ${assistOpen ? 'active' : ''}" onclick="event.stopPropagation();togglePicker(${i},'assistant')">
                <span class="truncate-text">${escHtml(assistLabel)}</span> <span class="chevron">${icon(assistOpen ? 'chevron-up' : 'chevron-down', 16)}</span>
            </button>`;

    return `
            <div class="event-log ${teamClass} ${scorerOpen || assistOpen ? 'editing' : ''}" onclick="event.stopPropagation()" style="display:flex;align-items:center;gap:4px;">
                <span class="event-time" style="flex: 0 0 42px; text-align:center;">${escHtml(e.timestamp)}</span>
                <span style="flex: 1; min-width: 0; display: flex; justify-content: center;">${scorerChip}</span>
                <span style="flex: 1; min-width: 0; display: flex; justify-content: center;">${assistChip}</span>
                <button class="delete-btn icon-btn" style="flex: 0 0 44px;" aria-label="${escHtml(tr('common.delete'))}" onclick="event.stopPropagation();deleteEvent(${i})">${icon('trash-2')}</button>

                ${scorerOpen ? renderPickerDropdown(i, 'scorer') : ''}
                ${assistOpen ? renderPickerDropdown(i, 'assistant') : ''}
            </div>
        `;
}

// The − minutes + of a card, calling `action` with the change; fixed while `locked`.
function renderStepper(minutes, action, locked = false) {
    const step = (delta, name, label) => `<button class="timer-step" aria-label="${tr(label)}"`
        + `${locked ? ' disabled' : ''} onclick="${action}(${delta})">${icon(name, 24)}</button>`;
    return `
            <div class="timer-stepper">
                ${step(-1, 'minus', 'match.timer.less')}
                <span class="timer-step-value">${minutes}<small>min</small></span>
                ${step(1, 'plus', 'match.timer.more')}
            </div>`;
}

// The button that plays the sound of `cue`, a function on window.
function renderTestSound(cue) {
    return `<button class="timer-btn timer-test-btn" onclick="armAudio();${cue}()" aria-label="${tr('match.sound.test')}">${icon('volume-2', 24)}</button>`;
}

// The button that unlocks the sound after a reload locked it, '' while it is unlocked.
function renderEnableSound(cue) {
    if (store.get().audioArmed) return '';
    return `<button class="timer-btn timer-sound-btn" onclick="armAudio();${cue}()">${tr('match.sound.enable')}</button>`;
}

function renderHourWarnCard() {
    const { hourWarnEnabled, hourWarnMinutes } = store.get();
    return `
            <div class="timer-card hourwarn-card">
                <div class="timer-card-title">${icon('bell')}${tr('match.hourwarn.title')}</div>
                <div class="hourwarn-row">
                    <span>${tr('match.hourwarn.minutes')}</span>
                    ${renderStepper(hourWarnMinutes, 'setHourWarnMinutes', hourWarnEnabled)}
                </div>
                <div class="timer-btn-row">
                    <button class="switch" role="switch" aria-checked="${hourWarnEnabled}" onclick="toggleHourWarn()">
                        ${tr('match.hourwarn.switch')}<span class="switch-track"></span>
                    </button>
                    ${renderTestSound('playHourCue')}
                </div>
                ${hourWarnEnabled ? renderEnableSound('playHourCue') : ''}
                <div class="hourwarn-next">${tr('match.hourwarn.next', {
                    time: `<span id="hourwarn-next-time">${clockTime(nextHourWarn(Date.now(), hourWarnMinutes))}</span>`,
                })}</div>
            </div>`;
}

function renderKeeperCard() {
    const { timerRunning, timerStartedAt, timerMinutes } = store.get();
    const body = timerRunning
        ? `
                <div class="timer-countdown" id="timer-countdown-value">${formatCountdown(remainingMs(timerStartedAt, timerMinutes, Date.now()))}</div>
                ${renderEnableSound('playCue')}
                <button class="timer-btn timer-btn-reset" onclick="resetTimer()">${tr('match.timer.reset')}</button>`
        : `
                ${renderStepper(timerMinutes, 'setTimerMinutes')}
                <div class="timer-btn-row">
                    <button class="timer-btn timer-btn-start" onclick="startTimer()">${icon('play')}${tr('match.timer.start')}</button>
                    ${renderTestSound('playCue')}
                </div>`;
    return `
            <div class="timer-card">
                <div class="timer-card-title">${icon('repeat')}${tr('match.timer.title')}</div>
                ${body}
            </div>`;
}

function renderTimerTab() {
    return `<div class="timer-tab">${renderKeeperCard()}${renderHourWarnCard()}</div>`;
}

// Small live countdown at the right of the header, on every tab except the timer
// tab itself (where the big countdown already shows it). The tick loop in
// main.js refreshes #timer-pill-time in place each second. When audio is still
// locked (e.g. right after a reload) the pill shows a muted speaker and a tap on it — or
// anywhere on the page — unlocks the sound.
function renderTimerPill() {
    const state = store.get();
    if (!state.timerRunning) return '';
    const ms = remainingMs(state.timerStartedAt, state.timerMinutes, Date.now());
    const muted = !state.audioArmed;
    const cls = muted ? 'timer-pill timer-pill-muted' : 'timer-pill';
    const mark = muted
        ? `${icon('volume-x', 16)}<span class="sr-only">${tr('match.sound.muted')} </span>`
        : icon('timer', 16);
    const tap = muted ? "armAudio();playCue();setTab('timer')" : "setTab('timer')";
    return `<button class="${cls}" onclick="${tap}">`
        + `${mark}<span id="timer-pill-time">${formatCountdown(ms)}</span></button>`;
}

// From this many players in a team, the scoreboard folds into one row to leave the height
// to their buttons.
const COMPACT_FROM = 8;

// Both teams' names and goals, in one row when `compact`.
function renderScoreboard(compact) {
    return `
            <div class="scoreboard${compact ? ' compact' : ''}">
                <div class="team-score">
                    <div class="team-name">${escHtml(ctx.nameA)}</div>
                    <div class="score-number score-a">${getGoals('A')}</div>
                </div>
                <div class="score-separator">:</div>
                <div class="team-score">
                    <div class="team-name">${escHtml(ctx.nameB)}</div>
                    <div class="score-number score-b">${getGoals('B')}</div>
                </div>
            </div>`;
}

// The newest goal with its Undo, or that there are none yet. Not while correcting a past
// result, whose newest goal is not a slip just made.
function renderLastGoal() {
    if (ctx.isEditMode) return '';
    const goal = store.get().events[0];
    if (!goal) {
        return `<div class="last-goal"><span class="last-goal-text">${tr('match.last_goal.none')}</span></div>`;
    }
    let key = 'match.last_goal.goal';
    if (goal.is_own_goal) key = 'match.last_goal.own_goal';
    else if (goal.assistant) key = 'match.last_goal.assisted';
    const text = tr(key, { scorer: escHtml(goal.scorer), assistant: escHtml(goal.assistant) });
    return `
            <div class="last-goal scored">
                <span class="last-goal-time">${escHtml(goal.timestamp)}</span>
                <span class="last-goal-text">${text}</span>
                <button class="undo-btn" onclick="undoGoal()">${tr('common.undo')}</button>
            </div>`;
}

// The longest name written on one line; a longer one takes two.
const ONE_LINE_CHARS = 12;

// The text of a player's button, with what its font size depends on: how many lines it
// takes and how many characters the longest of them has.
function renderButtonName(name) {
    const lines = name.length > ONE_LINE_CHARS ? 2 : 1;
    const chars = lines === 1
        ? name.length
        : Math.max(Math.ceil(name.length / 2), ...name.split(/\s+/).map(word => word.length));
    return `<span class="player-btn-name" style="--lines:${lines};--chars:${Math.max(chars, 1)}">${escHtml(name)}</span>`;
}

function renderPlayersTab() {
    const { currentStep, tempScorer, tempScorerTeam } = store.get();
    const picking = currentStep === 2;
    const names = { A: escHtml(ctx.nameA), B: escHtml(ctx.nameB) };

    const playerBtn = (p, team) => `<button class="player-btn btn-${team.toLowerCase()}" data-player="${escHtml(p)}" onclick="selectPlayer(this.dataset.player, '${team}')">${renderButtonName(p)}</button>`;
    // In the scorer's own place, so tapping the scorer twice records a goal with no assist.
    const noAssistBtn = `<button class="player-btn no-assist-btn" onclick="registerGoal(null)">${renderButtonName(tr('match.no_assist'))}</button>`;
    const otherSide = team => `
                <button class="own-goal-btn" onclick="registerOwnGoal()">
                    ${icon('undo-2', 24)}
                    <span>${tr('match.players.own_goal', { name: escHtml(tempScorer) })}</span>
                    <small>${tr('match.players.counts_for', { team: names[team] })}</small>
                </button>
                <button class="cancel-full-btn" onclick="cancelGoal()">${tr('match.players.cancel')}</button>`;

    const column = (team, players) => {
        if (picking && team !== tempScorerTeam) return otherSide(team);
        return players.map(p => (picking && p === tempScorer ? noAssistBtn : playerBtn(p, team))).join('');
    };

    return `
            <div class="players-tab">
                ${renderScoreboard(Math.max(ctx.teamA.length, ctx.teamB.length) >= COMPACT_FROM)}
                ${renderLastGoal()}
                <p class="instruction ${picking ? 'assist' : ''}">${picking
                    ? tr('match.players.who_assisted', { name: escHtml(tempScorer) })
                    : tr('match.players.who_scored')}</p>
                <div class="player-grid">
                    <div class="team-col">${column('A', ctx.teamA)}</div>
                    <div class="team-col">${column('B', ctx.teamB)}</div>
                </div>
            </div>
        `;
}

function renderEventsTab() {
    const state = store.get();
    const eventsHtml = state.events.length > 0
        ? state.events.map((e, i) => renderEventRow(e, i)).join('')
        : `<div class="event-log" style="color:var(--text-muted);justify-content:center;"><em>${tr('match.events.none')}</em></div>`;

    const idleLabel = ctx.isEditMode ? tr('match.events.save_edit') : tr('match.events.save');
    const armedLabel = ctx.isEditMode
        ? tr('match.events.armed_edit')
        : tr('match.events.armed');

    let btnLabel = idleLabel;
    let btnClass = 'save-btn';
    if (state.saving) {
        btnLabel = tr('match.events.sending');
    } else if (state.saveArmed) {
        btnLabel = armedLabel;
        btnClass = 'save-btn save-btn-armed';
    }
    const disabledAttr = state.saving ? ' disabled' : '';
    const errorHtml = state.saveError
        ? `<div class="save-error">${escHtml(state.saveError)}</div>`
        : '';

    return `
            <div class="events-tab">
                ${ctx.isEditMode ? `<div class="edit-mode-banner">${tr('match.events.edit_banner')}</div>` : ''}
                <div class="events-scroll">
                    <div id="event-list">
                        <div class="event-log" style="display:flex;align-items:center;gap:4px;padding:8px 4px;font-size:var(--fs-xs);color:var(--text-muted);text-transform:uppercase;letter-spacing:0.05em;">
                            <span style="flex: 0 0 42px;"></span>
                            <span style="flex: 1; text-align:center;">${tr('match.events.scorer')}</span>
                            <span style="flex: 1; text-align:center;">${tr('match.events.assistant')}</span>
                            <span style="flex: 0 0 44px;"></span>
                        </div>
                        ${eventsHtml}
                    </div>
                </div>
                <div class="events-footer">
                    ${errorHtml}
                    <button id="save-btn" class="${btnClass}" onclick="requestSave()"${disabledAttr}>${btnLabel}</button>
                </div>
            </div>
        `;
}

function renderNoMatch() {
    document.getElementById('app').innerHTML = `
            <div class="no-match">
                <div class="no-match-icon">${icon('calendar-x', 48)}</div>
                <div class="no-match-title">PyBall</div>
                <div class="no-match-msg">${tr('match.no_match')}</div>
                <button class="save-btn" style="max-width:200px;margin-top:8px;" onclick="waitForMatch()">${tr('match.retry')}</button>
            </div>`;
}

function renderOffline() {
    document.getElementById('app').innerHTML = `
        <div class="no-match">
            <div class="no-match-icon">${icon('wifi-off', 48)}</div>
            <div class="no-match-title">PyBall</div>
            <div class="no-match-msg">${tr('match.offline')}</div>
        </div>`;
}

function renderStaleMatchChoice(oldDateLabel, onKeep, onFresh) {
    document.getElementById('app').innerHTML = `
            <div class="no-match">
                <div class="no-match-icon">${icon('history', 48)}</div>
                <div class="no-match-title">PyBall</div>
                <div class="no-match-msg">${tr('match.stale.text', { date: escHtml(oldDateLabel) })}</div>
                <button class="save-btn" style="max-width:280px;" id="stale-keep">${tr('match.stale.keep')}</button>
                <button class="save-btn save-btn-armed" style="max-width:280px;" id="stale-fresh">${tr('match.stale.fresh')}</button>
            </div>`;
    document.getElementById('stale-keep').addEventListener('click', onKeep, { once: true });
    document.getElementById('stale-fresh').addEventListener('click', onFresh, { once: true });
}

// Content of the idle overlay (see main.js): current wall-clock minute, the
// rotation countdown when the timer runs, and the score in team colours.
function renderIdleScreen() {
    const state = store.get();
    const now = new Date();
    const minute = String(now.getMinutes()).padStart(2, '0');
    const countdown = state.timerRunning
        ? `<div class="idle-countdown">${icon('timer', '0.8em')}${formatCountdown(remainingMs(state.timerStartedAt, state.timerMinutes, now.getTime()))}</div>`
        : '';
    return `
        <div class="idle-minute">${minute}'</div>
        ${countdown}
        <div class="idle-score">
            <span class="idle-goals idle-goals-a">${getGoals('A')}</span>
            <span class="idle-goals idle-goals-b">${getGoals('B')}</span>
        </div>`;
}

// One tab of the bar: selected when it is the active tab, the only one Tab reaches.
function renderTab(name, iconName, label) {
    const selected = store.get().activeTab === name;
    return `<button class="tab-btn${selected ? ' active' : ''}" role="tab" aria-selected="${selected}"`
        + ` aria-controls="match-panel" tabindex="${selected ? 0 : -1}" onclick="setTab('${name}')">`
        + `<span class="tab-icon">${icon(iconName, 24)}</span><span class="tab-label">${label}</span></button>`;
}

function renderApp() {
    const state = store.get();
    const prevScrollTop = document.querySelector('.events-scroll')?.scrollTop ?? 0;
    document.getElementById('app').innerHTML = `
            <div style="height:100vh;height:100svh;display:flex;flex-direction:column;padding:8px 12px 0;">
                <div class="match-header">
                    <div class="match-date">${formatDate(ctx.meetupDate)}</div>
                    ${state.activeTab === 'timer' ? `<div class="header-score">${getGoals('A')} : ${getGoals('B')}</div>` : renderTimerPill()}
                </div>
                <div class="tab-panel" id="match-panel" role="tabpanel">
                ${state.activeTab === 'timer' && !ctx.isEditMode ? renderTimerTab() : ''}
                ${state.activeTab === 'players' ? renderPlayersTab() : ''}
                ${state.activeTab === 'events' ? renderEventsTab() : ''}
                </div>
                <div class="tab-bar" role="tablist">
                    ${ctx.isEditMode ? '' : renderTab('timer', 'timer', tr('match.tab.timer'))}
                    ${renderTab('players', 'users', tr('match.tab.players'))}
                    ${renderTab('events', 'clipboard-list', tr('match.tab.events'))}
                </div>
            </div>
        `;
    const scrollEl = document.querySelector('.events-scroll');
    if (scrollEl) scrollEl.scrollTop = prevScrollTop;
}

export { renderApp, renderNoMatch, renderOffline, renderStaleMatchChoice, renderIdleScreen };
