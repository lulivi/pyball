import { upload } from '../api.js';
import { t } from '../i18n.js';
import { ask } from './dialog.js';
import { escHtml } from './views.js';

let picked = null;

// Ask before downloading the export that holds the tokens. A click cannot wait for the
// answer, so it is stopped and the download started once confirmed.
async function confirmSecrets(event) {
    event.preventDefault();
    const { href } = event.currentTarget;
    if (!await ask(t('manage.data.secrets_confirm'), 'manage.data.export_secrets')) return;
    const link = Object.assign(document.createElement('a'), { href, download: '' });
    document.body.appendChild(link);
    link.click();
    link.remove();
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
        } else if (await ask(t('manage.data.import_confirm', { name: file.name }), 'manage.data.replace')) {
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
function buildReview(name, { apply, before, ignored }) {
    const changes = [
        ...Object.entries(apply.core).flatMap(([key, value]) => [
            ...(before.core[key] === null ? [] : [['-', `${key} = ${JSON.stringify(before.core[key])}`]]),
            ['+', `${key} = ${JSON.stringify(value)}`],
        ]),
        ...Object.entries(apply.plugins).flatMap(([plugin, text]) => [
            [' ', `[${plugin}]`],
            ...lineDiff(before.plugins[plugin], text),
        ]),
        ...Object.entries(apply.enabled).flatMap(([plugin, on]) => [
            [' ', `[${plugin}]`],
            ['-', `enabled = ${before.enabled[plugin]}`],
            ['+', `enabled = ${on}`],
        ]),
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
    const diff = lines => `<div class="diff-box"><pre class="diff">${lines.map(([op, text]) =>
        `<span class="${{ '-': 'diff-del', '+': 'diff-add', ' ': 'diff-ctx' }[op]}">${op} ${escHtml(text)}</span>`).join('')}</pre></div>`;
    return `<div class="step-label">${t('manage.import.review', { name: escHtml(name) })}</div>
      <p class="data-help">${t('manage.import.apply_title')}</p>
      ${changes.length ? diff(changes) : `<p class="data-help">${t('manage.import.nothing')}</p>`}
      ${left.length ? `<p class="data-help">${t('manage.import.ignored_title')}</p>${list(left)}` : ''}
      <div class="edit-actions">
        ${changes.length ? `<button class="btn-sm danger" onclick="confirmImport(true)">${t('manage.import.with_config')}</button>` : ''}
        <button class="btn-sm primary" onclick="confirmImport(false)">${t('manage.import.data_only')}</button>
        <button class="btn-sm secondary" onclick="cancelImport()">${t('common.cancel')}</button>
      </div>`;
}

// The lines of `before` and `after` as a diff: [op, text] with op ' ' (kept), '-' (removed) or
// '+' (added), found by the longest common subsequence.
function lineDiff(before, after) {
    const a = before.split('\n').filter(Boolean);
    const b = after.split('\n').filter(Boolean);
    const lcs = Array.from({ length: a.length + 1 }, () => new Array(b.length + 1).fill(0));
    for (let i = a.length - 1; i >= 0; i--) {
        for (let j = b.length - 1; j >= 0; j--) {
            lcs[i][j] = a[i] === b[j] ? lcs[i + 1][j + 1] + 1 : Math.max(lcs[i + 1][j], lcs[i][j + 1]);
        }
    }
    const lines = [];
    let i = 0;
    let j = 0;
    while (i < a.length || j < b.length) {
        if (i < a.length && j < b.length && a[i] === b[j]) lines.push([' ', a[i++]]), j++;
        else if (j === b.length || (i < a.length && lcs[i + 1][j] >= lcs[i][j + 1])) lines.push(['-', a[i++]]);
        else lines.push(['+', b[j++]]);
    }
    return lines;
}

Object.assign(window, { confirmSecrets, importData, confirmImport, cancelImport });
