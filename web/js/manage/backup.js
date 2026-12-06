import { upload } from '../api.js';
import { t } from '../i18n.js';
import { escHtml } from './views.js';

let picked = null;

// Ask before downloading the export that holds the tokens.
function confirmSecrets() {
    return confirm(t('manage.data.secrets_confirm'));
}

// Review the zip picked in `input`: what its config.toml changes and ignores, if it has one,
// else ask once and replace the data.
async function importData(input) {
    const file = input.files[0];
    const result = document.getElementById('import-result');
    result.textContent = '';
    document.getElementById('import-review').innerHTML = '';
    picked = null;
    if (!file) return;
    try {
        const plan = await upload('/api/import/preview', file);
        if (plan) {
            picked = file;
            document.getElementById('import-review').innerHTML = buildReview(file.name, plan);
        } else if (confirm(t('manage.data.import_confirm', { name: file.name }))) {
            await replaceData(file, false);
        }
    } catch (err) {
        result.textContent = err.message;
    }
    input.value = '';
}

// Replace the data with the reviewed zip, with its settings when `withConfig`.
async function confirmImport(withConfig) {
    const file = picked;
    document.getElementById('import-review').innerHTML = '';
    if (file) await replaceData(file, withConfig);
}

function cancelImport() {
    picked = null;
    document.getElementById('import-review').innerHTML = '';
}

async function replaceData(file, withConfig) {
    const result = document.getElementById('import-result');
    try {
        const { backup, config } = await upload(`/api/import?config=${withConfig ? 'apply' : 'skip'}`, file);
        result.textContent = t('manage.data.imported', { backup });
        if (config && !config.applied) result.textContent += ` ${t('manage.import.not_applied')}`;
    } catch (err) {
        result.textContent = err.message;
    }
}

// What the zip's config.toml would apply, and what it leaves for config.toml.
function buildReview(name, { apply, ignored }) {
    const changes = [
        ...Object.entries(apply.core).map(([key, value]) => `${key} = ${JSON.stringify(value)}`),
        ...Object.keys(apply.plugins).map(plugin => t('manage.import.plugin_keys', { plugin })),
    ];
    const left = [
        ...Object.entries(ignored.locked).map(([plugin, keys]) =>
            t('manage.import.ignored_locked', { plugin, keys: keys.join(', ') })),
        ...(ignored.tokens ? [t('manage.import.ignored_tokens', { count: ignored.tokens })] : []),
        ...(ignored.core.length ? [t('manage.import.ignored_core', { keys: ignored.core.join(', ') })] : []),
        ...(ignored.alerts ? [t('manage.import.ignored_alerts')] : []),
        ...(ignored.unknown_plugins.length
            ? [t('manage.import.ignored_plugins', { plugins: ignored.unknown_plugins.join(', ') })] : []),
        ...(ignored.pinned.length ? [t('manage.import.ignored_pinned', { keys: ignored.pinned.join(', ') })] : []),
    ];
    const list = items => `<ul class="data-help">${items.map(i => `<li>${escHtml(i)}</li>`).join('')}</ul>`;
    return `<div class="step-label">${t('manage.import.review', { name: escHtml(name) })}</div>
      <p class="data-help">${t('manage.import.apply_title')}</p>
      ${changes.length ? list(changes) : `<p class="data-help">${t('manage.import.nothing')}</p>`}
      ${left.length ? `<p class="data-help">${t('manage.import.ignored_title')}</p>${list(left)}` : ''}
      <div class="edit-actions">
        ${changes.length ? `<button class="btn-sm green" onclick="confirmImport(true)">${t('manage.import.with_config')}</button>` : ''}
        <button class="btn-sm red" onclick="confirmImport(false)">${t('manage.import.data_only')}</button>
        <button class="btn-sm gray" onclick="cancelImport()">${t('common.cancel')}</button>
      </div>`;
}

Object.assign(window, { confirmSecrets, importData, confirmImport, cancelImport });
