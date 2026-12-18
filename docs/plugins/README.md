# Plugins

🇬🇧 English | 🇪🇸 [Español](README.es.md)

A plugin is an optional, long-running program, written in any language, that extends
PyBall without touching its code. It runs for as long as PyBall does, reacting to the
event stream or keeping its own schedule: a job that runs once and exits belongs in cron.

A plugin is either **bundled**, shipped with PyBall, or your own program in
the workspace's `plugins/` folder, which the generated `compose.yaml` mounts at
`/pyball/plugins`. Either way it runs only once `config.toml` declares it (see
[`[pyball.plugins.<name>]`](../setup.md#pyballpluginsname--optional-plugins)). Then start
PyBall as usual: it is still one command.

## Bundled plugins

| Plugin | What it does | `command` |
|---|---|---|
| [activity](activity/README.md) | Posts what happens to each meetup to a Telegram chat: joins and leaves, teams, substitute searches, results, and the meetup created, moved, relocated, closed or cancelled | `["activity"]` |
| [siesta](siesta/README.md) | Decides fairly who sits out when more players sign up than a meetup takes, builds the teams, and opens the next meetup when one ends | `["siesta", "run"]` |
| [telegram](telegram/README.md) | The Telegram bot: callups with join/leave buttons, the substitutes callup, results, stats and admin commands | `["telegram"]` |

Those `command`s are the Docker image's; [without Docker](../deployment.md#without-docker)
they are paths, such as `["./plugins/siesta", "run"]`.

## How PyBall runs a plugin

PyBall runs every declared plugin as a child process, from the workspace directory:

- **Start:** once the web server is up, with three environment variables:
  `PYBALL_API_URL` (the plugin API, e.g. `http://127.0.0.1:8000/api/v1`),
  `PYBALL_API_TOKEN` (the plugin's own token, new at every start) and
  `PYBALL_PLUGIN_NAME`.
- **State:** a plugin keeps whatever it must remember, such as the last event it
  handled, in `data/plugins/<name>/`, creating the folder itself. That folder sits inside
  the mounted `data/`, so it survives container restarts and goes into your backups.
- **Output:** whatever the plugin prints goes to PyBall's log, under
  `pyball.plugins.<name>`.
- **Crashes:** a plugin that exits is started again after 1 s, then 2 s, 4 s, ... up to
  60 s; one that ran for a minute starts again after 1 s. PyBall itself keeps running.
- **Shutdown:** PyBall sends `SIGTERM` to each plugin and, 10 s later, `SIGKILL` to any
  still running. On Windows it kills each plugin at once.

## Settings schema

A settings schema describes a plugin's keys of `[pyball.plugins.<name>]`, so `/manage` can
show them as a form instead of TOML. Bundled plugins come with theirs. For your own, put
`plugins/<name>.settings.json` in the workspace, `<name>` being the table's; such a file
also replaces a bundled plugin's.

```json
{
  "fields": [
    { "key": "chat.id", "type": "number", "required": true,
      "label": { "en": "Chat ID", "es": "ID del chat" } },
    { "key": "tone", "type": "choice", "label": { "en": "Tone", "es": "Tono" },
      "choices": [{ "value": "short", "label": { "en": "Short", "es": "Corto" } }] }
  ]
}
```

| Property | Meaning |
|---|---|
| `key` | The key in the plugin's table, dotted for a sub-table's |
| `type` | `text`, `number` (whole), `numbers` (a list of them), `boolean`, `time` (`HH:MM`), `weekday` (1 = Monday to 7) or `choice` |
| `label` | The field's name by locale or language; the club's locale picks one, then its language, then `en`, then the key. A `manage.plugin.<name>.<key>` entry of the [web message tables](../data-directory.md#message-tables-optional) wins over it, as for the bundled plugins |
| `choices` | For `choice`: each `value` to write and its `label`, named in the message tables as `manage.plugin.<name>.<key>.<value>` |
| `default` | What the plugin takes when the key is unset, shown in the empty field and never written |
| `required` | Whether the form marks it as required (default `false`) |

The schema only shapes the form: the plugin still checks its own values when it starts. A
field left empty removes its key, so the plugin's default applies. A key the schema does not
list, or whose value the field cannot show, stays editable as TOML; a key set to `""` shows as
an empty field. `command`, `scopes` and
tokens are never shown, even when listed. A file that is not a schema is logged as a warning
and the plugin's keys show as TOML.

## The plugin API

A plugin talks to PyBall only through `PYBALL_API_URL`, sending
`Authorization: Bearer $PYBALL_API_TOKEN`. Each write is one logical action and records
one event. Each team of a meetup carries the club's `color` and `emoji` for its position.
The full contract, with every request and response shape and the data of each
event, is the OpenAPI schema at `/api/v1/openapi.json`, browsable at `/api/v1/docs`. The
same schema is committed in the repository as
[`plugins/openapi.json`](../../plugins/openapi.json), so a plugin can generate a client
from it or check its own types against it without a running PyBall.

An error reply is JSON with a `code` saying what was refused and `params` with the values
to word it with, such as `{"code": "player_name_taken", "params": {"name": "Ana"}}`. The core
sends no prose: each plugin words the codes in its own language, and the `ErrorOut` schema
lists them all. `401` is a missing or wrong token, `403` a token without the scope, `404` an
unknown meetup, `409` a meetup that refuses the change. A `422` is either a refused value or,
when the request doesn't match its schema, the code `invalid_field` with the `loc` of the
field at fault and the `type` of the problem.

| Call | Scope | What it does |
|---|---|---|
| `GET /settings` | any | The club's `display_date_format` and `locale`, and the `location` and `default_hour` of a new meetup |
| `GET /players` | `players:read` | Every player |
| `GET /meetups/active` | `meetups:read` | The active meetup, with its capacity and substitute search |
| `GET /meetups?date=<date>` | `meetups:read` | The meetup at that date, as a list of zero or one |
| `GET /meetups/{id}/summary` | `meetups:read` | The result summary of a closed meetup, the one `/manage` copies |
| `GET /stats?scope=season&until={id}` | `meetups:read` | The stats of the season, or of all time with `scope=alltime`: standings, top 10 chemistry pairs and top 5 winning pairs; as of a finished meetup with `until` |
| `GET /stats.png?scope=season` | `meetups:read` | The stats image of the season, or of all time with `scope=alltime` |
| `POST /meetups` | `meetups:write` | Create a meetup; `location` and `capacity` are optional |
| `POST /meetups/next` | `meetups:write` | Create an empty meetup on the next `default_week_day` at `default_hour`, never today; 409 if one exists there |
| `DELETE /meetups/{id}` | `meetups:write` | Cancel the active meetup |
| `PUT` / `DELETE /meetups/{id}/players/{player_id}` | `meetups:write` | Add or remove a player |
| `PUT /meetups/{id}/lineup` | `meetups:write` | Set the roster and, with `team_algorithm` (`balanced` or `random`), make the teams |
| `PUT /meetups/{id}/capacity` | `meetups:write` | Change the capacity |
| `POST` / `DELETE /meetups/{id}/substitute-search` | `meetups:write` | Open or close the substitute search |
| `GET /events` | `meetups:read` | The event stream, below |

## The event stream

`GET /api/v1/events` is a stream of
[server-sent events](https://html.spec.whatwg.org/multipage/server-sent-events.html).
Each event has an `id`, its type as `event`, and a JSON `data` with the meetup as it was
right after (see [`data/events.jsonl`](../data-directory.md#dataeventsjsonl) for the types
and fields). To miss nothing, a plugin keeps the last `id` it handled and reconnects
with `Last-Event-ID: <id>` (or `?after=<id>`): it receives every later event, in order
and without duplicates, then new ones as they happen. `?after=0` replays the whole log;
with neither, the stream starts with the next event: every event written after the
`200` arrives. An idle stream sends a comment every 15 s.
