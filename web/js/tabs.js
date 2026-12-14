// Keyboard moves for the pages' tab bars (role="tablist"): the arrow keys, Home and End
// select the previous, next, first or last tab. Selecting clicks it, so each page's own
// onclick switches the view, then focus goes to the tab now selected, which a page that
// redraws its tab bar has replaced.

const MOVES = {
    ArrowLeft: (i, n) => (i - 1 + n) % n,
    ArrowRight: (i, n) => (i + 1) % n,
    Home: () => 0,
    End: (i, n) => n - 1,
};

document.addEventListener('keydown', event => {
    const tab = event.target.closest?.('[role="tab"]');
    const move = MOVES[event.key];
    // Alt+arrows go back and forward in the browser's history.
    if (!tab || !move || event.altKey || event.ctrlKey || event.metaKey) return;
    const tabs = [...tab.closest('[role="tablist"]').querySelectorAll('[role="tab"]')];
    event.preventDefault();
    tabs[move(tabs.indexOf(tab), tabs.length)].click();
    document.querySelector('[role="tab"][aria-selected="true"]')?.focus();
});
