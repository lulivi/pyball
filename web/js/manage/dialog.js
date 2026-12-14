// The in-page dialog of /manage, in place of the browser's alert(), confirm() and prompt(),
// which on a phone show the page's address over a bare box.

import { t } from '../i18n.js';

// Show `message` and resolve to `value()` of the button pressed, or `dismissed` on Escape.
// Each button is [label key, class, value]; `field` is an input shown under the message,
// whose Enter presses the last button.
function show(message, buttons, { field, dismissed } = {}) {
    return new Promise(resolve => {
        const dialog = document.createElement('dialog');
        dialog.className = 'dialog';
        const done = value => {
            dialog.close();
            dialog.remove();
            resolve(value);
        };
        const text = document.createElement('p');
        text.textContent = message;
        const row = document.createElement('div');
        row.className = 'dialog-buttons';
        row.append(...buttons.map(([label, kind, value]) => {
            const button = document.createElement('button');
            button.className = `btn-sm ${kind}`;
            button.textContent = t(label);
            button.onclick = () => done(value());
            return button;
        }));
        if (field) field.onkeydown = e => { if (e.key === 'Enter') row.lastChild.click(); };
        dialog.append(text, ...(field ? [field] : []), row);
        dialog.oncancel = e => {
            e.preventDefault();
            done(dismissed);
        };
        document.body.appendChild(dialog);
        dialog.showModal();
    });
}

// Tell the manager `message`.
export function notify(message) {
    return show(message, [['common.ok', 'green', () => undefined]]);
}

// Ask `message`; true once the button labelled `action` is pressed, red unless `kind` says
// otherwise, and false on "Go back".
export function ask(message, action, kind = 'red') {
    return show(message, [['common.back', 'gray', () => false], [action, kind, () => true]], { dismissed: false });
}

// Ask `message` with a number field holding `value`; its text, or null on "Go back".
export function askNumber(message, value) {
    const field = document.createElement('input');
    field.type = 'number';
    field.className = 'search-box';
    field.value = value;
    return show(message, [['common.back', 'gray', () => null], ['common.save', 'green', () => field.value]],
        { field, dismissed: null });
}
