# Data Directory

🇬🇧 English | 🇪🇸 [Español](data-directory.es.md)

This document describes the workspace layout `--bootstrap` creates and the JSON file
formats PyBall reads and writes. Useful if you want to back up your data, inspect it
directly, or migrate it somewhere else.

## Workspace layout

The workspace is the folder holding `config.toml`: PyBall finds `data/` and `plugins/`
there, and runs plugins from it, wherever it is started from. After running
`--bootstrap` (see [docs/setup.md](setup.md)), it looks like this:

```
pyball/
├── config.toml       # your settings
├── compose.yaml       # docker compose service definition
├── .env               # UID/GID/PORT/TAG
├── README.md          # short pointer back to docs/setup.md
├── plugins/           # your own plugin programs, if any — see docs/plugins/README.md
├── data/
│   ├── players.json   # every player, regardless of meetup
│   ├── legacy_stats.json   # optional — historical assists imported from before PyBall
│   ├── signup_claims.json   # the names claimed on /signup, if any — see below
│   ├── events.jsonl   # every event plugins can read — see below
│   ├── meetups/
│   │   ├── 20260415T2000.json
│   │   ├── 20260422T2000.json
│   │   └── ...         # one file per meetup, named after its date/time
│   ├── backups/       # zips of data/, saved before each import
│   ├── lang/          # optional — your own message tables, see below
│   │   ├── core/      # the core: summary, manifests, stats image
│   │   └── web/       # /manage and /match
│   └── plugins/
│       └── <name>/     # each plugin's own state — see docs/plugins/README.md
```

Every file is plain JSON, written with 2-space indentation, safe to read (or even hand-
edit, carefully) with any text editor. The exception is `events.jsonl`: one JSON object
per line, and never to be edited by hand. Each plugin owns the format of its
`plugins/<name>/` folder.

## `data/players.json`

One shared file listing every player ever created, independent of any meetup:

```json
{
  "players": [
    { "id": "11111111-1111-4111-8111-111111111111", "name": "Juan Pérez", "group": "regular", "position": "defensa" },
    { "id": "22222222-2222-4222-8222-222222222222", "name": "Manu García", "group": "substitute", "position": null }
  ]
}
```

