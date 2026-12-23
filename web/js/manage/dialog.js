// The in-page dialog of /manage, in place of the browser's native ones, which on a phone
// show the page's address over a bare box.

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
    return show(message, [['common.ok', 'primary', () => undefined]]);
}

// Ask `message`; true once the button labelled `action` is pressed, red unless `kind` says
// otherwise, and false on "Go back".
export function ask(message, action, kind = 'danger') {
    return show(message, [['common.back', 'secondary', () => false], [action, kind, () => true]], { dismissed: false });
}

// Ask `message` with a number field holding `value`; its text, or null on "Go back".
export function askNumber(message, value) {
    const field = document.createElement('input');
    field.type = 'number';
    field.className = 'search-box';
    field.value = value;
    return show(message, [['common.back', 'secondary', () => null], ['common.save', 'primary', () => field.value]],
        { field, dismissed: null });
}

// Ask `message` under the SVG picture `svg`; true once the button labelled `action` is
// pressed, false on "Go back".
export function askWithPicture(message, svg, action) {
    const picture = document.createElement('div');
    picture.className = 'dialog-picture';
    picture.innerHTML = svg;
    return show(message, [['common.back', 'secondary', () => false], [action, 'primary', () => true]],
        { field: picture, dismissed: false });
}

// Show `message` in a toast above the tab bar with an Undo button that runs `onUndo`;
// returns the function that takes the toast away.
export function showUndo(message, onUndo) {
    document.querySelector('.toast')?.remove();
    const toast = document.createElement('div');
    toast.className = 'toast';
    toast.setAttribute('role', 'status');
    const text = document.createElement('span');
    text.textContent = message;
    const undo = document.createElement('button');
    undo.className = 'btn-sm secondary';
    undo.textContent = t('common.undo');
    undo.onclick = onUndo;
    toast.append(text, undo);
    document.body.appendChild(toast);
    return () => toast.remove();
}

// Copy `text`, then run `onDone`, which tells so unless given.
export function copyToClipboard(text, onDone = () => notify(t('common.copied'))) {
    if (navigator.clipboard) {
        navigator.clipboard.writeText(text).then(onDone);
        return;
    }
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.style.cssText = 'position:fixed;opacity:0';
    document.body.appendChild(ta);
    ta.focus();
    ta.select();
    try {
        document.execCommand('copy');
        onDone();
    } catch (e) {
        notify(t('common.copy_failed'));
    }
    document.body.removeChild(ta);
}
