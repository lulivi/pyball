# activity

🇬🇧 English | 🇪🇸 [Español](README.es.md)

activity posts the meetup activity feed to a Telegram chat: who joins or leaves a
meetup, its teams, substitute searches and results, and each meetup created, moved,
relocated, closed or cancelled. It is a
[bundled plugin](../README.md#bundled-plugins): the PyBall image includes it, and it
runs once you declare it, with or without the Telegram bot.

## The messages

One message per event, in the club's `locale` (shown here in Spanish):

| Event | Message |
|---|---|
| A player signs up | ✅ **Alta** — `Ana` se apunta como titular a la convocatoria del `2026-11-25 20:00`. |
| A player leaves | ❌ **Baja** — `Ana` se desapunta como suplente de la convocatoria del `2026-11-25 20:00`. |
| A meetup is created | 🆕 **Convocatoria creada** — nueva convocatoria para el `2026-11-25 20:00`. |
| A meetup moves to another date | 📅 **Cambio de fecha** — la convocatoria del `2026-11-24 20:00` pasa al `2026-11-25 20:00`. |
| A meetup changes location | 📍 **Cambio de lugar** — la convocatoria del `2026-11-25 20:00` será en `Pista 2`. |
| A substitute search opens | 🔎 **Se buscan suplentes** — faltan jugadores para la convocatoria del `2026-11-25 20:00`. |
| A substitute search closes | 🔒 **Búsqueda de suplentes cerrada** — la convocatoria del `2026-11-25 20:00` ya no busca suplentes. |
| Teams are generated or assigned | ⚽ **Equipos hechos** — ya están los equipos de la convocatoria del `2026-11-25 20:00`. |
| Teams are dropped | ♻️ **Equipos deshechos** — la convocatoria del `2026-11-25 20:00` vuelve a admitir altas y bajas. |
| A result closes a two-team meetup | 🏆 **Partido terminado** — la convocatoria del `2026-11-25 20:00` acaba con `Rojo 3-2 Azul`. |
| A result is corrected | ✏️ **Resultado corregido** — la convocatoria del `2026-11-25 20:00` queda con `Rojo 3-2 Azul, Azul 1-1 Verde`. |
| A meetup is closed by hand | 🏁 **Convocatoria cerrada** — la convocatoria del `2026-11-25 20:00` ha finalizado con `Rojo 3-2 Azul, Azul 1-1 Verde`. |
| A meetup is cancelled | 🚫 **Convocatoria cancelada** — se ha cancelado la convocatoria del `2026-11-25 20:00`. |

Results list every match with a score, each team by its color; a meetup closed with
none leaves them out. Capacity changes and a roster replaced as a whole are not posted.

Every message is posted once and in order. If activity is stopped, or Telegram cannot be
reached, it posts what it missed when it runs again: a message that fails stops the
plugin, PyBall starts it again (see
[How PyBall runs a plugin](../README.md#how-pyball-runs-a-plugin)) and it retries from
that message. Each of those restarts is also an
[alert](../../setup.md#pyballalertstelegram--alerts).

The very first start posts only what happens from then on, not the meetups before it.

## Enable it

Add its table to `config.toml` and restart PyBall:

```toml
[pyball.plugins.activity]
command = ["activity"]
scopes = ["meetups:read"]

[pyball.plugins.activity.telegram]
bot_token = "123456789:ABCdefGHIjklMNOpqrsTUVwxyz"
chat_id = -1001234567890
```

| Key | Description | Default |
|---|---|---|
| `command`, `scopes` | As above: how PyBall starts it and what it may do | — |
| `telegram.bot_token` | Bot that posts the feed; it may be the same bot as PyBall's | none; required with a `chat_id` |
| `telegram.chat_id` | Chat for the feed (negative for groups; `0` = none) | none |
| `telegram.message_thread_id` | Forum topic for the feed (`0` or empty = the main chat) | none |
| `date_format` | How the meetup date is written, with `display_date_format`'s `%` codes; day and month names (`%A`, `%B`, ...) come out in English | `%Y-%m-%d %H:%M` |

Without a `telegram.chat_id`, the feed goes to PyBall's log instead. These keys have no
env overrides.

## Its data

`data/plugins/activity/last_event_id` holds the last event activity posted, where it
resumes after a restart.
