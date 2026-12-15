import { ctx, store, getGoals } from './state.js';
import { remainingMs, formatCountdown, nextHourWarn, clockTime } from './timer.js';
import { formatDate } from '../dates.js';
import { t as tr } from '../i18n.js';
import { icon } from '../icons.js';

function escHtml(s) {
    return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;');
}

// A labelled select of `players` that sets `field` of goal `i`, its value kept as a choice
// when its player is no longer in the team. `none` is the label of choosing nobody.
function renderGoalSelect(i, field, players, none) {
    const value = store.get().events[i][field];
    const names = !value || players.includes(value) ? players : [value, ...players];
    const option = (name, label) => `<option value="${escHtml(name)}"${name === (value ?? '') ? ' selected' : ''}>${escHtml(label)}</option>`;
    return `
                    <label>${tr(`match.events.${field}`)}
                        <select data-field="${field}" onchange="updateEventPlayer(${i}, '${field}', this.value)">
                            ${names.map(name => option(name, name)).join('')}
                            ${none ? option('', none) : ''}
                        </select>
                    </label>`;
}

// What the ⋮ of goal `i` opens: its scorer and assistant to correct, and Delete.
function renderGoalMenu(e, i) {
    const team = e.team === 'A' ? ctx.teamA : ctx.teamB;
    const otherTeam = e.team === 'A' ? ctx.teamB : ctx.teamA;
    return `
                <div class="goal-menu" id="goal-menu-${i}">
                    ${renderGoalSelect(i, 'scorer', e.is_own_goal ? otherTeam : team)}
                    ${e.is_own_goal ? '' : renderGoalSelect(i, 'assistant', team.filter(p => p !== e.scorer), tr('match.no_assist'))}
                    <button class="delete-btn" onclick="deleteEvent(${i})">${icon('trash-2')}${tr('common.delete')}</button>
                </div>`;
}

// Goal `i` of the timeline. Its clicks stay in it: one anywhere else closes the ⋮ panel.
function renderEventRow(e, i) {
    const open = store.get().editingEvent === i;
    let detail = tr('match.no_assist');
    if (e.is_own_goal) {
        detail = tr('match.events.own_goal', { team: escHtml(e.team === 'A' ? ctx.nameA : ctx.nameB) });
    } else if (e.assistant) {
        detail = tr('match.events.assisted', { name: escHtml(e.assistant) });
    }
    return `
            <div class="event-log team-${e.team.toLowerCase()}" onclick="event.stopPropagation()">
                <span class="event-time">${escHtml(e.timestamp)}</span>
                <span class="event-team"></span>
                <div class="event-text">
                    <div class="event-scorer">${escHtml(e.scorer)}</div>
                    <div class="event-detail${e.is_own_goal ? ' own-goal' : ''}">${detail}</div>
                </div>
                <button class="menu-btn icon-btn" aria-expanded="${open}" aria-controls="goal-menu-${i}"
                    aria-label="${escHtml(tr('match.events.actions', { name: e.scorer }))}"
                    onclick="toggleGoalMenu(${i})">${icon('ellipsis-vertical')}</button>
                ${open ? renderGoalMenu(e, i) : ''}
            </div>`;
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
    const question = picking
        ? tr('match.players.who_assisted', { name: tempScorer })
        : tr('match.players.who_scored');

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
                <p class="instruction ${picking ? 'assist' : ''}" style="--chars:${question.length}">${escHtml(question)}</p>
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
        : `<div class="no-events">${tr('match.events.none')}</div>`;

    const idleLabel = ctx.isEditMode ? tr('match.events.save_edit') : tr('match.events.save');
    const armedLabel = ctx.isEditMode
        ? tr('match.events.armed_edit')
        : tr('match.events.armed');

    let btnLabel = icon('check') + idleLabel;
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
                ${renderScoreboard(true)}
                <div class="events-scroll" id="event-list">${eventsHtml}</div>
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

// How far the idle screen sits from its centre at `minute`, in px: a few steps that change
// every minute, so no pixel of an OLED screen stays lit for a whole match.
function idleShift(minute) {
    return [(minute % 5 - 2) * 3, (Math.floor(minute / 5) % 5 - 2) * 3];
}

// Content of the idle overlay (see main.js): the clock, its hour dimmed so the minute is not
// read as the match's, the keeper change when its timer runs, and the score.
function renderIdleScreen() {
    const { timerRunning, timerStartedAt, timerMinutes } = store.get();
    const now = Date.now();
    const [hour, minute] = clockTime(now).split(':');
    const [x, y] = idleShift(Number(minute));
    const keeper = timerRunning
        ? `<div class="idle-keeper">${icon('repeat', '1.6em')}<span class="idle-keeper-label">${tr('match.timer.title')}</span><span class="idle-countdown">${formatCountdown(remainingMs(timerStartedAt, timerMinutes, now))}</span></div>`
        : '';
    const team = (id, name) => `
            <div class="idle-team idle-team-${id}">
                <div class="team-name">${escHtml(name)}</div>
                <div class="idle-goals score-${id}">${getGoals(id.toUpperCase())}</div>
            </div>`;
    return `
        <div class="idle-screen" style="transform:translate(${x}px, ${y}px)">
            <div class="idle-clock"><span class="idle-hour">${hour}:</span><span class="idle-minute">${minute}</span></div>
            ${keeper}
            ${team('a', ctx.nameA)}
            ${team('b', ctx.nameB)}
            <div class="idle-hint">${tr('match.idle.hint')}</div>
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
