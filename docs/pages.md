# Page Reference

🇬🇧 English | 🇪🇸 [Español](pages.es.md)

This document is a structural tour of PyBall's web pages — what tabs or screens
each one has and what each shows. It doesn't repeat the step-by-step behavior already
covered in [docs/workflow.md](workflow.md), or how each page is protected, covered in
[docs/setup.md's Access tokens section](setup.md#6-access-tokens) — it links to both
instead.

## `/manage`

The admin page. Five tabs; the open one is kept in the URL (`/manage#players`,
`#current`, `#history`, `#stats`, `#settings`), so a reload stays on it:

Each step of Current and the header of every other tab has a "?" button: it opens a short
explanation of that screen and its terms, and ends with a link to its section of these
docs.

What the page asks or tells shows in a dialog of its own. Before an action that cannot be
undone, its red button names it and "Go back" leaves everything as it is.

### Players

The player database: search, add, edit, or remove a player. "Add several" takes one
name per line and adds each as a regular, skipping the names already in the club. The ⋮
button of a row opens its actions: "Card", "Edit" and "Delete". "Delete" hides the player
at once and offers "Undo" for a few seconds; only then is the player deleted. "Card"
opens the player's card in place of their row: matches played, wins, draws, losses, goals, assists and points, for each of the
latest five seasons and for all time, one line each; "All seasons" adds the older ones.

### Current

The active meetup, if one exists, in three steps (create, signup, teams and match; see
[the workflow](workflow.md)): pasting and recognizing a callup
([step 1](workflow.md#1-create-a-meetup)), managing the roster
([step 2](workflow.md#2-manage-the-roster)), including its capacity and the substitute
search, generating or editing teams
([step 3](workflow.md#3-generate-teams)), and opening the match link or showing it to
another device. Each step has one main button in blue: "Next meetup", "Create 2 teams" and "Open match". The
actions that undo work, destroying teams, canceling the match and, for a triangular,
closing the session ([step 5](workflow.md#5-close-a-triangular-session)), sit folded in
the "Danger zone" at the bottom of the step. Empty if no meetup is active.

"Show match QR", next to "Open match", opens the `/match` link as a QR code, made by the
core without any external service, with the link as text and a button to copy it, for
a tablet to scan or type. The link carries `match_token`, never `manage_token`. When
another device couldn't open it, the dialog says why instead: `base_url` points to this
machine (`localhost`, `127.0.0.1` or empty), or `manage_token` is set while
`match_token` is empty, so the link would be refused. In the Android app, a **Share the
match on this network** switch sits above them, with its help:
[Share the match](deployment.md#share-the-match).

### History

History of every closed meetup, newest first, each row with its score, each expandable
into its rounds and goals with the actions to share, copy or correct it — see
[step 6](workflow.md#6-view-stats).

### Stats

The standings, top scorers and assisters, chemistry pairs and winning pairs of a season or of
all time, with the rank change since the meetup before, from the finished meetups. A row of
chips lists the seasons that have finished meetups, newest first, then "All time"; it opens
on the current season, or the newest one with finished meetups. Three cards name the
leaders in points, goals and assists, with "+N" when N more players share the lead. The
standings tint the top three; scorers and assisters show as bars, and the pairs with each
player's initials. The numbers are those of the stats
image and of Telegram's `/meetup_stats`. Each player's matches played, wins, draws, losses, goals,
assists and points show in the standings, for the season or for all time. It needs no
Telegram bot.

### Settings

The club's settings, the signup page, then backup and moving a club, with no shell access.

**Settings** edit `config.toml` from the page, in cards: "Club" (`name`), "Default
meetup" (`default_week_day`, `default_hour`, `location`, and `meetup_capacity` with − and +
buttons), "Team colours" (`team_colors`, a picker per team with each colour's circle and name),
"Language and dates" (`locale`, `display_date_format`) and "Plugins", one folded row per
declared plugin with its own keys: a form when it has a [settings schema](plugins/README.md#settings-schema), as
the bundled ones do, with any key the form leaves out as TOML under "Other keys"; else a
TOML textbox. A field left empty removes its key. Each row's switch turns its plugin off or
on right away, apart from the rest of the form: off writes `enabled = false` to the plugin's
table and the core no longer runs it, its settings kept and still editable; on removes the
key. Like a save, it restarts the listener and every plugin. Once a field changes, a bar above the
tab bar counts the unsaved changes, with "Discard" and "Save and restart". Saving checks the result with the same loader
that reads the file at startup, rewrites `config.toml` with its comments kept and restarts the
listener and the plugins with it; the page then reloads. Invalid TOML, or a key that is not editable, is refused
and changes nothing. A key set by a `PYBALL_*` variable shows as read-only with a lock and the variable's
name: change it there.
Not editable from `/manage`, so set in `config.toml`: `base_url`, `api_port`, `listen_address`, `data_dir`,
`icons_dir`, every token, the alert settings, and each plugin's `command`, `scopes` and
tokens, since `command` would let whoever holds the token run programs on the server.
The server restarts right after answering; if that restart fails, the file is put back and the
log says why. If `config.toml` cannot be written (a read-only mount, a file another user owns), the page
says why.

The "Signup page" card turns [`/signup`](#signup) on and off, on its own and right away: like a
save, it restarts the listener and every plugin.

- **The switch** needs `manage_token` set in `config.toml`: without it, whoever got the link
  could open `/manage` too. A `PYBALL_CORE_SIGNUP_*` variable locks it.
- **The link** shows while the page is on, with "Copy link", to post in the group chat. Turning
  the page off and on again keeps it. **New link** replaces it: the old one stops working, and
  players who already claimed their name keep getting in, even from the old link. The card
  warns when `base_url` points to this machine, as no other device would open the link.
- **Claimed names** lists who claimed theirs and when. **Reset** frees a name for the real
  player to claim. If someone took a name that isn't theirs, use **New link** as well and send
  it only to the club, or they can claim it again.

The Android app has no such card, as other devices cannot reach its server.

The "Backup" card holds export and import.
**Export** downloads a `.zip` with `data/`
(plugin state included, `data/backups/` and the claims of the signup page left out) and the club's keys of `config.toml`:
never a token, `base_url`, a port, an alert, or a plugin's `command` or `scopes`. A comment on
top says so, and each key left out stays as a blank commented line (`# manage_token = ""`)
in its table, so nothing starts with it.
**Export with secrets**, folded under "Advanced" below it, downloads `data/` and the whole `config.toml`; it asks for
confirmation first, because the file holds tokens and commands: treat it like a password. It
is for restoring a whole server by hand, not through import.

**Import** takes a `.zip` and, after a confirmation, replaces `data/` entirely, with no
merging, but for the claims of the signup page, which stay: the current `data/` is first saved as a `.zip` in `data/backups/`, the events are
read again and the plugins restart. The zip is checked before anything is replaced: a path
outside `data/`, an unexpected file or a JSON file PyBall cannot read refuses it and leaves
`data/` untouched.

When the zip has a `config.toml`, a review screen first lists what importing its settings
would change, as a diff with each current value in red (`-`) and the new one in green (`+`),
and what is **ignored**: the `command` and `scopes` of each plugin, tokens,
infrastructure keys, alerts, plugins this server does not declare and keys a `PYBALL_*`
variable sets. **Import the data and the settings** applies only the editable settings, with
the same checks as a save; **Import the data only** leaves `config.toml` as it is.

## `/match`

The scoreboard page, opened on whichever device is tracking the live match.

The screen stays on while a match shows, until its last round is saved.

After 20 seconds without a touch the page switches to an idle screen, black to save
battery: the time with its minutes in big digits (the hour is dimmed), the "Keeper change"
countdown if its timer is running, and the score on each team's colour. Held sideways, the
clock sits between the two scores. Everything moves a few pixels each minute, so nothing
burns into the screen. Tap anywhere to go back. It never shows while editing a past result.

Below the match date, three tabs:

### Time

Two cards:

- **Keeper change**: a countdown for clubs that swap goalkeepers on a timer. Pick a shift
  length (1–15 minutes, default 6) and tap "Start timer"; it counts down, plays a sound
  and flashes the screen at zero, then restarts on its own for the next shift — no need to
  touch it between rotations.
- **End-of-match alert**: a switch for a sound some minutes (1–15, default 5) before every
  clock hour, with the time it rings next ("Next: 20:55"). Turned on when the hour is
  already that close to its end, it waits for the next one. Turn it off to change its
  minutes.

The speaker button of each card plays its sound, so you can check the volume; the keeper
change hides it while it runs. The first tap is also what unlocks sound on mobile.
Both are device-local (not shared with
other `/match` devices) and survive a page reload. The tab is hidden while editing a past
result, and shows the score at the top right.
While it runs, a small countdown pill sits at the top right of the other tabs —
tap it to jump back here. A page reload re-locks audio (a browser rule); the pill then
shows a muted speaker until any tap re-enables the sound.

### Players

The scoreboard, each score on its team's colour, and the tap-to-score grid: tap a player
to register a goal, then whoever assisted it — see
[step 4](workflow.md#4-track-the-match). The scorer's own button turns into "No assist", so
a double tap on the scorer records a goal with no assist. The other team's side offers
"Own goal by" the scorer, which counts for that team, and "Cancel".

Between the scoreboard and the grid, a strip shows the last goal with an "Undo" button that
takes it back; the strip then shows the goal before it. It is hidden while editing a past
result.

Every player fits on the screen without scrolling: the buttons and their names share the
height there is, and from 8 players in a team the scoreboard takes a single row.

### Results

The score, then the goals of the match, newest first: the time each was scored, its team's
colour, the scorer and the assistant, or "Own goal" and the team it counts for. The ⋮ button
of a goal opens its actions: correct the scorer or the assistant, or delete it.
"Finish and save the match" closes out the match with its score; it asks for a second tap.

## `/signup`

The signup page, where players join or leave the active meetup themselves, with no Telegram.
The whole club opens it with one shared link. It is off by default, and
while it is off the link says so.

- **Who are you?** The first time, a player picks their name from the club's players, and a
  cookie remembers it for a year from the last visit. A name claimed in one browser shows
  greyed out as "Already claimed" in the others, which can neither take nor change it. Whoever
  is not on the list asks the manager to add them.
- **The meetup:** one button, "Join" or "Leave", over how many players signed up out of the
  capacity and the callup as `/manage` shows it to copy, with the player's own name standing
  out. A regular sees the names of everyone signed up; a substitute, only those of the
  substitutes. When the player cannot join, the page says why.
- **Not you?** releases the name, so the browser can pick another and anyone with the link can
  claim it.

The rules are the callup's: players join or leave until the teams are made, a regular may join
past the capacity, and a substitute joins only during a
[substitute search](workflow.md#2-manage-the-roster).

A claim belongs to one browser: the browser inside a chat app and the phone's own keep
separate cookies, so a player should always open the link the same way.

## Related documentation

- [docs/workflow.md](workflow.md) — the step-by-step behavior behind these pages.
- [docs/setup.md](setup.md) — access tokens and how each page is protected.
