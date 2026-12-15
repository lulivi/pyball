import { ctx, store, getGoals } from './state.js';
import { remainingMs, formatCountdown } from './timer.js';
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

function renderHourWarnSection(state) {
    if (state.hourWarnEnabled) {
        const soundBtn = state.audioArmed
            ? ''
            : `<button class="timer-btn timer-sound-btn" onclick="armAudio();playHourCue()">${tr('match.sound.enable')}</button>`;
        return `
            <div class="timer-card">
                <div class="timer-card-title">${tr('match.hourwarn.title')}</div>
                <span class="timer-step-value">${state.hourWarnMinutes}<small>min</small></span>
                ${soundBtn}
                <button class="timer-btn hourwarn-btn-on" onclick="toggleHourWarn()">${tr('match.hourwarn.disable')}</button>
            </div>
        `;
    }
    return `
        <div class="timer-card">
            <div class="timer-card-title">${tr('match.hourwarn.title')}</div>
            <div class="timer-stepper">
                <button class="timer-step" onclick="setHourWarnMinutes(-1)">−</button>
                <span class="timer-step-value">${state.hourWarnMinutes}<small>min</small></span>
                <button class="timer-step" onclick="setHourWarnMinutes(1)">+</button>
            </div>
            <div class="timer-btn-row">
                <button class="timer-btn hourwarn-btn-off" onclick="toggleHourWarn()">${tr('match.hourwarn.enable')}</button>
                <button class="timer-btn timer-test-btn" onclick="armAudio();playHourCue()" aria-label="${tr('match.sound.test')}">${icon('volume-2')}</button>
            </div>
        </div>
    `;
}

function renderTimerTab() {
    const state = store.get();

    if (state.timerRunning) {
        const ms = remainingMs(state.timerStartedAt, state.timerMinutes, Date.now());
        const soundBtn = state.audioArmed
            ? ''
            : `<button class="timer-btn timer-sound-btn" onclick="armAudio();playCue()">${tr('match.sound.enable')}</button>`;
        return `
            <div class="timer-tab">
                <div class="timer-card">
                    <div class="timer-card-title">${tr('match.timer.title')}</div>
                    <div class="timer-countdown" id="timer-countdown-value">${formatCountdown(ms)}</div>
                    ${soundBtn}
                    <button class="timer-btn timer-btn-reset" onclick="resetTimer()">${tr('match.timer.reset')}</button>
                </div>
                ${renderHourWarnSection(state)}
            </div>
        `;
    }

    return `
        <div class="timer-tab">
            <div class="timer-card">
                <div class="timer-card-title">${tr('match.timer.title')}</div>
                <div class="timer-stepper">
                    <button class="timer-step" onclick="setTimerMinutes(-1)">−</button>
                    <span class="timer-step-value">${state.timerMinutes}<small>min</small></span>
                    <button class="timer-step" onclick="setTimerMinutes(1)">+</button>
                </div>
                <div class="timer-btn-row">
                    <button class="timer-btn timer-btn-start" onclick="startTimer()">${tr('match.timer.start')}</button>
                    <button class="timer-btn timer-test-btn" onclick="armAudio();playCue()" aria-label="${tr('match.sound.test')}">${icon('volume-2')}</button>
                </div>
            </div>
            ${renderHourWarnSection(state)}
        </div>
    `;
}

// Small live countdown next to the match date, on every tab except the timer
// tab itself (where the big countdown already shows it). The tick loop in
// main.js refreshes #timer-pill-time in place each second. When audio is still
// locked (e.g. right after a reload) the pill shows a muted speaker and a tap on it — or
// anywhere on the page — unlocks the sound.
function renderTimerPill() {
    const state = store.get();
    if (!state.timerRunning) return '';
    if (state.activeTab === 'timer' && !ctx.isEditMode) return '';
    const ms = remainingMs(state.timerStartedAt, state.timerMinutes, Date.now());
    const muted = !state.audioArmed;
    const cls = muted ? 'timer-pill timer-pill-muted' : 'timer-pill';
    const mark = muted
        ? `${icon('volume-x', 16)}<span class="sr-only">${tr('match.sound.muted')} </span>`
        : icon('timer', 16);
    const tap = muted ? "armAudio();playCue();setTab('timer')" : "setTab('timer')";
    return ` <button class="${cls}" onclick="${tap}">`
        + `${mark}<span id="timer-pill-time">${formatCountdown(ms)}</span></button>`;
}

function renderPlayersTab() {
    const state = store.get();
    const { currentStep, tempScorer, tempScorerTeam } = state;
    const instructionText = currentStep === 1
        ? tr('match.players.who_scored')
        : tr('match.players.who_assisted', { name: escHtml(tempScorer) });

    let colAHtml = '', colBHtml = '';
    let colAClass = 'team-col', colBClass = 'team-col';

    const btnHtml = (p, teamId) => `<button class="player-btn btn-${teamId.toLowerCase()}" data-player="${escHtml(p)}" onclick="selectPlayer(this.dataset.player, '${teamId}')"><span class="player-btn-name">${escHtml(p)}</span></button>`;
    const noAssistBtn = (scorerTeam) => {
        const oppositeClass = scorerTeam === 'A' ? 'btn-b' : 'btn-a';
        return `<button class="player-btn ${oppositeClass}" onclick="registerGoal(null)">${tr('match.no_assist')}</button>`;
    };
    const cancelBtn = (scorerTeam) => {
        const btnClass = `own-goal-btn ${scorerTeam === 'A' ? 'btn-b' : 'btn-a'}`;
        return `
                <div class="cancel-split-col">
                    <button class="cancel-full-btn" style="flex:1;height:auto;" onclick="cancelGoal()">${tr('match.players.cancel')}</button>
                    <button class="${btnClass}" onclick="registerOwnGoal()">${tr('match.players.own_goal')}</button>
                </div>`;
    };

    if (currentStep === 1) {
        colAHtml = ctx.teamA.map(p => btnHtml(p, 'A')).join('');
        colBHtml = ctx.teamB.map(p => btnHtml(p, 'B')).join('');
    } else if (tempScorerTeam === 'A') {
        colAHtml = ctx.teamA.map(p => p === tempScorer ? noAssistBtn('A') : btnHtml(p, 'A')).join('');
        colBHtml = cancelBtn('A');
        colBClass += ' waiting';
    } else {
        colBHtml = ctx.teamB.map(p => p === tempScorer ? noAssistBtn('B') : btnHtml(p, 'B')).join('');
        colAHtml = cancelBtn('B');
        colAClass += ' waiting';
    }

    return `
            <div class="scoreboard">
                <div class="team-score">
                    <div class="team-name">${escHtml(ctx.nameA)}</div>
                    <div class="score-number score-a">${getGoals('A')}</div>
                </div>
                <div class="score-separator">–</div>
                <div class="team-score">
                    <div class="team-name">${escHtml(ctx.nameB)}</div>
                    <div class="score-number score-b">${getGoals('B')}</div>
                </div>
            </div>
            <p class="instruction ${currentStep === 2 ? 'assist' : ''}">${instructionText}</p>
            <div class="player-grid">
                <div class="${colAClass}">${colAHtml}</div>
                <div class="${colBClass}">${colBHtml}</div>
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
                <div class="match-date">${formatDate(ctx.meetupDate)}${renderTimerPill()}</div>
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
