// The signup page: a player claims their name once, then joins or leaves the active meetup.

import { del, get, put } from '../api.js';
import { loadSettings } from '../dates.js';
import { errorText } from '../errors.js';
import { t, translatePage } from '../i18n.js';
import { buildRosterText, escHtml } from '../manage/views.js';

const app = document.getElementById('app');
let page = null; // the last /api/signup reply
let busy = false;

// Run `call`, which answers the page to draw; a refusal is told, and the page read again.
async function run(call) {
    if (busy) return;
    busy = true;
    const error = document.getElementById('error');
    try {
        page = await call();
        error.textContent = '';
        render();
    } catch (err) {
        // The claim was reset or the link replaced: the server's page says what to do.
        if (err.status === 401 || err.status === 404) {
            location.reload();
            return;
        }
        error.textContent = err.message;
        if (err.status !== 0) {
            try {
                page = await get('/api/signup');
                render();
            } catch { /* what is drawn stays */ }
        }
    } finally {
        busy = false;
    }
}

function render() {
    app.innerHTML = page.player ? buildSignup(page) : buildNames(page.names);
}

// The club's names to pick from, those another browser claimed greyed out.
function buildNames(names) {
    const rows = names.map(({ id, name, claimed }) => `<li><button class="name" data-claim="${escHtml(id)}"${claimed ? ' disabled' : ''}>
      <span>${escHtml(name)}</span>${claimed ? `<small>${escHtml(t('signup.claimed'))}</small>` : ''}</button></li>`);
    return `<h1>${escHtml(t('signup.who'))}</h1>
      <p class="muted">${escHtml(t('signup.help'))}</p>
      <ul>${rows.join('')}</ul>
      <p class="muted">${escHtml(t('signup.missing'))}</p>`;
}

// The player's page: the active meetup and the button to join or leave it.
function buildSignup({ player, meetup }) {
    return `<div class="head"><h1>${escHtml(t('signup.hello', { name: player.name }))}</h1>
      <button class="link" data-release>${escHtml(t('signup.not_you'))}</button></div>
      ${meetup ? buildMeetup(meetup, player.name) : `<p class="card">${escHtml(t('signup.no_meetup'))}</p>`}`;
}

// The button, then the callup as /manage shows it to copy. A substitute gets only the names of
// the substitutes, so fewer than signed up.
function buildMeetup({ id, date, location: place, count, capacity, names, joined, refusal }, me) {
    const action = joined ? 'leave' : 'join';
    return `<section class="card">
      <p class="state${joined ? ' in' : ''}" role="status">${escHtml(t(joined ? 'signup.in' : 'signup.out'))}</p>
      ${refusal ? `<p>${escHtml(errorText(refusal))}</p>`
        : `<button class="main ${action}" data-${action}="${escHtml(id)}">${escHtml(t(`signup.${action}`))}</button>`}
      <p class="muted">${escHtml(t('signup.players', { count, capacity }))}${names.length < count ? `. ${escHtml(t('signup.only_substitutes'))}` : ''}</p>
      <div class="summary-box">${buildCallup(date, place, names, me)}</div>
    </section>`;
}

// The text of the copied callup as a chat draws it, *bold* as bold, and the line of the
// player, `me`, standing out: no two players share a name.
function buildCallup(date, place, names, me) {
    const text = buildRosterText({ date, location: place, players: names.map(name => ({ name })) });
    const mine = `${names.indexOf(me) + 1}. ${me}`;
    return text.split('\n').map(line => (line === mine ? `<mark>${escHtml(line)}</mark>`
        : escHtml(line).replace(/\*(.*)\*$/, '<b>$1</b>'))).join('\n');
}

app.addEventListener('click', async event => {
    const button = event.target.closest('button');
    if (!button) return;
    const { claim, join, leave } = button.dataset;
    if (claim) await run(() => put('/api/signup/claim', { player_id: claim }));
    else if (join) await run(() => put(`/api/signup/meetups/${join}`));
    else if (leave) await run(() => del(`/api/signup/meetups/${leave}`));
    else await run(() => del('/api/signup/claim'));
    // What was pressed is gone from the page: keep the keyboard where it was.
    app.querySelector('.main, .name:not(:disabled)')?.focus();
});

// A page left open shows who signed up meanwhile.
document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') run(() => get('/api/signup'));
});

await loadSettings('/api/signup/settings');
translatePage();
await run(() => get('/api/signup'));
