// Paint the browser bar with the club's theme color, the one its manifest carries.

const link = document.querySelector('link[rel=manifest]');
const meta = document.querySelector('meta[name=theme-color]');
if (link && meta) {
    fetch(link.getAttribute('href'))
        .then(res => res.json())
        .then(({ theme_color: color }) => { if (color) meta.content = color; })
        .catch(() => { /* offline: the color in the markup stays */ });
}
