import { upload } from '../api.js';
import { t } from '../i18n.js';

// Ask before downloading the export that holds the tokens.
function confirmSecrets() {
    return confirm(t('manage.data.secrets_confirm'));
}

// Replace the data with the zip picked in `input`, once the user confirms.
async function importData(input) {
    const file = input.files[0];
    const result = document.getElementById('import-result');
    result.textContent = '';
    if (!file) return;
    if (confirm(t('manage.data.import_confirm', { name: file.name }))) {
        try {
            const { backup } = await upload('/api/import', file);
            result.textContent = t('manage.data.imported', { backup });
        } catch (err) {
            result.textContent = err.message;
        }
    }
    input.value = '';
}

Object.assign(window, { confirmSecrets, importData });
