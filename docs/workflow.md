# Application Workflow

🇬🇧 English | 🇪🇸 [Español](workflow.es.md)

This document walks through the full life of a meetup in PyBall: creating it, building
teams, playing, and closing it out — covering both match formats PyBall supports. Every
step can be done from the `/manage` and `/match` web pages; where a Telegram bot command
exists too (only with the [telegram](plugins/telegram/README.md) plugin enabled), it's
noted alongside.

The Current tab of `/manage` shows a meetup in three steps: **1. Create meetup**,
**2. Signup** and **3. Teams and match**. The current step is open, the ones before it
fold into one ✓ line with their summary and the ones after it are greyed out. Steps 2 and
3 below are those steps; a meetup leaves them for History when it closes. While the club
has no players, step 1 starts with a checklist: check the settings, add the players,
create the first meetup.

## The two match formats

Every meetup uses one of two formats, decided when you generate teams:

- **Classic (2 teams):** one team plays another in a single ~1-hour match. This is the
  traditional format — team A vs. team B, one final score.
- **Triangular (3 teams):** three teams share a session of repeated short matches with
  an automatic "winner stays on" ruleset (details in
  [The triangular ruleset](#the-triangular-ruleset) below). PyBall computes who plays
  next after every result — no one needs to apply the rules by hand.

Nothing else about the workflow changes based on the format — creating the meetup,
managing the roster, and viewing stats work the same way either way.

## 1. Create a meetup

A meetup is one scheduled session: a date, a time, a location, and a roster of players.

- **`/manage`:** paste the callup text (a line with its date, then a list of confirmed and
  reserve players, one per line) into the first box and click "Recognize players".
  PyBall reads the date from the first line written in `display_date_format`, with day and
  month names in the `locale`'s language, and refuses a callup that has none; `/manage`
  writes the dates of the callups it copies the same way, so they paste back. It
  fuzzy-matches each name against your player database, flags anything ambiguous or
  unrecognized for you to resolve, and lets you exclude reserves. Parentheses are part of the name,
  as in "Diego (José G)"; write notes in square brackets, as in "Bruno [goalkeeper]", and
  PyBall ignores them. A player named twice is
  marked as repeated, and you can't confirm until each player appears once. Confirming creates the meetup with that roster —
  if a Telegram regulars chat is configured, the callup message with "✔ Join" / "✖ Leave"
  buttons is posted there automatically, so players can join or leave the roster
  themselves by tapping a button. The substitutes chat is **not** notified at this point —
  see [step 2](#2-manage-the-roster) for opening it up to subs when you're ready.
- **[siesta](plugins/siesta/README.md#the-next-meetup):** with `open_next_meetup = true`,
  the next meetup is created as soon as one ends, as "Next meetup" in
  `/manage` would.

## 2. Manage the roster

Before generating teams you can still adjust who's playing. On Telegram, regulars
usually do this themselves via the "✔ Join" / "✖ Leave" buttons from step 1.

- **[`/signup`](pages.md#signup):** with the signup page on, players join or leave
  themselves from one link the whole club shares.
- **`/manage`:** "Edit" opens the same edit mode used for teams —
  remove, replace or search-and-add players, then "Save callup".
- **Capacity:** every meetup plays with a number of players, its capacity, which starts
  at `meetup_capacity` from `config.toml`. Change it for one meetup from "Capacity"
  in `/manage` (e.g. 12 for a 6 vs 6, or 15 for a 7 vs 8 with a rotating substitute);
  the next meetup starts again at the default.
- **Substitute search:** "Find substitutes" in `/manage` (or a plugin, through the
  plugin API) opens a search while the roster is below capacity. If a substitutes chat
  is configured, Telegram posts a separate message there with its own "✔ Join" /
  "✖ Leave" buttons. Opening it is a deliberate, manual step, so regulars get priority
  for a few days before substitutes are searched.

  The search closes by itself as soon as the roster reaches the capacity, whoever fills
  the last spot, regular or substitute, and the substitutes message is edited to
  "✅ Full" without buttons, so no substitute can sneak in before you generate
  teams. You can also close it by hand with "Close search", or by lowering the
  capacity to the roster you have. A full roster can't open a search: raise the
  capacity first (10 → 12), then search. If you raised it and players leave until the
  roster is back at the default, the capacity returns to the default: with 11 players
  searching for 12, one leave brings you to 10 and the search is complete. Regulars can
  keep joining regardless.

## 3. Generate teams

This is where you choose the match format:

- **`/manage`:** click "Create 2 teams" for a classic match, or "Create 3
  teams" for a triangular ("Redo with 2" and "Redo with 3" once teams exist). Teams are built with a balanced algorithm (weighted by
  recent results and legacy stats, if configured) or randomly. You can also open
  "Edit" afterward to manually move, replace, add, or remove players
  from any team (the same panel works for 2 or 3 teams), swap two teams' squads with the
  "A ↔ B" buttons, or change the meetup's date and location.

The teams show as one card each, in their colour, with the goalkeeper marked "GK"; a
triangular's three cards stack, and the team sitting out the round being played reads
"Waiting". "Copy" gives the same teams as chat text.

As soon as teams are assigned, the first match is ready to track — no separate "start"
step needed.

Goalkeepers and outfield positions (see
[docs/data-directory.md](data-directory.md#dataplayersjson)) are handled automatically
by the balanced algorithm: a player positioned as `portero` is a candidate to become
their team's designated goalkeeper for the session — weighted by a historical
goals-conceded score, so a team is never guaranteed one but the strongest available
keepers tend to end up on different teams. The other three positions
(`defensa`/`centrocampista`/`delantero`) are used as a softer signal to avoid stacking
one team with every player of the same position. The algorithm rates each player from
their goals, assists and wins, blending this season with all time, and keeps the
strongest players on different teams. A player's skill level (1 to 5, set in `/manage`)
counts as much as those stats, so give one to players whose game they do not show. You can always see or override which
player is a team's goalkeeper from "Edit".

The moment teams exist, signup closes automatically: Telegram's "✔ Join" /
"✖ Leave" buttons disappear from the callup and substitutes messages, and any open
substitute search closes — nobody can join or leave the roster anymore once teams
exist.

Once teams exist, "Open match" is the step's main button, and "Show match QR" (the
`/match` URL as a QR code and as text to copy, with `match_token` embedded;
see [pages](pages.md#current)) sits under it. "Destroy teams", "Cancel match" and, for a triangular, "Close triangular"
live in the folded "Danger zone" at the bottom of the step, and each asks for
confirmation, as regenerating teams does. As soon as the first match result is
recorded, regenerating, cancelling and destroying disappear altogether. "Edit"
(reassigning players between the already-generated teams, or changing the date and
location) keeps working throughout.

Changed your mind? "Destroy teams" discards the current teams
and returns to the roster view, so you can edit the convocatoria and search for
substitutes again. It's available until the first match result is
recorded — after that, the only way to undo the session is correcting the result
after the fact (see [step 6](#6-view-stats)).

## 4. Track the match

Open `/match` on whatever device is scoring the game (phone, tablet). It automatically
shows the currently pending match — no manual setup, no QR code to scan.

- Tap a player to register a goal, optionally picking an assist.
- When the match is over, tap "Finish and save the match" in the **Results** tab, then
  tap again to confirm.
- If you rotate goalkeepers on a timer, the **Time** tab runs a repeating countdown
  (default 6 minutes) that sounds one long, flat beep and flashes at each interval — set
  it once when the match kicks off and swap keepers on the next dead ball whenever you
  hear it.
- To get a heads-up before the pitch's booked hour runs out, turn on the end-of-match
  alert in the same **Time** tab — it fires N minutes before every clock hour (5 by default,
  adjustable 1–15) with a referee-style whistle ("pi · pi · piiiii"), clearly different
  from the rotation beep; both can run at the same time.

**For a classic meetup**, finishing the one match closes the meetup automatically — a
summary is posted (to Telegram, if configured) and the meetup moves into the
"History" tab in `/manage`.

**For a triangular**, finishing a match doesn't close the meetup — PyBall computes the
next pairing per [the ruleset](#the-triangular-ruleset) and `/match` immediately shows
the next round, ready to keep tracking. Repeat step 4 for as many rounds as the session
runs.

## 5. Close a triangular session

Because a triangular has no fixed number of rounds, an admin closes it explicitly when
the session's time is up:

- **`/manage`:** the "Close triangular" button appears in the Danger zone of the Current
  tab whenever the active meetup is a triangular (it's hidden for classic matches, which
  don't need it).

Closing posts a summary covering every round played in the session. A classic meetup
never needs this — it closes itself the moment its one match finishes.

## 6. View stats

- **`/manage` → "History" tab:** a list of every closed meetup, newest first, each row
  with its location, how many played and its score (a triangular's points per team). Tap
  one to expand it: the score in team-colour tiles and the goals in order (time, team
  colour, scorer · assistant). A triangular adds its standings on top and shows every
  round. "Share image and text" shares the season stats image as of that meetup with its
  chat summary; "Copy text", "Image" and "Correct", to fix a result entered wrong, sit
  under it. In the chat summary of a classic match, each team's roster shows every
  player's goals/assists/own-goals, followed by a chronological events list under `*GOALS:*`.
  For a triangular, the summary opens with each team's roster (with session-wide
  per-player stats) and its win/draw/loss record for the session (e.g.
  `⚪ White (1W 1D 0L)`), then each round shows just its score and its own events list.
  Telegram's post-match message uses this same format.
- **`/manage` → "Stats" tab:** the season's standings, top scorers and assisters, chemistry
  pairs and winning pairs, with chips for past seasons and for all time. Each player's record, goals and
  assists show in the standings. It works with no Telegram bot. In "Players", "Card" in the ⋮ menu
  of a player opens their card: the same numbers for each of the latest five seasons and for all time, to see how they
  evolve, with "All seasons" for the older ones.
- **Telegram:** `/meetup_stats [season|alltime]` (`temporada`, `historico`) posts season or all-time stats as
  an image. The standings rank by points; on equal points, the player with fewer
  matches played ranks first.

## The triangular ruleset

PyBall applies these rules automatically after every recorded result — you never need to
work out who plays next by hand:

- Each match is timed and refereed off-app (typically 7 minutes) — PyBall only ever
  records a final score, it doesn't track a live countdown.
- Whichever team reaches 2 goals first wins immediately, regardless of the opponent's
  score (2-0 and 2-1 are both immediate wins for the team that got to 2 first).
  Otherwise, whoever is ahead when time is called wins.
- A team can play at most 3 consecutive matches before it's forced to sit out, even if
  it just won.
- **On a win:** the winner stays on to face the team that was waiting — unless the
  winner has now won 3 in a row, in which case the winner sits out instead and the team
  that just lost stays on to face the one waiting.
- **On a draw:** the team with more consecutive matches played sits out; the other team
  stays on. A draw in the very first match of the session (both teams tied) is broken by
  a random pick instead.
- Who sits out for the very first match of the session is also chosen at random.
- The session has no fixed length or match count — it runs until an admin closes it (see
  [step 5](#5-close-a-triangular-session)).

## Related documentation

- [docs/pages.md](pages.md) — a structural tour of each page's tabs and screens.
- [docs/setup.md](setup.md) — installing, configuring, and running PyBall.
- [docs/data-directory.md](data-directory.md) — where meetups, players, and match
  results are stored on disk.
