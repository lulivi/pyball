// The "Signup page" card of Settings: its switch, its link and the names claimed.

import { del, get, post, put } from '../api.js';
import { formatDate } from '../dates.js';
import { t } from '../i18n.js';
import { icon } from '../icons.js';
import { ask, copyToClipboard, notify } from './dialog.js';
import { escHtml } from './views.js';

let signup = null; // the last /api/signup-page reply

// Fetch the signup page and draw its card; not in the Android app, whose server no other
// device reaches.
export async function loadSignup() {
    if (window.PyBallApp) return;
    const card = document.getElementById('signup-page');
    card.hidden = false;
    try {
        draw(await get('/api/signup-page'));
    } catch (err) {
        card.textContent = err.message;
    }
}

function draw(reply) {
    signup = reply;
    const card = document.getElementById('signup-page');
    const open = card.querySelector('details')?.open;
    card.innerHTML = buildCard(signup);
    card.querySelector('details').open = Boolean(open);
}

function buildCard({ enabled, url, local, manage_token: protectedPage, pinned, claims }) {
    const locked = pinned.length > 0;
    const off = locked || !protectedPage ? ' disabled' : '';
    const rows = claims.map(({ player_id: id, name, claimed_at: at }) => `<div class="add-row">
      <span>${escHtml(name)}<br><small class="data-help">${escHtml(formatDate(at))}</small></span>
      <button class="btn-sm danger" data-player="${escHtml(id)}" data-name="${escHtml(name)}" onclick="resetClaim(this)">${escHtml(t('manage.signup.reset'))}</button></div>`);
    return `<h2 class="card-title">${escHtml(t('manage.signup.title'))}</h2>
      <p class="data-help">${escHtml(t('manage.signup.help'))}</p>
      <label class="share-toggle">${escHtml(t('manage.signup.on'))}<input type="checkbox" role="switch"${enabled ? ' checked' : ''}${off} onchange="setSignupOn(this)"></label>
      ${pinned.map(variable => `<span class="pin-note">${icon('lock', 14)} ${escHtml(t('manage.settings.pinned', { variable }))}</span>`).join('')}
      ${protectedPage ? '' : `<p class="data-help">${escHtml(t('manage.signup.needs_token'))}</p>`}
      ${url ? `<p class="signup-url">${escHtml(url)}</p>
      ${local ? `<p class="pin-note">${escHtml(t('manage.signup.local'))}</p>` : ''}
      <div class="edit-actions"><button class="btn-sm primary" onclick="copySignupLink()">${escHtml(t('manage.signup.copy'))}</button>
        <button class="btn-sm secondary"${locked ? ' disabled' : ''} onclick="newSignupLink()">${escHtml(t('manage.signup.new_link'))}</button></div>` : ''}
      <details class="fold claims"><summary>${escHtml(t('manage.signup.claims', { count: claims.length }))}</summary>
        <div class="fold-body">${rows.join('') || `<p class="data-help">${escHtml(t('manage.signup.no_claims'))}</p>`}</div></details>`;
}

// Draw what `call` answers; a refusal is told and the card drawn as it was.
async function change(call) {
    try {
        draw(await call());
    } catch (err) {
        draw(signup);
        notify(t('common.error', { message: err.message }));
    }
}

async function setSignupOn(box) {
    box.disabled = true;
    await change(() => put('/api/signup-page', { enabled: box.checked }));
}

function copySignupLink() {
    copyToClipboard(signup.url);
}

async function newSignupLink() {
    if (await ask(t('manage.signup.new_link_confirm'), 'manage.signup.new_link')) {
        await change(() => post('/api/signup-page/link'));
    }
}

async function resetClaim({ dataset: { player, name } }) {
    if (await ask(t('manage.signup.reset_confirm', { name }), 'manage.signup.reset')) {
        await change(() => del(`/api/signup-page/claims/${player}`));
    }
}

Object.assign(window, { setSignupOn, copySignupLink, newSignupLink, resetClaim });