- `id` — a UUID, generated when the player is created.
- `name` — display name, used everywhere (UI, Telegram messages, callup fuzzy-matching).
- `group` — `"regular"` or `"substitute"`, the default group used when parsing a callup.
- `position` — `"portero"`, `"defensa"`, `"centrocampista"`, `"delantero"`, or `null` if
  unset. A loose, typical position, not a rigid assignment — used only as a signal by
  the balanced team-generation algorithm (see
  [docs/workflow.md](workflow.md#3-generate-teams)).
- `skill` — optional whole number from 1 to 5 that the club gives a player, left out when
  unrated. The balanced algorithm counts it as much as the player's match stats, which
  cannot see what goals and assists miss, such as defending. Set it in `/manage`.

## `data/meetups/<date>.json`

One file per meetup, named after its date and time in `YYYYMMDDTHHMM` format (no colon,
which Windows does not allow in a file name). Its shape depends on whether
teams have been assigned yet, and whether it's a classic or triangular meetup — but it's
always the same schema, just with more populated fields as the meetup progresses.

A finished **triangular** (3-team) meetup, after 3 rounds and closed:

```json
{
  "id": "a1b2c3d4-0000-4000-8000-000000000001",
  "date": "2026-07-08T20:00:00",
  "location": "Parque Central",
  "players": ["11111111-...", "22222222-...", "..."],
  "teams": [
    { "name": "A", "players": ["11111111-...", "22222222-...", "33333333-..."], "goalkeeper": "11111111-..." },
    { "name": "B", "players": ["44444444-...", "55555555-...", "66666666-..."], "goalkeeper": null },
    { "name": "C", "players": ["77777777-...", "88888888-...", "99999999-..."], "goalkeeper": null }
  ],
  "matches": [
    {
      "teams_playing": ["A", "B"],
      "result": {
        "score_a": 2,
        "score_b": 0,
        "events": [
          {
            "scorer_id": "11111111-...",
            "assistant_id": "22222222-...",
            "team": "A",
            "timestamp": "20:03:00",
            "is_own_goal": false
          }
        ]
      }
    },
    { "teams_playing": ["A", "C"], "result": { "score_a": 1, "score_b": 1, "events": [] } },
    { "teams_playing": ["C", "B"], "result": { "score_a": 2, "score_b": 1, "events": [] } }
  ],
  "closed": true,
  "capacity": 10,
  "substitute_search": false
}
```

Field notes:

- `players` — everyone convoked to this meetup, regardless of whether they ended up on
  a team (a substitute who was never assigned to a team still appears here).
- `teams` — `null` until teams are generated. A list of 2 (classic) or 3 (triangular)
  named teams. Names are always `"A"`, `"B"`, and (for triangulars) `"C"` — these are
  positional labels, not the display color names configured in `team_colors`. Each
  team's `goalkeeper` is the id of that team's designated goalkeeper for the whole
  session, or `null` if none was set — see
  [docs/workflow.md](workflow.md#3-generate-teams).
- `matches` — starts as `[]`. Each entry is one played (or in-progress) match between
  exactly 2 of the meetup's teams. `teams_playing` references team names, not indices,
  so reordering `teams` never breaks a match's team references. `result` is `null` while
  the match is still in progress (no result recorded yet); a meetup always has at most
  one match with `result: null` at a time — the one currently shown on `/match`.
  - A **classic** meetup only ever has one entry in `matches`.
  - A **triangular** meetup accumulates one entry per round played, in order, and the
    pair of teams in `teams_playing` rotates automatically per the ruleset described in
    [docs/workflow.md](workflow.md#the-triangular-ruleset).
- `events` — one entry per goal, in the order they were scored. `team` is `"A"` or
  `"B"` **relative to this match's `teams_playing`**, not to the meetup's overall
  `teams` list (this matters for a triangular, where a team playing as the "B" side in
  one round might play as "A" in the next).
- `closed` — `true` once the meetup is fully done. A classic meetup closes itself the
  moment its one match gets a result; a triangular stays open across multiple rounds
  until explicitly closed (see
  [docs/workflow.md](workflow.md#5-close-a-triangular-session)).
- `capacity` — how many players this meetup plays with. A new meetup takes
  `meetup_capacity` from `config.toml`; a file without the field loads with it too.
- `substitute_search` — `true` while a substitute search is open (see
  [docs/workflow.md](workflow.md#2-manage-the-roster)); a file without the field loads
  with it closed.

## `data/events.jsonl`

The event log plugins read through `GET /api/v1/events`: one line per thing that
happened to a meetup, in order, kept forever so a plugin that was down can catch up.

```json
{"id": 41, "type": "player.joined", "occurred_at": "2026-04-13T18:02:11+02:00", "meetup": {"id": "a1b2c3d4-...", "date": "2026-04-15T20:00:00", "location": "Parque Central", "capacity": 10, "substitute_search": true, "players": ["11111111-...", "..."], "teams": null, "matches": [], "closed": false}, "player": {"id": "11111111-...", "name": "Manu García", "group": "substitute", "position": null}, "is_substitute": true}
{"id": 42, "type": "substitute_search.closed", "occurred_at": "2026-04-13T18:02:11+02:00", "meetup": {"...": "..."}}
```

- `id` — increases by one per event; a plugin resumes from the last id it saw.
- `type` — what happened, one event per change:

  | Type | When |
  |---|---|
  | `meetup.created` | A meetup is created. |
  | `meetup.roster_replaced` | Its roster is replaced as a whole. |
  | `meetup.date_changed` | It moves to another date. |
  | `meetup.location_changed` | Its location changes. |
  | `meetup.capacity_changed` | Its capacity changes. |
  | `meetup.cancelled` | It is cancelled. |
  | `meetup.closed` | It is closed by hand. |
  | `player.joined`, `player.left` | A player joins or leaves it. |
  | `substitute_search.opened`, `substitute_search.closed` | Its substitute search opens or closes. |
  | `teams.set` | Its teams are generated or assigned. |
  | `teams.dropped` | Its teams are dropped and signup reopens. |
  | `match.closed` | The result of a two-team meetup is recorded, which closes it. |
  | `match.edited` | A recorded result is corrected. |
- `meetup` — the meetup right after the event, in the same shape as
  `GET /api/v1/meetups/active`.
- `player` and `is_substitute` — only on `player.joined` and `player.left`;
  `previous_date` — only on `meetup.date_changed`.

Back it up with the rest of `data/`. Deleting it loses the history plugins resume from,
nothing else.

## `data/signup_claims.json`

The claims of the [signup page](pages.md#signup): which browser joins and leaves for each
player. It exists once someone claims a name.

```json
[
  { "player_id": "11111111-...", "claimed_at": "2026-12-23T18:02:11", "token": "9f2c..." }
]
```

`token` is what the browser's cookie holds: whoever has it can join or leave for that player.
A browser keeps its cookie for this server's address alone, so no export or backup holds this
file and an import leaves it as it is.

## Message tables (optional)

Every message people read comes from a `<locale>.json` table, a flat JSON object of keys
and texts, built into PyBall. To change a wording or add a locale such as `es_AR`, put a
file of that name in the folder of its consumer. It is laid over the built-in table of the
same name, key by key, so it holds only the keys it changes; a locale that is not built in
adds a table of its own (the lookup is `en`, then the language, then the exact locale).

| Consumer | Folder |
|---|---|
| The core: the pasted summary, the manifests, the stats image and the team names of the pages | `data/lang/core/` |
| `/manage`, `/match` and `/signup` | `data/lang/web/` |
| `telegram`, `siesta`, `activity` | `data/plugins/<name>/lang/` |

A file for the exact `locale` also silences the startup warning `no messages for es_AR`.
There is no validation: a missing key shows as its name, and a file that is not a JSON
object of strings is warned about and ignored. Keep the escapes of the built-in text:
MarkdownV2 in `telegram` and `activity` (`\.`, `\(`), HTML in `siesta` (`<b>`, `&amp;`).
Changes apply after a restart.

Team colors are the names of `team_colors` (`white`, `black`, ...), and each consumer shows
them from a `color.<name>` key (`color.white` is `blanco` in `es`). A color with no key shows
as its English name.

## Backup and restore

`/manage` exports and imports `data/` as a `.zip` (see [docs/pages.md](pages.md#datos)). An
import saves the current `data/` to `data/backups/<date>.zip` before replacing it; the folder
is never part of an export, nor is `signup_claims.json`, which an import leaves alone. A zip holds `data/` and a `config.toml`; only these
(`players.json`, `legacy_stats.json`, `events.jsonl`, `meetups/`, `lang/` and `plugins/`) are
accepted under `data/`.

## `data/legacy_stats.json` (optional)

Only needed if your group tracked assists before adopting PyBall and wants that history
folded into season stats. Missing entirely is fine — PyBall treats that the same as an
empty file:

```json
{
  "players": {
    "11111111-1111-4111-8111-111111111111": {
      "assists_by_match": [
        { "date": "2026-04-15T20:00:00", "count": 2 }
      ]
    }
  }
}
```

## Related documentation

- [docs/setup.md](setup.md) — installing, configuring, and running PyBall.
- [docs/workflow.md](workflow.md) — the meetup lifecycle these files record.
