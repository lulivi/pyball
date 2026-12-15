import { get, put } from '../api.js';
import { loadSettings, ready } from '../dates.js';
import { has, t } from '../i18n.js';
import { escHtml } from './views.js';

const COLORS = ['white', 'black', 'red', 'orange', 'yellow', 'green', 'blue', 'purple', 'brown'];
// The form's text and number fields, by key.
const FIELDS = {
    location: 'text', name: 'text', default_hour: 'time', locale: 'text',
    display_date_format: 'text', meetup_capacity: 'number',
};

// Fetch the editable settings and draw the form.
async function loadConfig() {
    try {
        await draw();
    } catch (err) {
        document.getElementById('settings-form').textContent = err.message;
    }
}

async function draw() {
    document.getElementById('settings-form').innerHTML = buildForm(await get('/api/config'));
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
    try {
        await put('/api/config', collect());
        result.textContent = t('manage.settings.saved');
        await settle();
    } catch (err) {
        result.textContent = err.message;
    }
}

function buildForm({ core, plugins, forms = {} }) {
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
    const locale = String(shown('locale') ?? '').replace(/[.@].*$/, '');
    const own = Object.entries(plugins).map(([name, source]) => forms[name]
        ? buildPluginForm(name, forms[name], locale)
        : `<label class="field">${t('manage.settings.plugin', { name: escHtml(name) })}
      ${textarea(name, source)}</label>`).join('');
    const day = row('default_week_day', `<select class="search-box" data-key="default_week_day"${lock('default_week_day')}>${days.join('')}</select>`);
    return `${text('name')}${text('location')}
      <div class="field-row">${day}${text('default_hour')}</div>
      ${row('team_colors', `<div class="field-row three">${selects}</div>`)}
      <div class="field-row">${text('locale')}${text('display_date_format')}</div>
      ${text('meetup_capacity')}
      ${own ? `<div class="fold-sub">${t('manage.settings.plugins')}</div>${own}` : ''}
      <button class="btn-sm primary" onclick="saveConfig()">${t('common.save')}</button>
      <p id="settings-result" class="data-help"></p>`;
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
      <div class="step-label">${escHtml(name)}</div>${rows}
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
async function settle() {
    for (let i = 0; i < 20; i++) {
        await new Promise(resolve => setTimeout(resolve, 500));
        try {
            await get('/api/config');
            await loadSettings();
            location.reload();
            return;
        } catch { /* the server is restarting */ }
    }
}

Object.assign(window, { loadConfig, saveConfig });

if (location.hash === '#settings') ready().then(loadConfig);
