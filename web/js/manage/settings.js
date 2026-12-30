import { get, put } from '../api.js';
import { loadSettings, ready } from '../dates.js';
import { has, t } from '../i18n.js';
import { icon } from '../icons.js';
import { notify } from './dialog.js';
import { loadSignup } from './signup.js';
import { escHtml } from './views.js';

// Each team color and its emoji, as in the core's COLOR_PALETTE.
const COLORS = {
    white: '⚪', black: '⚫', red: '🔴', orange: '🟠', yellow: '🟡',
    green: '🟢', blue: '🔵', purple: '🟣', brown: '🟤',
};
// The form's inputs that save something, each counted once when it changes.
const SAVED = '[data-key], [data-colors], [data-plugin], [data-field]';
let loaded = null;         // the last /api/config reply, which Discard draws again
// The form's text and number fields, by key.
const FIELDS = {
    location: 'text', name: 'text', default_hour: 'time', locale: 'text',
    display_date_format: 'text', meetup_capacity: 'number',
};

// Fetch the editable settings and draw the form.
async function loadConfig() {
    loadSignup();
    try {
        await draw();
    } catch (err) {
        document.getElementById('settings-form').textContent = err.message;
    }
}

async function draw() {
    loaded = await get('/api/config');
    render();
}

// Draw the form from the loaded settings, with no change counted.
function render() {
    const form = document.getElementById('settings-form');
    form.innerHTML = buildForm(loaded);
    form.querySelectorAll(SAVED).forEach(el => { el.dataset.initial = el.value; });
    form.oninput = form.onchange = update;
    update();
}

// Show the bar with how many fields changed, if any.
function update() {
    const form = document.getElementById('settings-form');
    const count = [...form.querySelectorAll(SAVED)].filter(el => el.value !== el.dataset.initial).length;
    const bar = document.getElementById('settings-bar');
    bar.hidden = count === 0 && !document.getElementById('settings-result').textContent;
    document.getElementById('settings-count').textContent = count ? t('manage.settings.unsaved', { count }) : '';
}

// Change the capacity by `delta`, not below 2.
function stepCapacity(delta) {
    const input = document.querySelector('[data-key=meetup_capacity]');
    input.value = Math.max(2, (Number(input.value) || Number(input.placeholder) || 10) + delta);
    update();
}

// Draw the loaded settings again, dropping the changes.
function discardConfig() {
    render();
}

// Save what the form holds; the server then reloads, and so does the page once it answers.
async function saveConfig() {
    const result = document.getElementById('settings-result');
    // A field the browser cannot read would be saved as empty, which removes its key.
    const bad = [...document.querySelectorAll('#settings-form [data-field]')].find(el => !el.checkValidity());
    if (bad) {
        result.textContent = t('manage.settings.invalid_field', { label: bad.dataset.label });
        bad.focus();
        return;
    }
    result.textContent = t('common.saving');
    update();
    try {
        await put('/api/config', collect());
        result.textContent = t('manage.settings.saved');
        await settle();
    } catch (err) {
        result.textContent = err.message;
        update();
    }
}

// The line under a key a `PYBALL_*` variable pins, naming it, with a lock.
function pinNote(key) {
    const variable = `PYBALL_CORE_${key.toUpperCase()}`;
    return `<span class="pin-note">${icon('lock', 14)} ${escHtml(t('manage.settings.pinned', { variable }))}</span>`;
}

