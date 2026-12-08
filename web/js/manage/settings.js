import { get, put } from '../api.js';
import { loadSettings } from '../dates.js';
import { t } from '../i18n.js';
import { escHtml } from './views.js';

const COLORS = ['white', 'black', 'red', 'orange', 'yellow', 'green', 'blue', 'purple', 'brown'];
// The form's text and number fields, by key.
const FIELDS = {
    location: 'text', name: 'text', default_hour: 'time', locale: 'text',
    display_date_format: 'text', meetup_capacity: 'number',
};
let loaded = null;

// Fetch the editable settings and draw the form.
async function loadConfig() {
    try {
        await draw();
    } catch (err) {
        document.getElementById('settings-form').textContent = err.message;
    }
}

async function draw() {
    loaded = await get('/api/config');
    document.getElementById('settings-form').innerHTML = buildForm(loaded);
}

// Save what the form holds; the server then reloads, so the form is drawn again once it
// answers. A new language reloads the whole page.
async function saveConfig() {
    const result = document.getElementById('settings-result');
    result.textContent = t('common.saving');
    try {
        const body = collect();
        // A pinned locale is not in the body.
        const relanguage = 'locale' in body.core && body.core.locale !== loaded.core.locale.value;
        await put('/api/config', body);
        result.textContent = t('manage.settings.saved');
        await settle(relanguage);
    } catch (err) {
        result.textContent = err.message;
    }
}

function buildForm({ core, plugins }) {
    const row = (key, input) => `<label class="field">
      ${t(`manage.settings.${key}`)}${core[key].pinned ? ` <em>${t('manage.settings.pinned')}</em>` : ''}
      ${input}</label>`;
    const lock = key => (core[key].pinned ? ' disabled' : '');
    const shown = key => core[key].pinned ? core[key].env : core[key].value;
    const text = key => row(key, `<input class="search-box" data-key="${key}" type="${FIELDS[key]}"
      value="${escHtml(String(shown(key) ?? ''))}"${lock(key)}>`);
    const days = [1, 2, 3, 4, 5, 6, 7].map(d => `<option value="${d}"${
        Number(shown('default_week_day')) === d ? ' selected' : ''}>${t(`manage.settings.day.${d}`)}</option>`);
    const picked = colors(shown('team_colors'));
    const selects = [0, 1, 2].map(i => `<select class="search-box" data-colors="${i}"${lock('team_colors')}>
      ${i === 2 ? `<option value="">${t('manage.settings.no_color')}</option>` : ''}${COLORS.map(c =>
        `<option value="${c}"${picked[i] === c ? ' selected' : ''}>${t(`manage.settings.color.${c}`)}</option>`).join('')}
      </select>`).join('');
    const own = Object.entries(plugins).map(([name, source]) => `<label class="field">
      ${t('manage.settings.plugin', { name: escHtml(name) })}
      <textarea data-plugin="${escHtml(name)}" rows="${Math.min(12, source.split('\n').length + 1)}" spellcheck="false">${escHtml(source)}</textarea>
      </label>`).join('');
    const day = row('default_week_day', `<select class="search-box" data-key="default_week_day"${lock('default_week_day')}>${days.join('')}</select>`);
    return `${text('name')}${text('location')}
      <div class="field-row">${day}${text('default_hour')}</div>
      ${row('team_colors', `<div class="field-row three">${selects}</div>`)}
      <div class="field-row">${text('locale')}${text('display_date_format')}</div>
      ${text('meetup_capacity')}
      ${own ? `<div class="fold-sub">${t('manage.settings.plugins')}</div>${own}` : ''}
      <button class="btn-sm green" onclick="saveConfig()">${t('common.save')}</button>
      <p id="settings-result" class="data-help"></p>`;
}

// The body of the save: each editable field the form holds and no variable pins.
function collect() {
    const form = document.getElementById('settings-form');
    const core = {};
    for (const el of form.querySelectorAll('[data-key]:not(:disabled)')) {
        const key = el.dataset.key;
        if (key === 'default_week_day') core[key] = Number(el.value);
        else if (key === 'meetup_capacity') core[key] = el.value === '' ? null : Number(el.value);
        else core[key] = el.value;
    }
    const picked = [...form.querySelectorAll('[data-colors]:not(:disabled)')];
    if (picked.length) core.team_colors = picked.map(el => el.value).filter(Boolean);
    const plugins = {};
    for (const el of form.querySelectorAll('[data-plugin]')) plugins[el.dataset.plugin] = el.value;
    return { core, plugins };
}

// The color names of `value`, a list or a comma-separated text.
function colors(value) {
    const names = Array.isArray(value) ? value : String(value ?? '').split(',');
    return names.map(name => String(name).trim().toLowerCase());
}

// Draw the form again once the server answers after its reload; with `relanguage`, keep
// the new messages and reload the page, which draws every tab in them.
async function settle(relanguage) {
    for (let i = 0; i < 20; i++) {
        await new Promise(resolve => setTimeout(resolve, 500));
        try {
            await draw();
            if (relanguage) {
                await loadSettings();
                location.reload();
            }
            return;
        } catch { /* the server is restarting */ }
    }
}

Object.assign(window, { loadConfig, saveConfig });
