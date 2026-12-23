# Glossary

**Club** (_peña_): one football group with its own PyBall deployment, players and rules.

**Meetup** (_convocatoria_): one football session on a date and at a location, with the
players signed up for it and, once made, its teams.

**Active meetup**: the latest meetup that is not closed yet, the one acted on when no
other meetup is named.

**Round** (_ronda_): one match between two of a meetup's teams. A classic meetup has one
round; a triangular has several, the third team waiting each time.

**Signup**: the time during which players may join or leave a meetup, open until its teams
are made.

**Signup page** (_página de apuntarse_): the page where players join or leave the active
meetup themselves, opened from one link the whole club shares.

**Claim** (_nombre reclamado_): the tie between a player and the one browser that may join
or leave for them on the signup page, until that browser releases it or a manager resets it.

**Capacity**: how many players a meetup plays with. A new meetup starts at the club's
default capacity and changes by hand, except that a substitute search falling back to the
default capacity returns to it.

**Substitute search**: the state of a meetup that is looking for players outside the
regulars until its roster reaches its capacity.

**Plugin**: an optional integration, in any language, that the core starts and supervises
and that works only through the plugin API and the event stream.

**Bundled plugin**: a plugin that lives in `plugins/` in this repository and ships with
PyBall; it runs only once `config.toml` declares it.

**Turned off** (_apagado_), of a plugin: still declared, its settings kept, but the core
does not start it until a manager turns it back on.

**Siesta** (_siesta_): the fair way to decide who sits out when more players sign up
than a meetup can take: those who sat out the fewest times are left out first, ties are
drawn at random, and each player left out gets +1 on the siesta list.

**Event**: a record that something happened to a meetup, kept in order so a plugin can
resume from the last one it saw.

**Callup**: the message that announces a meetup in a chat and lets players join or leave
it while signup is open. A meetup has a regulars callup and, once a substitute search
opens, a substitutes callup.

**Activity feed**: the messages announcing what happens to a meetup, posted to a chat the
club chooses: players joining or leaving, its teams made or dropped, its substitute
search opening or closing, its date or location changing, its results, and the meetup
created, closed or cancelled.

**Alert**: a warning or error about the PyBall deployment itself, including a plugin that
crashes, sent to the club's alert channel whether or not any plugin is running.

**Core**: the PyBall server itself, which owns `data/`, serves `/manage` and `/match` and
the plugin API, and starts the plugins.

**Contract suite**: the core's black-box tests, `core/tests/contract/`, which see the core
only through its HTTP API and its `data/` files.

**Message table**: the `<locale>.json` file of messages a consumer shows people, built in or
put by the club in its `data/` folder over the built-in one.

**Season** (_temporada_): from 1 September to 31 August; a meetup belongs to the season
its date falls in.

**Stats** (_estadísticas_): the standings, top scorers and assisters, chemistry pairs and
winning pairs of a season or of all time, counted from finished meetups up to a given
meetup, the latest by default.

**Player card** (_ficha de jugador_): one player's record, matches played, wins, draws,
losses, goals and assists, for a season and for all time.

**Keeper change** (_cambio de portero_): the moment a team swaps its goalkeeper, which
`/match` can call at a fixed interval.

**End-of-match alert** (_aviso de fin de partido_): the sound `/match` plays some minutes
before every clock hour, when the booked pitch runs out.

**Standings** (_clasificación_): players ranked by points, 3 a win and 1 a draw; ties go
to fewer matches played, then name.

**Rank change** (_tendencia_): how many places a player moved in a ranking since the
meetup before; a newcomer has none.

**Chemistry pair** (_conexión letal_): a scorer and the player who assisted them, with how
many goals they combined for.

**Winning pair** (_pareja ganadora_): two players and how many matches they won on the
same team.

**Legacy assists**: assists from before the club used PyBall, counted in its stats.

**Locale**: the club's `core.locale`, which picks the language people read: the pages and
each plugin look for their messages in the locale, then its language, then English.

**Editable settings**: the `config.toml` keys a manager may change from `/manage`: the club's
own keys, each plugin's own keys and whether it is turned off. Tokens, addresses, ports,
folders, alerts and what a plugin runs and may do are not editable settings; they are set in
`config.toml` itself.

**Regular** (_titular_): a player who is called up to every meetup.

**Substitute** (_suplente_): a player who is called up only while a meetup has a substitute
search open.

**Meetup steps**: the three stages `/manage` shows a meetup in: creating it, signup, and
teams and match; it leaves them for History when it closes.

**Skill level** (_nivel_): a 1 to 5 rating a manager gives a player, counted as much as
their stats when teams are balanced.

**Settings schema**: a plugin's description of its editable settings (their names, types,
choices and labels), from which `/manage` draws its form.

**Match sharing** (_compartir el partido_): the Android app opening `/match`, with a match
token, to other devices on the phone's hotspot or Wi-Fi, until it is turned off or the core
stops.