// The settings as cards: club, default meetup, team colors, language and dates, plugins;
// then the bar that saves them.
function buildForm({ core, plugins, forms = {}, enabled = {} }) {
    const row = (key, input) => `<label class="field">
      ${t(`manage.settings.${key}`)}${input}${core[key].pinned ? pinNote(key) : ''}</label>`;
    const lock = key => (core[key].pinned ? ' disabled' : '');
    const shown = key => core[key].pinned ? core[key].env : core[key].value;
    const input = key => `<input class="search-box" data-key="${key}" type="${FIELDS[key]}"
      value="${escHtml(String(shown(key) ?? ''))}"${lock(key)}>`;
    const text = key => row(key, input(key));
    const days = [1, 2, 3, 4, 5, 6, 7].map(d => `<option value="${d}"${
        Number(shown('default_week_day')) === d ? ' selected' : ''}>${t(`manage.settings.day.${d}`)}</option>`);
    const picked = colors(shown('team_colors'));
    const colorRows = [0, 1, 2].map(i => `<label class="color-row"><span>${t('manage.settings.team', { number: i + 1 })}</span>
      <select class="search-box" data-colors="${i}"${lock('team_colors')}>
      ${i === 2 ? `<option value="">${t('manage.settings.no_color')}</option>` : ''}${Object.entries(COLORS).map(([c, emoji]) =>
        `<option value="${c}"${picked[i] === c ? ' selected' : ''}>${emoji} ${t(`manage.settings.color.${c}`)}</option>`).join('')}
      </select></label>`).join('');
    const locale = String(shown('locale') ?? '').replace(/[.@].*$/, '');
    const own = Object.entries(plugins).map(([name, source]) => `<div class="plugin-item"><details class="fold plugin-row">
      <summary>${escHtml(name)}</summary><div class="fold-body">${forms[name]
        ? buildPluginForm(name, forms[name], locale)
        : `<label class="field">${t('manage.settings.plugin', { name: escHtml(name) })}
      ${textarea(name, source)}</label>`}</div></details>
      <label class="share-toggle"><input type="checkbox" role="switch" data-switch="${escHtml(name)}"
        aria-label="${escHtml(t('manage.settings.plugin_on', { name }))}"
        ${enabled[name] === false ? '' : 'checked'} onchange="setPluginOn(this)"></label></div>`).join('');
    const day = row('default_week_day', `<select class="search-box" data-key="default_week_day"${lock('default_week_day')}>${days.join('')}</select>`);
    const stepper = lock('meetup_capacity') ? input('meetup_capacity') : `<span class="stepper">
      <button type="button" class="btn-sm secondary icon-btn" aria-label="${escHtml(t('manage.settings.less'))}" onclick="stepCapacity(-1)">${icon('minus')}</button>
      ${input('meetup_capacity').replace('<input', '<input inputmode="numeric" min="2"')}
      <button type="button" class="btn-sm secondary icon-btn" aria-label="${escHtml(t('manage.settings.more'))}" onclick="stepCapacity(1)">${icon('plus')}</button>
    </span>`;
    const card = (title, body) => `<section class="card"><h2 class="card-title">${t(title)}</h2>${body}</section>`;
    return `${card('manage.settings.club', text('name'))}
      ${card('manage.settings.meetup', `<div class="field-row">${day}${text('default_hour')}</div>
        ${text('location')}${row('meetup_capacity', stepper)}`)}
      ${card('manage.settings.team_colors', `${colorRows}${core.team_colors.pinned ? pinNote('team_colors') : ''}`)}
      ${card('manage.settings.language', `<div class="field-row">${text('locale')}${text('display_date_format')}</div>`)}
      ${own ? card('manage.settings.plugins', `<p class="data-help">${t('manage.settings.plugins_help')}</p>${own}`) : ''}
      <div class="settings-bar" id="settings-bar" role="region" aria-label="${escHtml(t('manage.settings.save'))}" hidden>
        <span><span id="settings-count"></span> <span id="settings-result" role="status"></span></span>
        <button class="btn-sm secondary" onclick="discardConfig()">${t('manage.settings.discard')}</button>
        <button class="btn-sm primary" onclick="saveConfig()">${t('manage.settings.save')}</button>
      </div>`;
}

// The TOML box of the plugin `name`.
function textarea(name, source) {
    return `<textarea data-plugin="${escHtml(name)}" rows="${Math.min(12, source.split('\n').length + 1)}" spellcheck="false">${escHtml(source)}</textarea>`;
}

// The form of the plugin `name` from its schema's `fields`, the `values` set and the `toml`
// of its other keys, labelled for `locale`.
function buildPluginForm(name, { fields, values, toml }, locale) {
    // The page's messages name the bundled plugins' fields and any a club names; the schema
    // names the rest.
    const text = (id, label, fallback) => {
        const message = `manage.plugin.${name}.${id}`;
        if (has(message)) return t(message);
        return label[locale] ?? label[locale.split('_')[0]] ?? label.en ?? fallback;
    };
    const rows = fields.map(field => {
        const label = text(field.key, field.label, field.key);
        return `<label class="field">${escHtml(label)}${field.required ? ` <em>${t('manage.settings.required')}</em>` : ''}
          ${buildInput(field, values[field.key], label, text)}</label>`;
    }).join('');
    // Table headers alone are no other keys; the hidden box still saves them as they are.
    const other = toml.split('\n').some(line => line.trim() && !line.startsWith('['));
    return `<div data-form="${escHtml(name)}">
      ${rows}
      <details class="advanced"${other ? '' : ' hidden'}><summary>${t('manage.settings.other_keys')}</summary>${textarea(name, toml)}</details>
    </div>`;
}

// The input of `field` showing `value`, undefined when unset.
function buildInput({ key, type, choices, default: unset }, value, label, text) {
    const attrs = `class="search-box" data-field="${escHtml(key)}" data-type="${type}" data-label="${escHtml(label)}"`;
    const options = {
        boolean: () => [true, false].map(on => [on, t(on ? 'common.yes' : 'common.no')]),
        weekday: () => [1, 2, 3, 4, 5, 6, 7].map(d => [d, t(`manage.settings.day.${d}`)]),
        choice: () => choices.map(c => [c.value, text(`${key}.${c.value}`, c.label, String(c.value))]),
    }[type];
    if (options) {
        const set = type === 'weekday' && value !== undefined ? Number(value) : value;
        const fallback = options().find(([v]) => v === unset);
        const blank = fallback ? t('manage.settings.default', { value: fallback[1] }) : t('manage.settings.unset');
        return `<select ${attrs}><option value="">${escHtml(blank)}</option>${options().map(([v, name]) =>
            `<option value="${escHtml(JSON.stringify(v))}"${JSON.stringify(v) === JSON.stringify(set) ? ' selected' : ''}>${escHtml(name)}</option>`).join('')}</select>`;
    }
    const shown = escHtml(Array.isArray(value) ? value.join(', ') : value ?? '');
    const hint = unset === undefined ? '' : ` placeholder="${escHtml(unset)}"`;
    if (type === 'numbers') return `<input ${attrs} type="text" pattern="\\s*(-?\\d+(\\s*,\\s*-?\\d+)*(\\s*,)?\\s*)?" value="${shown}"${hint}>`;
    return `<input ${attrs} type="${type}" value="${shown}"${hint}>`;
}

// What the input `el` of a plugin's field saves; undefined when empty.
function fieldValue(el) {
    const value = el.value.trim();
    if (!value) return undefined;
    if (el.tagName === 'SELECT') return JSON.parse(value);
    if (el.dataset.type === 'number') return Number(value);
    if (el.dataset.type === 'numbers') return value.split(',').map(n => n.trim()).filter(Boolean).map(Number);
    return value;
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
    for (const box of form.querySelectorAll('[data-form]')) {
        const values = {};
        for (const el of box.querySelectorAll('[data-field]')) {
            const value = fieldValue(el);
            if (value !== undefined) values[el.dataset.field] = value;
        }
        plugins[box.dataset.form] = { toml: plugins[box.dataset.form], values };
    }
    return { core, plugins };
}

// The color names of `value`, a list or a comma-separated text.
function colors(value) {
    const names = Array.isArray(value) ? value : String(value ?? '').split(',');
    return names.map(name => String(name).trim().toLowerCase());
}

// Once the server answers after its reload, keep the new settings and messages and reload
// the page, which draws every tab with them.
// Turn the plugin of the switch `box` on or off right away, apart from the form's changes;
// the server then reloads to start or stop it.
async function setPluginOn(box) {
    box.disabled = true;
    try {
        loaded.enabled = (await put('/api/config', { enabled: { [box.dataset.switch]: box.checked } })).enabled;
    } catch (err) {
        box.checked = !box.checked;
        notify(t('common.error', { message: err.message }));
    }
    box.disabled = false;
}

async function settle() {
    for (let i = 0; i < 20; i++) {
        await new Promise(resolve => setTimeout(resolve, 500));
        try {
            await get('/api/config');
            await loadSettings();
            location.reload();
            return;
        } catch (err) {
            // A retry cannot fix a refused token, and repeated 401s get an IP banned.
            if (err.status === 401) return;
            // Any other error: the server is restarting.
        }
    }
}

Object.assign(window, { loadConfig, saveConfig, discardConfig, stepCapacity, setPluginOn });

if (location.hash === '#settings') ready().then(loadConfig);
