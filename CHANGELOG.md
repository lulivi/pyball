# CHANGELOG

<!-- version list -->

## v19.1.1 (2027-01-01)

### Bug Fixes

- **core**: Match parentheses in a callup as part of the name
  ([#170](https://github.com/lulivi/pyball/pull/170),
  [`7d3923c`](https://github.com/lulivi/pyball/commit/7d3923cbbf908b1dbbc2d6415c339e36b018fe8c))

- **manage**: Catch repeated players and match parentheses in pasted callups
  ([#170](https://github.com/lulivi/pyball/pull/170),
  [`7d3923c`](https://github.com/lulivi/pyball/commit/7d3923cbbf908b1dbbc2d6415c339e36b018fe8c))

- **manage**: Refuse a callup that names a player twice
  ([#170](https://github.com/lulivi/pyball/pull/170),
  [`7d3923c`](https://github.com/lulivi/pyball/commit/7d3923cbbf908b1dbbc2d6415c339e36b018fe8c))

- **manage**: Say the callup review creates the meetup, not the teams
  ([#170](https://github.com/lulivi/pyball/pull/170),
  [`7d3923c`](https://github.com/lulivi/pyball/commit/7d3923cbbf908b1dbbc2d6415c339e36b018fe8c))


## v19.1.0 (2026-12-30)

### Bug Fixes

- **web**: Stop asking the server once a token is refused
  ([#166](https://github.com/lulivi/pyball/pull/166),
  [`7a7ca48`](https://github.com/lulivi/pyball/commit/7a7ca480a6d92c0cd510fc3e45b43b9113b08653))

### Documentation

- Say club instead of peña, and myclub in the example subdomain
  ([#166](https://github.com/lulivi/pyball/pull/166),
  [`7a7ca48`](https://github.com/lulivi/pyball/commit/7a7ca480a6d92c0cd510fc3e45b43b9113b08653))

- **deployment**: Block repeated wrong tokens with fail2ban
  ([#166](https://github.com/lulivi/pyball/pull/166),
  [`7a7ca48`](https://github.com/lulivi/pyball/commit/7a7ca480a6d92c0cd510fc3e45b43b9113b08653))

- **deployment**: Use miclub as the example subdomain in Spanish
  ([#166](https://github.com/lulivi/pyball/pull/166),
  [`7a7ca48`](https://github.com/lulivi/pyball/commit/7a7ca480a6d92c0cd510fc3e45b43b9113b08653))

### Features

- Ban IPs that keep failing the token check ([#166](https://github.com/lulivi/pyball/pull/166),
  [`7a7ca48`](https://github.com/lulivi/pyball/commit/7a7ca480a6d92c0cd510fc3e45b43b9113b08653))

- **caddy**: Log every club's requests without their tokens
  ([#166](https://github.com/lulivi/pyball/pull/166),
  [`7a7ca48`](https://github.com/lulivi/pyball/commit/7a7ca480a6d92c0cd510fc3e45b43b9113b08653))

- **deploy**: Fail2ban filter and jail for refused tokens
  ([#166](https://github.com/lulivi/pyball/pull/166),
  [`7a7ca48`](https://github.com/lulivi/pyball/commit/7a7ca480a6d92c0cd510fc3e45b43b9113b08653))


## v19.0.0 (2026-12-26)

### Bug Fixes

- **android**: Pass the match token on every start
  ([#165](https://github.com/lulivi/pyball/pull/165),
  [`cec6f3e`](https://github.com/lulivi/pyball/commit/cec6f3e6ef7e0f5d219228b7f60a0b12618d57a3))

### Build System

- Set both page tokens in the smoke tests and the local run
  ([#165](https://github.com/lulivi/pyball/pull/165),
  [`cec6f3e`](https://github.com/lulivi/pyball/commit/cec6f3e6ef7e0f5d219228b7f60a0b12618d57a3))

### Features

- **core**: Require match_token and manage_token, with a minimum length
  ([#165](https://github.com/lulivi/pyball/pull/165),
  [`cec6f3e`](https://github.com/lulivi/pyball/commit/cec6f3e6ef7e0f5d219228b7f60a0b12618d57a3))

### Refactoring

- Drop the code for a missing page token ([#165](https://github.com/lulivi/pyball/pull/165),
  [`cec6f3e`](https://github.com/lulivi/pyball/commit/cec6f3e6ef7e0f5d219228b7f60a0b12618d57a3))


## v18.15.0 (2026-12-23)

### Features

- Players sign up for meetups from one shared link
  ([#162](https://github.com/lulivi/pyball/pull/162),
  [`704c1e9`](https://github.com/lulivi/pyball/commit/704c1e9effb52958fd1e60404e39a767e1403013))

- **core**: Add the keys of the signup page ([#162](https://github.com/lulivi/pyball/pull/162),
  [`704c1e9`](https://github.com/lulivi/pyball/commit/704c1e9effb52958fd1e60404e39a767e1403013))

- **core**: Let players claim a name and join or leave over /api/signup
  ([#162](https://github.com/lulivi/pyball/pull/162),
  [`704c1e9`](https://github.com/lulivi/pyball/commit/704c1e9effb52958fd1e60404e39a767e1403013))

- **core**: Log the signup link at startup ([#162](https://github.com/lulivi/pyball/pull/162),
  [`704c1e9`](https://github.com/lulivi/pyball/commit/704c1e9effb52958fd1e60404e39a767e1403013))

- **core**: Tell players when the signup page is off
  ([#162](https://github.com/lulivi/pyball/pull/162),
  [`704c1e9`](https://github.com/lulivi/pyball/commit/704c1e9effb52958fd1e60404e39a767e1403013))

- **manage**: Turn the signup page on and manage it from Settings
  ([#162](https://github.com/lulivi/pyball/pull/162),
  [`704c1e9`](https://github.com/lulivi/pyball/commit/704c1e9effb52958fd1e60404e39a767e1403013))

- **web**: Add the /signup page ([#162](https://github.com/lulivi/pyball/pull/162),
  [`704c1e9`](https://github.com/lulivi/pyball/commit/704c1e9effb52958fd1e60404e39a767e1403013))

- **web**: Head the meetup on /signup as the copied callup
  ([#162](https://github.com/lulivi/pyball/pull/162),
  [`704c1e9`](https://github.com/lulivi/pyball/commit/704c1e9effb52958fd1e60404e39a767e1403013))

- **web**: Make the player's own name stand out on /signup
  ([#162](https://github.com/lulivi/pyball/pull/162),
  [`704c1e9`](https://github.com/lulivi/pyball/commit/704c1e9effb52958fd1e60404e39a767e1403013))

- **web**: Show the callup on /signup as /manage does
  ([#162](https://github.com/lulivi/pyball/pull/162),
  [`704c1e9`](https://github.com/lulivi/pyball/commit/704c1e9effb52958fd1e60404e39a767e1403013))


## v18.14.0 (2026-12-21)

### Bug Fixes

- **manage**: Put the plugin switch beside its row, not in the summary
  ([#161](https://github.com/lulivi/pyball/pull/161),
  [`bc1dfe5`](https://github.com/lulivi/pyball/commit/bc1dfe5b24d54a84a1d9c28692fd861aff4d3257))

### Features

- **core**: Leave a plugin turned off with enabled = false
  ([#161](https://github.com/lulivi/pyball/pull/161),
  [`bc1dfe5`](https://github.com/lulivi/pyball/commit/bc1dfe5b24d54a84a1d9c28692fd861aff4d3257))

- **core**: Log which plugins start and which are turned off
  ([#161](https://github.com/lulivi/pyball/pull/161),
  [`bc1dfe5`](https://github.com/lulivi/pyball/commit/bc1dfe5b24d54a84a1d9c28692fd861aff4d3257))

- **core**: Read, save and import whether each plugin is turned off
  ([#161](https://github.com/lulivi/pyball/pull/161),
  [`bc1dfe5`](https://github.com/lulivi/pyball/commit/bc1dfe5b24d54a84a1d9c28692fd861aff4d3257))

- **manage**: Turn each plugin on or off from /manage
  ([#161](https://github.com/lulivi/pyball/pull/161),
  [`bc1dfe5`](https://github.com/lulivi/pyball/commit/bc1dfe5b24d54a84a1d9c28692fd861aff4d3257))

- **manage**: Turn each plugin on or off from its settings row
  ([#161](https://github.com/lulivi/pyball/pull/161),
  [`bc1dfe5`](https://github.com/lulivi/pyball/commit/bc1dfe5b24d54a84a1d9c28692fd861aff4d3257))

### Testing

- **plugins**: Each bundled plugin starts with enabled in its table
  ([#161](https://github.com/lulivi/pyball/pull/161),
  [`bc1dfe5`](https://github.com/lulivi/pyball/commit/bc1dfe5b24d54a84a1d9c28692fd861aff4d3257))


## v18.13.0 (2026-12-19)

### Bug Fixes

- **android**: Find the hotspot on any phone and ask for local network access
  ([#159](https://github.com/lulivi/pyball/pull/159),
  [`818a877`](https://github.com/lulivi/pyball/commit/818a8778f97cb174a166a2ba79752e27f93f4546))

### Documentation

- Describe sharing the match from the Android app
  ([#159](https://github.com/lulivi/pyball/pull/159),
  [`818a877`](https://github.com/lulivi/pyball/commit/818a8778f97cb174a166a2ba79752e27f93f4546))

### Features

- **android**: Share /match with devices on the same network
  ([#159](https://github.com/lulivi/pyball/pull/159),
  [`818a877`](https://github.com/lulivi/pyball/commit/818a8778f97cb174a166a2ba79752e27f93f4546))

- **android**: Share the match with devices on the same network
  ([#159](https://github.com/lulivi/pyball/pull/159),
  [`818a877`](https://github.com/lulivi/pyball/commit/818a8778f97cb174a166a2ba79752e27f93f4546))

- **manage**: Add the match-sharing switch of the Android app
  ([#159](https://github.com/lulivi/pyball/pull/159),
  [`818a877`](https://github.com/lulivi/pyball/commit/818a8778f97cb174a166a2ba79752e27f93f4546))

- **manage**: Show the match-sharing switch as a sliding toggle
  ([#159](https://github.com/lulivi/pyball/pull/159),
  [`818a877`](https://github.com/lulivi/pyball/commit/818a8778f97cb174a166a2ba79752e27f93f4546))


## v18.12.0 (2026-12-18)

### Features

- **core**: Send the /match link as a QR code, or why it cannot be one
  ([#158](https://github.com/lulivi/pyball/pull/158),
  [`eafcce7`](https://github.com/lulivi/pyball/commit/eafcce797ef861a4855145e9efb337676e2aee14))

- **manage**: Show the /match link as a QR code ([#158](https://github.com/lulivi/pyball/pull/158),
  [`eafcce7`](https://github.com/lulivi/pyball/commit/eafcce797ef861a4855145e9efb337676e2aee14))


## v18.11.0 (2026-12-18)

### Features

- **core**: Serve the default location and hour in the settings
  ([#157](https://github.com/lulivi/pyball/pull/157),
  [`576cc53`](https://github.com/lulivi/pyball/commit/576cc5384b61c2c131830285493512d33c680c2f))

- **manage**: Prefill the create-meetup form with the club's location and hour
  ([#157](https://github.com/lulivi/pyball/pull/157),
  [`576cc53`](https://github.com/lulivi/pyball/commit/576cc5384b61c2c131830285493512d33c680c2f))

- **web**: Prefill the create-meetup form with the club's location and hour
  ([#157](https://github.com/lulivi/pyball/pull/157),
  [`576cc53`](https://github.com/lulivi/pyball/commit/576cc5384b61c2c131830285493512d33c680c2f))


## v18.10.2 (2026-12-18)

### Bug Fixes

- **api**: Give a meetup with a blank location the club's default
  ([#156](https://github.com/lulivi/pyball/pull/156),
  [`581af5b`](https://github.com/lulivi/pyball/commit/581af5b76cc0e99afb075510a33723829b646193))

- **core**: Stop on a SIGTERM that comes during a reload
  ([#156](https://github.com/lulivi/pyball/pull/156),
  [`581af5b`](https://github.com/lulivi/pyball/commit/581af5b76cc0e99afb075510a33723829b646193))

- **core**: Stop on a SIGTERM that comes during a reload
  ([#154](https://github.com/lulivi/pyball/pull/154),
  [`80393df`](https://github.com/lulivi/pyball/commit/80393dff75e59e913b01f5dff1531630c1dea75b))

### Continuous Integration

- **core**: Gate the core on its CRAP score ([#156](https://github.com/lulivi/pyball/pull/156),
  [`581af5b`](https://github.com/lulivi/pyball/commit/581af5b76cc0e99afb075510a33723829b646193))

- **core**: Gate the core on its CRAP score ([#154](https://github.com/lulivi/pyball/pull/154),
  [`80393df`](https://github.com/lulivi/pyball/commit/80393dff75e59e913b01f5dff1531630c1dea75b))

### Refactoring

- **core**: Split the meetup update and the settings edit
  ([#156](https://github.com/lulivi/pyball/pull/156),
  [`581af5b`](https://github.com/lulivi/pyball/commit/581af5b76cc0e99afb075510a33723829b646193))

- **core**: Split the meetup update and the settings edit
  ([#154](https://github.com/lulivi/pyball/pull/154),
  [`80393df`](https://github.com/lulivi/pyball/commit/80393dff75e59e913b01f5dff1531630c1dea75b))

### Testing

- **core**: Cover the sampled splits of a big roster
  ([#156](https://github.com/lulivi/pyball/pull/156),
  [`581af5b`](https://github.com/lulivi/pyball/commit/581af5b76cc0e99afb075510a33723829b646193))

- **core**: Cover the sampled splits of a big roster
  ([#154](https://github.com/lulivi/pyball/pull/154),
  [`80393df`](https://github.com/lulivi/pyball/commit/80393dff75e59e913b01f5dff1531630c1dea75b))

- **core**: Cover the untested logic in the CRAP warning band
  ([#156](https://github.com/lulivi/pyball/pull/156),
  [`581af5b`](https://github.com/lulivi/pyball/commit/581af5b76cc0e99afb075510a33723829b646193))

- **core**: Move the contract suite into the core's integration tests
  ([#156](https://github.com/lulivi/pyball/pull/156),
  [`581af5b`](https://github.com/lulivi/pyball/commit/581af5b76cc0e99afb075510a33723829b646193))

- **core**: Move the contract suite into the core's integration tests
  ([#154](https://github.com/lulivi/pyball/pull/154),
  [`80393df`](https://github.com/lulivi/pyball/commit/80393dff75e59e913b01f5dff1531630c1dea75b))

- **core**: Move the contract suite into the core's integration tests
  ([#152](https://github.com/lulivi/pyball/pull/152),
  [`4ddada9`](https://github.com/lulivi/pyball/commit/4ddada9c73859438be5c4a5fd2c8f5368560f1fd))


## v18.10.1 (2026-12-15)

### Bug Fixes

- **web**: Centre the date in the /match header ([#149](https://github.com/lulivi/pyball/pull/149),
  [`7ee8c89`](https://github.com/lulivi/pyball/commit/7ee8c8910c9219e4bbc30164d81d14e9bfb10ea7))


## v18.10.0 (2026-12-15)

### Bug Fixes

- **match**: Bigger player names ([#147](https://github.com/lulivi/pyball/pull/147),
  [`eec6203`](https://github.com/lulivi/pyball/commit/eec6203e542288b7e19eff5fc1e5cb38a0e864cd))

- **match**: Keep the assist question whole for a scorer with a long name
  ([#147](https://github.com/lulivi/pyball/pull/147),
  [`eec6203`](https://github.com/lulivi/pyball/commit/eec6203e542288b7e19eff5fc1e5cb38a0e864cd))

- **match**: One size for every player's name, cut short when it does not fit
  ([#147](https://github.com/lulivi/pyball/pull/147),
  [`eec6203`](https://github.com/lulivi/pyball/commit/eec6203e542288b7e19eff5fc1e5cb38a0e864cd))

### Features

- **match**: Black idle screen with the clock, and the screen kept on while a match shows
  ([#147](https://github.com/lulivi/pyball/pull/147),
  [`eec6203`](https://github.com/lulivi/pyball/commit/eec6203e542288b7e19eff5fc1e5cb38a0e864cd))

- **match**: Keeper change and end-of-match alert cards on the Time tab
  ([#147](https://github.com/lulivi/pyball/pull/147),
  [`eec6203`](https://github.com/lulivi/pyball/commit/eec6203e542288b7e19eff5fc1e5cb38a0e864cd))

- **match**: Results as a timeline with the score on top and a menu per goal
  ([#147](https://github.com/lulivi/pyball/pull/147),
  [`eec6203`](https://github.com/lulivi/pyball/commit/eec6203e542288b7e19eff5fc1e5cb38a0e864cd))

- **match**: Scores on their team's colour, Undo for the last goal and player buttons that fit the
  screen ([#147](https://github.com/lulivi/pyball/pull/147),
  [`eec6203`](https://github.com/lulivi/pyball/commit/eec6203e542288b7e19eff5fc1e5cb38a0e864cd))

- **web**: Dark scoreboard, Time and Results cards and an AMOLED idle screen on /match
  ([#147](https://github.com/lulivi/pyball/pull/147),
  [`eec6203`](https://github.com/lulivi/pyball/commit/eec6203e542288b7e19eff5fc1e5cb38a0e864cd))


## v18.9.0 (2026-12-15)

### Bug Fixes

- **match**: Break a long word in a player's name instead of widening the column
  ([#146](https://github.com/lulivi/pyball/pull/146),
  [`91b7bed`](https://github.com/lulivi/pyball/commit/91b7bed0233d71145b0994952ff499526a7adaed))

- **match**: Cut a player's name at two lines on their button
  ([#146](https://github.com/lulivi/pyball/pull/146),
  [`91b7bed`](https://github.com/lulivi/pyball/commit/91b7bed0233d71145b0994952ff499526a7adaed))

- **web**: Keep the tab bar in place on Stats with long pair names
  ([#146](https://github.com/lulivi/pyball/pull/146),
  [`91b7bed`](https://github.com/lulivi/pyball/commit/91b7bed0233d71145b0994952ff499526a7adaed))

### Features

- **web**: Keep long player names on the screen and show colours in the team pickers
  ([#146](https://github.com/lulivi/pyball/pull/146),
  [`91b7bed`](https://github.com/lulivi/pyball/commit/91b7bed0233d71145b0994952ff499526a7adaed))

- **web**: Show each team colour in its picker's options
  ([#146](https://github.com/lulivi/pyball/pull/146),
  [`91b7bed`](https://github.com/lulivi/pyball/commit/91b7bed0233d71145b0994952ff499526a7adaed))


## v18.8.0 (2026-12-15)

### Features

- **core**: Closed meetups list their players, teams and rounds
  ([#143](https://github.com/lulivi/pyball/pull/143),
  [`9ccc9e3`](https://github.com/lulivi/pyball/commit/9ccc9e3da8a8731f084286d324bc23731525f504))

- **web**: A ⋮ menu and Undo on the rows of Players
  ([#143](https://github.com/lulivi/pyball/pull/143),
  [`9ccc9e3`](https://github.com/lulivi/pyball/commit/9ccc9e3da8a8731f084286d324bc23731525f504))

- **web**: Button hierarchy, team cards and card layouts across the /manage tabs
  ([#143](https://github.com/lulivi/pyball/pull/143),
  [`9ccc9e3`](https://github.com/lulivi/pyball/commit/9ccc9e3da8a8731f084286d324bc23731525f504))

- **web**: History rows with their score and a card per round
  ([#143](https://github.com/lulivi/pyball/pull/143),
  [`9ccc9e3`](https://github.com/lulivi/pyball/commit/9ccc9e3da8a8731f084286d324bc23731525f504))

- **web**: One primary action per step and a danger zone on Current
  ([#143](https://github.com/lulivi/pyball/pull/143),
  [`9ccc9e3`](https://github.com/lulivi/pyball/commit/9ccc9e3da8a8731f084286d324bc23731525f504))

- **web**: Season chips, leader cards and bar lists on Stats
  ([#143](https://github.com/lulivi/pyball/pull/143),
  [`9ccc9e3`](https://github.com/lulivi/pyball/commit/9ccc9e3da8a8731f084286d324bc23731525f504))

- **web**: Settings as cards with an unsaved-changes bar
  ([#143](https://github.com/lulivi/pyball/pull/143),
  [`9ccc9e3`](https://github.com/lulivi/pyball/commit/9ccc9e3da8a8731f084286d324bc23731525f504))

- **web**: Team cards in step 3 of Current ([#143](https://github.com/lulivi/pyball/pull/143),
  [`9ccc9e3`](https://github.com/lulivi/pyball/commit/9ccc9e3da8a8731f084286d324bc23731525f504))

- **web**: The player card takes the standings' columns
  ([#143](https://github.com/lulivi/pyball/pull/143),
  [`9ccc9e3`](https://github.com/lulivi/pyball/commit/9ccc9e3da8a8731f084286d324bc23731525f504))


## v18.7.0 (2026-12-14)

### Bug Fixes

- **web**: Tab labels that fit a narrow screen, and browser keys left alone
  ([#142](https://github.com/lulivi/pyball/pull/142),
  [`1f46dba`](https://github.com/lulivi/pyball/commit/1f46dbaa727c2d856ade2da26add69437e394103))

### Build System

- **android**: Update Gradle to 9.9.4 ([#137](https://github.com/lulivi/pyball/pull/137),
  [`87c2ae6`](https://github.com/lulivi/pyball/commit/87c2ae673ee6ecafac667dad0e999918a4fedab8))

### Continuous Integration

- Build the APK on the runner ([#137](https://github.com/lulivi/pyball/pull/137),
  [`87c2ae6`](https://github.com/lulivi/pyball/commit/87c2ae673ee6ecafac667dad0e999918a4fedab8))

- Cache what the dist jobs compile ([#137](https://github.com/lulivi/pyball/pull/137),
  [`87c2ae6`](https://github.com/lulivi/pyball/commit/87c2ae673ee6ecafac667dad0e999918a4fedab8))

- Speed up the dist jobs ([#137](https://github.com/lulivi/pyball/pull/137),
  [`87c2ae6`](https://github.com/lulivi/pyball/commit/87c2ae673ee6ecafac667dad0e999918a4fedab8))

### Features

- **web**: Bottom tab bar on /manage and /match ([#142](https://github.com/lulivi/pyball/pull/142),
  [`1f46dba`](https://github.com/lulivi/pyball/commit/1f46dbaa727c2d856ade2da26add69437e394103))

- **web**: Shared design tokens, focus ring and reduced motion
  ([#142](https://github.com/lulivi/pyball/pull/142),
  [`1f46dba`](https://github.com/lulivi/pyball/commit/1f46dbaa727c2d856ade2da26add69437e394103))

- **web**: Shared design tokens, SVG icons and a bottom tab bar on /manage and /match
  ([#142](https://github.com/lulivi/pyball/pull/142),
  [`1f46dba`](https://github.com/lulivi/pyball/commit/1f46dbaa727c2d856ade2da26add69437e394103))

- **web**: SVG icons in place of emoji on /manage and /match
  ([#142](https://github.com/lulivi/pyball/pull/142),
  [`1f46dba`](https://github.com/lulivi/pyball/commit/1f46dbaa727c2d856ade2da26add69437e394103))

### Refactoring

- **web**: Spacing tokens in the pages' styles ([#142](https://github.com/lulivi/pyball/pull/142),
  [`1f46dba`](https://github.com/lulivi/pyball/commit/1f46dbaa727c2d856ade2da26add69437e394103))

### Testing

- **core**: Wait for the plugin to start before counting it in the reload test
  ([#138](https://github.com/lulivi/pyball/pull/138),
  [`17db2cc`](https://github.com/lulivi/pyball/commit/17db2ccdee2d84ae06c72b7367d5b4b38cc794bc))


## v18.6.0 (2026-12-14)

### Bug Fixes

- **web**: Wait for the messages before drawing a tab opened by its URL
  ([#134](https://github.com/lulivi/pyball/pull/134),
  [`107a61c`](https://github.com/lulivi/pyball/commit/107a61c1180eea54ff81fc7301d0a8517e63d964))

### Code Style

- **web**: Give the tabs of /manage the same width
  ([#134](https://github.com/lulivi/pyball/pull/134),
  [`107a61c`](https://github.com/lulivi/pyball/commit/107a61c1180eea54ff81fc7301d0a8517e63d964))

- **web**: Space the plugin forms of /manage apart
  ([#134](https://github.com/lulivi/pyball/pull/134),
  [`107a61c`](https://github.com/lulivi/pyball/commit/107a61c1180eea54ff81fc7301d0a8517e63d964))

### Documentation

- **adr**: Record why plugins describe their settings in a schema file
  ([#134](https://github.com/lulivi/pyball/pull/134),
  [`107a61c`](https://github.com/lulivi/pyball/commit/107a61c1180eea54ff81fc7301d0a8517e63d964))

### Features

- **core**: Serve a form for each plugin with a settings schema
  ([#134](https://github.com/lulivi/pyball/pull/134),
  [`107a61c`](https://github.com/lulivi/pyball/commit/107a61c1180eea54ff81fc7301d0a8517e63d964))

- **web**: Ask and tell in a dialog of its own in /manage
  ([#134](https://github.com/lulivi/pyball/pull/134),
  [`107a61c`](https://github.com/lulivi/pyball/commit/107a61c1180eea54ff81fc7301d0a8517e63d964))

- **web**: Edit plugin settings from a form in /manage
  ([#134](https://github.com/lulivi/pyball/pull/134),
  [`107a61c`](https://github.com/lulivi/pyball/commit/107a61c1180eea54ff81fc7301d0a8517e63d964))

- **web**: Fold the export with secrets under Advanced in /manage
  ([#134](https://github.com/lulivi/pyball/pull/134),
  [`107a61c`](https://github.com/lulivi/pyball/commit/107a61c1180eea54ff81fc7301d0a8517e63d964))

- **web**: Plugin settings form, an advanced export block and in-page dialogs in /manage
  ([#134](https://github.com/lulivi/pyball/pull/134),
  [`107a61c`](https://github.com/lulivi/pyball/commit/107a61c1180eea54ff81fc7301d0a8517e63d964))

### Refactoring

- Name the bundled plugins' settings in the web message tables
  ([#134](https://github.com/lulivi/pyball/pull/134),
  [`107a61c`](https://github.com/lulivi/pyball/commit/107a61c1180eea54ff81fc7301d0a8517e63d964))

- Show what a plugin takes when a setting is left empty
  ([#134](https://github.com/lulivi/pyball/pull/134),
  [`107a61c`](https://github.com/lulivi/pyball/commit/107a61c1180eea54ff81fc7301d0a8517e63d964))

- **core**: Show an empty text in a plugin's settings as an unset field
  ([#134](https://github.com/lulivi/pyball/pull/134),
  [`107a61c`](https://github.com/lulivi/pyball/commit/107a61c1180eea54ff81fc7301d0a8517e63d964))

- **web**: Attach the secrets download link before following it
  ([#134](https://github.com/lulivi/pyball/pull/134),
  [`107a61c`](https://github.com/lulivi/pyball/commit/107a61c1180eea54ff81fc7301d0a8517e63d964))

- **web**: Show a plugin's other keys only when it has some
  ([#134](https://github.com/lulivi/pyball/pull/134),
  [`107a61c`](https://github.com/lulivi/pyball/commit/107a61c1180eea54ff81fc7301d0a8517e63d964))


## v18.5.0 (2026-12-14)

### Bug Fixes

- **web**: Align the counts of the stats tables to the right edge like the standings
  ([#132](https://github.com/lulivi/pyball/pull/132),
  [`9294011`](https://github.com/lulivi/pyball/commit/92940118512c0cab77507cf6cd3e66d451d7d833))

- **web**: Keep the stats columns the same width when a player card opens
  ([#132](https://github.com/lulivi/pyball/pull/132),
  [`9294011`](https://github.com/lulivi/pyball/commit/92940118512c0cab77507cf6cd3e66d451d7d833))

### Documentation

- Describe the Stats tab and the player card ([#132](https://github.com/lulivi/pyball/pull/132),
  [`9294011`](https://github.com/lulivi/pyball/commit/92940118512c0cab77507cf6cd3e66d451d7d833))

### Features

- **core**: Serve the stats of a season and of all time to /manage
  ([#132](https://github.com/lulivi/pyball/pull/132),
  [`9294011`](https://github.com/lulivi/pyball/commit/92940118512c0cab77507cf6cd3e66d451d7d833))

- **web**: Add a Stats tab with the season and all-time stats to /manage
  ([#132](https://github.com/lulivi/pyball/pull/132),
  [`9294011`](https://github.com/lulivi/pyball/commit/92940118512c0cab77507cf6cd3e66d451d7d833))

- **web**: Draw the top scorers and assisters side by side
  ([#132](https://github.com/lulivi/pyball/pull/132),
  [`9294011`](https://github.com/lulivi/pyball/commit/92940118512c0cab77507cf6cd3e66d451d7d833))

- **web**: Lay the standings out as the stats image does, with goals and assists
  ([#132](https://github.com/lulivi/pyball/pull/132),
  [`9294011`](https://github.com/lulivi/pyball/commit/92940118512c0cab77507cf6cd3e66d451d7d833))

- **web**: Let the player card take the place of its row, as the edit form does
  ([#132](https://github.com/lulivi/pyball/pull/132),
  [`9294011`](https://github.com/lulivi/pyball/commit/92940118512c0cab77507cf6cd3e66d451d7d833))

- **web**: Open a player card with the season and all-time record
  ([#132](https://github.com/lulivi/pyball/pull/132),
  [`9294011`](https://github.com/lulivi/pyball/commit/92940118512c0cab77507cf6cd3e66d451d7d833))

- **web**: Open the player card from a 📊 button next to edit in Players
  ([#132](https://github.com/lulivi/pyball/pull/132),
  [`9294011`](https://github.com/lulivi/pyball/commit/92940118512c0cab77507cf6cd3e66d451d7d833))

- **web**: Show season stats and a player card in /manage
  ([#132](https://github.com/lulivi/pyball/pull/132),
  [`9294011`](https://github.com/lulivi/pyball/commit/92940118512c0cab77507cf6cd3e66d451d7d833))

- **web**: Show the latest five seasons on a player card, with a button for the older ones
  ([#132](https://github.com/lulivi/pyball/pull/132),
  [`9294011`](https://github.com/lulivi/pyball/commit/92940118512c0cab77507cf6cd3e66d451d7d833))

- **web**: Show the player card as one compact panel in place of the row, in Players and Stats
  ([#132](https://github.com/lulivi/pyball/pull/132),
  [`9294011`](https://github.com/lulivi/pyball/commit/92940118512c0cab77507cf6cd3e66d451d7d833))

- **web**: Show the player card in place, under its row, instead of a popup
  ([#132](https://github.com/lulivi/pyball/pull/132),
  [`9294011`](https://github.com/lulivi/pyball/commit/92940118512c0cab77507cf6cd3e66d451d7d833))

- **web**: Split wins, draws and losses on the player card and align its numbers
  ([#132](https://github.com/lulivi/pyball/pull/132),
  [`9294011`](https://github.com/lulivi/pyball/commit/92940118512c0cab77507cf6cd3e66d451d7d833))

### Refactoring

- **web**: Keep the player card in Players, where the Stats tab already shows the numbers
  ([#132](https://github.com/lulivi/pyball/pull/132),
  [`9294011`](https://github.com/lulivi/pyball/commit/92940118512c0cab77507cf6cd3e66d451d7d833))


## v18.4.0 (2026-12-13)

### Build System

- **dist**: Keep the pinned Rust toolchain between local builds
  ([#131](https://github.com/lulivi/pyball/pull/131),
  [`026cd79`](https://github.com/lulivi/pyball/commit/026cd790cc9e54e9df5ae163831fe11e22b218bf))

### Features

- **web**: Add several players at once from the Players tab
  ([#131](https://github.com/lulivi/pyball/pull/131),
  [`026cd79`](https://github.com/lulivi/pyball/commit/026cd790cc9e54e9df5ae163831fe11e22b218bf))

- **web**: Explain each /manage screen behind a ? button
  ([#131](https://github.com/lulivi/pyball/pull/131),
  [`026cd79`](https://github.com/lulivi/pyball/commit/026cd790cc9e54e9df5ae163831fe11e22b218bf))

- **web**: Explain the position in the Players help
  ([#131](https://github.com/lulivi/pyball/pull/131),
  [`026cd79`](https://github.com/lulivi/pyball/commit/026cd790cc9e54e9df5ae163831fe11e22b218bf))

- **web**: Guide new managers through /manage with steps and help buttons
  ([#131](https://github.com/lulivi/pyball/pull/131),
  [`026cd79`](https://github.com/lulivi/pyball/commit/026cd790cc9e54e9df5ae163831fe11e22b218bf))

- **web**: Label the copy button of the teams step like the signup one
  ([#131](https://github.com/lulivi/pyball/pull/131),
  [`026cd79`](https://github.com/lulivi/pyball/commit/026cd790cc9e54e9df5ae163831fe11e22b218bf))

- **web**: Put the new-player buttons above the players list
  ([#131](https://github.com/lulivi/pyball/pull/131),
  [`026cd79`](https://github.com/lulivi/pyball/commit/026cd790cc9e54e9df5ae163831fe11e22b218bf))

- **web**: Show the Current tab of /manage as three steps
  ([#131](https://github.com/lulivi/pyball/pull/131),
  [`026cd79`](https://github.com/lulivi/pyball/commit/026cd790cc9e54e9df5ae163831fe11e22b218bf))

### Refactoring

- **web**: Name the /manage tabs in English and keep the open one in the URL
  ([#131](https://github.com/lulivi/pyball/pull/131),
  [`026cd79`](https://github.com/lulivi/pyball/commit/026cd790cc9e54e9df5ae163831fe11e22b218bf))


## v18.3.1 (2026-12-13)

### Bug Fixes

- Show the unauthorized page in the club's locale
  ([#126](https://github.com/lulivi/pyball/pull/126),
  [`0658939`](https://github.com/lulivi/pyball/commit/06589395ded456f00bf43fbbb0a0c65259b15be0))

### Continuous Integration

- Cache the Android emulator and retry the smoke job
  ([#122](https://github.com/lulivi/pyball/pull/122),
  [`920ba91`](https://github.com/lulivi/pyball/commit/920ba912b7f58806d371aa32d6759af8049ee96b))

- Extract the Windows smoke archive without unzip
  ([#126](https://github.com/lulivi/pyball/pull/126),
  [`0658939`](https://github.com/lulivi/pyball/commit/06589395ded456f00bf43fbbb0a0c65259b15be0))

- Report an unavailable macOS arm64 runner as a warning
  ([#123](https://github.com/lulivi/pyball/pull/123),
  [`fc1747e`](https://github.com/lulivi/pyball/commit/fc1747e471d5abf60840be507698d65e278ce490))

- Stop the Android smoke job from failing on a cut emulator download
  ([#122](https://github.com/lulivi/pyball/pull/122),
  [`920ba91`](https://github.com/lulivi/pyball/commit/920ba912b7f58806d371aa32d6759af8049ee96b))

- Uninstall the app from the cached AVD before the smoke test
  ([#122](https://github.com/lulivi/pyball/pull/122),
  [`920ba91`](https://github.com/lulivi/pyball/commit/920ba912b7f58806d371aa32d6759af8049ee96b))

### Testing

- Rerun CI on a warm Android cache ([#122](https://github.com/lulivi/pyball/pull/122),
  [`920ba91`](https://github.com/lulivi/pyball/commit/920ba912b7f58806d371aa32d6759af8049ee96b))


## v18.3.0 (2026-12-09)

### Bug Fixes

- **contract**: Wait for the reload before the next call of a settings test
  ([#119](https://github.com/lulivi/pyball/pull/119),
  [`ae012c9`](https://github.com/lulivi/pyball/commit/ae012c9fbbc4251ca7f7c847564209a05e3ce136))

### Continuous Integration

- Add a macOS arm64 workflow that attaches its archive when green
  ([#118](https://github.com/lulivi/pyball/pull/118),
  [`5408af7`](https://github.com/lulivi/pyball/commit/5408af7324759541e5f06c6755b5453a8457fcef))

- Take macOS arm64 jobs off the release path ([#118](https://github.com/lulivi/pyball/pull/118),
  [`5408af7`](https://github.com/lulivi/pyball/commit/5408af7324759541e5f06c6755b5453a8457fcef))

- Take macOS arm64 off the release path ([#118](https://github.com/lulivi/pyball/pull/118),
  [`5408af7`](https://github.com/lulivi/pyball/commit/5408af7324759541e5f06c6755b5453a8457fcef))

### Documentation

- Describe the macOS arm64 workflow and its late archive
  ([#118](https://github.com/lulivi/pyball/pull/118),
  [`5408af7`](https://github.com/lulivi/pyball/commit/5408af7324759541e5f06c6755b5453a8457fcef))

- Name the pages' buttons as the UI shows them ([#114](https://github.com/lulivi/pyball/pull/114),
  [`bce7469`](https://github.com/lulivi/pyball/commit/bce7469922265597ae8549283e6fb91c489d07ab))

- **readme**: Choose a platform to run PyBall on ([#116](https://github.com/lulivi/pyball/pull/116),
  [`ac1cedc`](https://github.com/lulivi/pyball/commit/ac1cedcd3056f9a77a3655029a5021a04bea3555))

### Features

- **manage**: Show an icon with a short name on each tab
  ([#114](https://github.com/lulivi/pyball/pull/114),
  [`bce7469`](https://github.com/lulivi/pyball/commit/bce7469922265597ae8549283e6fb91c489d07ab))

- **match**: Show an icon above each tab name ([#114](https://github.com/lulivi/pyball/pull/114),
  [`bce7469`](https://github.com/lulivi/pyball/commit/bce7469922265597ae8549283e6fb91c489d07ab))

- **web**: Show an icon with a short name on the page tabs
  ([#114](https://github.com/lulivi/pyball/pull/114),
  [`bce7469`](https://github.com/lulivi/pyball/commit/bce7469922265597ae8549283e6fb91c489d07ab))


## v18.2.0 (2026-12-08)

### Bug Fixes

- **android**: Give the WebView the whole screen ([#112](https://github.com/lulivi/pyball/pull/112),
  [`5ce5b96`](https://github.com/lulivi/pyball/commit/5ce5b968716817143138b0eb0979a76b0651f1d3))

- **android**: Keep no offline copy of the pages in the app
  ([#112](https://github.com/lulivi/pyball/pull/112),
  [`5ce5b96`](https://github.com/lulivi/pyball/commit/5ce5b968716817143138b0eb0979a76b0651f1d3))

- **core**: Draw the stats image's emoji on Android
  ([#112](https://github.com/lulivi/pyball/pull/112),
  [`5ce5b96`](https://github.com/lulivi/pyball/commit/5ce5b968716817143138b0eb0979a76b0651f1d3))

- **manage**: Reload the page after saving the settings
  ([#112](https://github.com/lulivi/pyball/pull/112),
  [`5ce5b96`](https://github.com/lulivi/pyball/commit/5ce5b968716817143138b0eb0979a76b0651f1d3))

- **manage**: Reload the page when the club's language changes
  ([#112](https://github.com/lulivi/pyball/pull/112),
  [`5ce5b96`](https://github.com/lulivi/pyball/commit/5ce5b968716817143138b0eb0979a76b0651f1d3))

- **manage**: Show the page in the club's language from the first paint
  ([#112](https://github.com/lulivi/pyball/pull/112),
  [`5ce5b96`](https://github.com/lulivi/pyball/commit/5ce5b968716817143138b0eb0979a76b0651f1d3))

### Continuous Integration

- **android**: Build the APK as one more dist target
  ([#112](https://github.com/lulivi/pyball/pull/112),
  [`5ce5b96`](https://github.com/lulivi/pyball/commit/5ce5b968716817143138b0eb0979a76b0651f1d3))

- **android**: Build, smoke test and publish the APK
  ([#112](https://github.com/lulivi/pyball/pull/112),
  [`5ce5b96`](https://github.com/lulivi/pyball/commit/5ce5b968716817143138b0eb0979a76b0651f1d3))

### Features

- **android**: Add the Android app ([#112](https://github.com/lulivi/pyball/pull/112),
  [`5ce5b96`](https://github.com/lulivi/pyball/commit/5ce5b968716817143138b0eb0979a76b0651f1d3))

- **android**: Build the core for Android and ship an APK
  ([#112](https://github.com/lulivi/pyball/pull/112),
  [`5ce5b96`](https://github.com/lulivi/pyball/commit/5ce5b968716817143138b0eb0979a76b0651f1d3))

- **android**: Pull down to reload /manage ([#112](https://github.com/lulivi/pyball/pull/112),
  [`5ce5b96`](https://github.com/lulivi/pyball/commit/5ce5b968716817143138b0eb0979a76b0651f1d3))

- **manage**: Open the match link from the teams tab
  ([#112](https://github.com/lulivi/pyball/pull/112),
  [`5ce5b96`](https://github.com/lulivi/pyball/commit/5ce5b968716817143138b0eb0979a76b0651f1d3))

- **manage**: Share the stats through the Android app's share sheet
  ([#112](https://github.com/lulivi/pyball/pull/112),
  [`5ce5b96`](https://github.com/lulivi/pyball/commit/5ce5b968716817143138b0eb0979a76b0651f1d3))


## v18.1.0 (2026-12-08)

### Documentation

- Run PyBall on Windows and macOS without Docker ([#111](https://github.com/lulivi/pyball/pull/111),
  [`3d73192`](https://github.com/lulivi/pyball/commit/3d73192b5c0f341f67a03d211601b4c7233f8dee))

### Features

- **release**: Publish Windows and macOS builds ([#111](https://github.com/lulivi/pyball/pull/111),
  [`3d73192`](https://github.com/lulivi/pyball/commit/3d73192b5c0f341f67a03d211601b4c7233f8dee))

### Refactoring

- **make**: Name the smoke targets smoke-docker and smoke-archive
  ([#111](https://github.com/lulivi/pyball/pull/111),
  [`3d73192`](https://github.com/lulivi/pyball/commit/3d73192b5c0f341f67a03d211601b4c7233f8dee))

- **release**: Rename tarball to release archive ([#111](https://github.com/lulivi/pyball/pull/111),
  [`3d73192`](https://github.com/lulivi/pyball/commit/3d73192b5c0f341f67a03d211601b4c7233f8dee))


## v18.0.0 (2026-12-07)

### Features

- **core**: Run natively on Windows and macOS ([#110](https://github.com/lulivi/pyball/pull/110),
  [`6d82af9`](https://github.com/lulivi/pyball/commit/6d82af9cf2b09fdc86c9880388f88b844967aa7b))

### Breaking Changes

- **core**: Meetup files are meetups/YYYYMMDDTHHMM.json. Rename existing YYYY-MM-DDTHH:MM.json files
  by hand, also after importing an older export.


## v17.7.0 (2026-12-07)

### Build System

- Share the Rust Makefile and toolchain ([#108](https://github.com/lulivi/pyball/pull/108),
  [`6f328e0`](https://github.com/lulivi/pyball/commit/6f328e09b6192e77b876ac8516d57dd9a3b0fd59))

- **docker**: Build the image from dist.sh ([#108](https://github.com/lulivi/pyball/pull/108),
  [`6f328e0`](https://github.com/lulivi/pyball/commit/6f328e09b6192e77b876ac8516d57dd9a3b0fd59))

### Continuous Integration

- Check license headers in shell ([#108](https://github.com/lulivi/pyball/pull/108),
  [`6f328e0`](https://github.com/lulivi/pyball/commit/6f328e09b6192e77b876ac8516d57dd9a3b0fd59))

- Run every check through make ([#108](https://github.com/lulivi/pyball/pull/108),
  [`6f328e0`](https://github.com/lulivi/pyball/commit/6f328e09b6192e77b876ac8516d57dd9a3b0fd59))

### Documentation

- Fix the Spanish layout bullet ([#108](https://github.com/lulivi/pyball/pull/108),
  [`6f328e0`](https://github.com/lulivi/pyball/commit/6f328e09b6192e77b876ac8516d57dd9a3b0fd59))

- List Docker as a requirement ([#108](https://github.com/lulivi/pyball/pull/108),
  [`6f328e0`](https://github.com/lulivi/pyball/commit/6f328e09b6192e77b876ac8516d57dd9a3b0fd59))

### Features

- **bootstrap**: Move --bootstrap out of the core into the image
  ([#109](https://github.com/lulivi/pyball/pull/109),
  [`86fb875`](https://github.com/lulivi/pyball/commit/86fb87560766ae95ce23b829b375ba73b88277e4))

- **bootstrap**: Remove --bootstrap from the core
  ([#109](https://github.com/lulivi/pyball/pull/109),
  [`86fb875`](https://github.com/lulivi/pyball/commit/86fb87560766ae95ce23b829b375ba73b88277e4))

- **bootstrap**: Write the Docker workspace from a script in the image
  ([#109](https://github.com/lulivi/pyball/pull/109),
  [`86fb875`](https://github.com/lulivi/pyball/commit/86fb87560766ae95ce23b829b375ba73b88277e4))

### Refactoring

- Move scripts and templates ([#108](https://github.com/lulivi/pyball/pull/108),
  [`6f328e0`](https://github.com/lulivi/pyball/commit/6f328e09b6192e77b876ac8516d57dd9a3b0fd59))

- Move the compose files to deploy/ ([#108](https://github.com/lulivi/pyball/pull/108),
  [`6f328e0`](https://github.com/lulivi/pyball/commit/6f328e09b6192e77b876ac8516d57dd9a3b0fd59))

- Remove the Python tooling ([#108](https://github.com/lulivi/pyball/pull/108),
  [`6f328e0`](https://github.com/lulivi/pyball/commit/6f328e09b6192e77b876ac8516d57dd9a3b0fd59))

- **ci**: Simplify the CI, its scripts and the tooling
  ([#108](https://github.com/lulivi/pyball/pull/108),
  [`6f328e0`](https://github.com/lulivi/pyball/commit/6f328e09b6192e77b876ac8516d57dd9a3b0fd59))

- **funnelbot**: Rewrite in Rust ([#108](https://github.com/lulivi/pyball/pull/108),
  [`6f328e0`](https://github.com/lulivi/pyball/commit/6f328e09b6192e77b876ac8516d57dd9a3b0fd59))


## v17.6.0 (2026-12-06)

### Build System

- **release**: Add a README to the release tarballs
  ([#107](https://github.com/lulivi/pyball/pull/107),
  [`5ef3c51`](https://github.com/lulivi/pyball/commit/5ef3c51b230ddc9cebc7d405659274daef73f8af))

- **release**: Pack the core and bundled plugins into Linux tarballs
  ([#107](https://github.com/lulivi/pyball/pull/107),
  [`5ef3c51`](https://github.com/lulivi/pyball/commit/5ef3c51b230ddc9cebc7d405659274daef73f8af))

- **release**: Ship config.toml readable only by its owner
  ([#107](https://github.com/lulivi/pyball/pull/107),
  [`5ef3c51`](https://github.com/lulivi/pyball/commit/5ef3c51b230ddc9cebc7d405659274daef73f8af))

### Continuous Integration

- **workflow**: Ask for the next version on pull requests too
  ([#107](https://github.com/lulivi/pyball/pull/107),
  [`5ef3c51`](https://github.com/lulivi/pyball/commit/5ef3c51b230ddc9cebc7d405659274daef73f8af))

- **workflow**: Build, smoke test and publish the release tarballs
  ([#107](https://github.com/lulivi/pyball/pull/107),
  [`5ef3c51`](https://github.com/lulivi/pyball/commit/5ef3c51b230ddc9cebc7d405659274daef73f8af))

- **workflow**: Silence git's initial-branch hint
  ([#102](https://github.com/lulivi/pyball/pull/102),
  [`aa87752`](https://github.com/lulivi/pyball/commit/aa877520c48004b08abcbe39378c5fff69c9f823))

### Documentation

- **deployment**: Run PyBall without Docker from the release tarballs
  ([#107](https://github.com/lulivi/pyball/pull/107),
  [`5ef3c51`](https://github.com/lulivi/pyball/commit/5ef3c51b230ddc9cebc7d405659274daef73f8af))

- **deployment**: Title the guide after both of its subjects
  ([#107](https://github.com/lulivi/pyball/pull/107),
  [`5ef3c51`](https://github.com/lulivi/pyball/commit/5ef3c51b230ddc9cebc7d405659274daef73f8af))

### Features

- **release**: Publish Linux tarballs of the core and the bundled plugins
  ([#107](https://github.com/lulivi/pyball/pull/107),
  [`5ef3c51`](https://github.com/lulivi/pyball/commit/5ef3c51b230ddc9cebc7d405659274daef73f8af))


## v17.5.0 (2026-12-06)

### Features

- **core**: Choose the address the server listens on
  ([#100](https://github.com/lulivi/pyball/pull/100),
  [`7c494be`](https://github.com/lulivi/pyball/commit/7c494be05a82f87b3d913f6d5a735aea036ee3d1))


## v17.4.0 (2026-12-06)

### Bug Fixes

- **manage**: Import a meetup saved before capacities existed
  ([#96](https://github.com/lulivi/pyball/pull/96),
  [`682993c`](https://github.com/lulivi/pyball/commit/682993cc73127a699f1ac74309609974ebca8522))

- **manage**: Import older meetups and show a diff of the imported settings
  ([#96](https://github.com/lulivi/pyball/pull/96),
  [`682993c`](https://github.com/lulivi/pyball/commit/682993cc73127a699f1ac74309609974ebca8522))

### Features

- **manage**: Show the current value beside each imported setting
  ([#96](https://github.com/lulivi/pyball/pull/96),
  [`682993c`](https://github.com/lulivi/pyball/commit/682993cc73127a699f1ac74309609974ebca8522))


## v17.3.0 (2026-12-06)

### Bug Fixes

- **manage**: Keep tokens in a plugin's subtables out of the settings
  ([#95](https://github.com/lulivi/pyball/pull/95),
  [`4c84c30`](https://github.com/lulivi/pyball/commit/4c84c30e583d55334a1f2743f1d4793f029b5248))

- **manage**: Precache the settings module for offline use
  ([#95](https://github.com/lulivi/pyball/pull/95),
  [`4c84c30`](https://github.com/lulivi/pyball/commit/4c84c30e583d55334a1f2743f1d4793f029b5248))

- **manage**: Show the value a pinned key runs with, and keep comments
  ([#95](https://github.com/lulivi/pyball/pull/95),
  [`4c84c30`](https://github.com/lulivi/pyball/commit/4c84c30e583d55334a1f2743f1d4793f029b5248))

- **manage**: Size the theme color picker ([#95](https://github.com/lulivi/pyball/pull/95),
  [`4c84c30`](https://github.com/lulivi/pyball/commit/4c84c30e583d55334a1f2743f1d4793f029b5248))

### Code Style

- **manage**: Fold the settings and the export into two sections
  ([#95](https://github.com/lulivi/pyball/pull/95),
  [`4c84c30`](https://github.com/lulivi/pyball/commit/4c84c30e583d55334a1f2743f1d4793f029b5248))

- **manage**: Start the Settings tab with both sections folded
  ([#95](https://github.com/lulivi/pyball/pull/95),
  [`4c84c30`](https://github.com/lulivi/pyball/commit/4c84c30e583d55334a1f2743f1d4793f029b5248))

### Documentation

- **manage**: Document editing the configuration ([#95](https://github.com/lulivi/pyball/pull/95),
  [`4c84c30`](https://github.com/lulivi/pyball/commit/4c84c30e583d55334a1f2743f1d4793f029b5248))

### Features

- **core**: Define the editable settings once ([#95](https://github.com/lulivi/pyball/pull/95),
  [`4c84c30`](https://github.com/lulivi/pyball/commit/4c84c30e583d55334a1f2743f1d4793f029b5248))

- **manage**: A Settings tab to edit the configuration
  ([#95](https://github.com/lulivi/pyball/pull/95),
  [`4c84c30`](https://github.com/lulivi/pyball/commit/4c84c30e583d55334a1f2743f1d4793f029b5248))

- **manage**: Apply the editable settings of an imported zip
  ([#95](https://github.com/lulivi/pyball/pull/95),
  [`4c84c30`](https://github.com/lulivi/pyball/commit/4c84c30e583d55334a1f2743f1d4793f029b5248))

- **manage**: Edit the configuration from /manage ([#95](https://github.com/lulivi/pyball/pull/95),
  [`4c84c30`](https://github.com/lulivi/pyball/commit/4c84c30e583d55334a1f2743f1d4793f029b5248))

- **manage**: Read and save the configuration over the page API
  ([#95](https://github.com/lulivi/pyball/pull/95),
  [`4c84c30`](https://github.com/lulivi/pyball/commit/4c84c30e583d55334a1f2743f1d4793f029b5248))

- **web**: Paint the browser bar with the club's theme color
  ([#95](https://github.com/lulivi/pyball/pull/95),
  [`4c84c30`](https://github.com/lulivi/pyball/commit/4c84c30e583d55334a1f2743f1d4793f029b5248))

### Refactoring

- **core**: Drop the theme_color key ([#95](https://github.com/lulivi/pyball/pull/95),
  [`4c84c30`](https://github.com/lulivi/pyball/commit/4c84c30e583d55334a1f2743f1d4793f029b5248))

### Testing

- **contract**: Cover saving and importing a configuration
  ([#95](https://github.com/lulivi/pyball/pull/95),
  [`4c84c30`](https://github.com/lulivi/pyball/commit/4c84c30e583d55334a1f2743f1d4793f029b5248))


## v17.2.0 (2026-12-05)

### Features

- **core**: Reload configuration in-process ([#94](https://github.com/lulivi/pyball/pull/94),
  [`c8a8bad`](https://github.com/lulivi/pyball/commit/c8a8bad8fa59317440ebde56849d0103dcbd01a6))


## v17.1.0 (2026-12-05)

### Code Style

- **manage**: Fit four tabs on a narrow screen ([#93](https://github.com/lulivi/pyball/pull/93),
  [`e7f74a7`](https://github.com/lulivi/pyball/commit/e7f74a7768c6d60b31698475ae5f4b730ba8de69))

- **manage**: Show the export with secrets in red ([#93](https://github.com/lulivi/pyball/pull/93),
  [`e7f74a7`](https://github.com/lulivi/pyball/commit/e7f74a7768c6d60b31698475ae5f4b730ba8de69))

- **manage**: Space and mute the Data tab ([#93](https://github.com/lulivi/pyball/pull/93),
  [`e7f74a7`](https://github.com/lulivi/pyball/commit/e7f74a7768c6d60b31698475ae5f4b730ba8de69))

### Continuous Integration

- **docker**: Cache the Rust dependencies of the core stage
  ([#92](https://github.com/lulivi/pyball/pull/92),
  [`b256d3d`](https://github.com/lulivi/pyball/commit/b256d3da1e6d5a1e2bdfc6a0b84dd2ccdd625dd4))

### Documentation

- **manage**: Document the export and import of data/
  ([#93](https://github.com/lulivi/pyball/pull/93),
  [`e7f74a7`](https://github.com/lulivi/pyball/commit/e7f74a7768c6d60b31698475ae5f4b730ba8de69))

### Features

- **core**: Zip export and import of data/ in an archive module
  ([#93](https://github.com/lulivi/pyball/pull/93),
  [`e7f74a7`](https://github.com/lulivi/pyball/commit/e7f74a7768c6d60b31698475ae5f4b730ba8de69))

- **manage**: A Data tab to export and import from /manage
  ([#93](https://github.com/lulivi/pyball/pull/93),
  [`e7f74a7`](https://github.com/lulivi/pyball/commit/e7f74a7768c6d60b31698475ae5f4b730ba8de69))

- **manage**: Export and import routes for the data directory
  ([#93](https://github.com/lulivi/pyball/pull/93),
  [`e7f74a7`](https://github.com/lulivi/pyball/commit/e7f74a7768c6d60b31698475ae5f4b730ba8de69))

- **manage**: Export and import the data directory ([#93](https://github.com/lulivi/pyball/pull/93),
  [`e7f74a7`](https://github.com/lulivi/pyball/commit/e7f74a7768c6d60b31698475ae5f4b730ba8de69))

- **manage**: Note the keys the export without secrets leaves out
  ([#93](https://github.com/lulivi/pyball/pull/93),
  [`e7f74a7`](https://github.com/lulivi/pyball/commit/e7f74a7768c6d60b31698475ae5f4b730ba8de69))


## v17.0.0 (2026-12-05)

### Bug Fixes

- **telegram**: Do not log an edit that changes nothing
  ([#91](https://github.com/lulivi/pyball/pull/91),
  [`562c6f6`](https://github.com/lulivi/pyball/commit/562c6f611d91b398abf8bdf2567a23fb1f88e399))

### Build System

- **docker**: Install fontconfig so the core finds the fonts
  ([#91](https://github.com/lulivi/pyball/pull/91),
  [`562c6f6`](https://github.com/lulivi/pyball/commit/562c6f611d91b398abf8bdf2567a23fb1f88e399))

### Refactoring

- **telegram**: Add the admin commands and run the bot
  ([#91](https://github.com/lulivi/pyball/pull/91),
  [`562c6f6`](https://github.com/lulivi/pyball/commit/562c6f611d91b398abf8bdf2567a23fb1f88e399))

- **telegram**: Add the Bot API client and a stand-in Bot API for tests
  ([#91](https://github.com/lulivi/pyball/pull/91),
  [`562c6f6`](https://github.com/lulivi/pyball/commit/562c6f611d91b398abf8bdf2567a23fb1f88e399))

- **telegram**: Add the plugin API calls, dates and callup formatters
  ([#91](https://github.com/lulivi/pyball/pull/91),
  [`562c6f6`](https://github.com/lulivi/pyball/commit/562c6f611d91b398abf8bdf2567a23fb1f88e399))

- **telegram**: Keep the callups in step with events and handle the buttons
  ([#91](https://github.com/lulivi/pyball/pull/91),
  [`562c6f6`](https://github.com/lulivi/pyball/commit/562c6f611d91b398abf8bdf2567a23fb1f88e399))

- **telegram**: Rewrite the telegram plugin in Rust
  ([#91](https://github.com/lulivi/pyball/pull/91),
  [`562c6f6`](https://github.com/lulivi/pyball/commit/562c6f611d91b398abf8bdf2567a23fb1f88e399))

- **telegram**: Ship the Rust plugin and drop Python from the image
  ([#91](https://github.com/lulivi/pyball/pull/91),
  [`562c6f6`](https://github.com/lulivi/pyball/commit/562c6f611d91b398abf8bdf2567a23fb1f88e399))

- **telegram**: Start the Rust rewrite with config, state, name sort and player match
  ([#91](https://github.com/lulivi/pyball/pull/91),
  [`562c6f6`](https://github.com/lulivi/pyball/commit/562c6f611d91b398abf8bdf2567a23fb1f88e399))


## v16.1.0 (2026-12-05)

### Chores

- **docker**: Add the license header to the entrypoint
  ([#89](https://github.com/lulivi/pyball/pull/89),
  [`b0cd081`](https://github.com/lulivi/pyball/commit/b0cd0813b75a49e23f1241346fad802edeef3577))

### Continuous Integration

- **docker**: Run the image smoke test from a script and a make target
  ([#89](https://github.com/lulivi/pyball/pull/89),
  [`b0cd081`](https://github.com/lulivi/pyball/commit/b0cd0813b75a49e23f1241346fad802edeef3577))

### Documentation

- **agents**: Run make check before pushing a pull request
  ([#89](https://github.com/lulivi/pyball/pull/89),
  [`b0cd081`](https://github.com/lulivi/pyball/commit/b0cd0813b75a49e23f1241346fad802edeef3577))

### Features

- **docker**: Entrypoint that seeds config and fixes volume ownership
  ([#89](https://github.com/lulivi/pyball/pull/89),
  [`b0cd081`](https://github.com/lulivi/pyball/commit/b0cd0813b75a49e23f1241346fad802edeef3577))


## v16.0.0 (2026-12-05)

### Bug Fixes

- **core**: Harden public deployments ([#88](https://github.com/lulivi/pyball/pull/88),
  [`6912119`](https://github.com/lulivi/pyball/commit/69121193e7e63688406f951d07b87ce7f33ab607))

- **core**: Mark the page cookies Secure when base_url is https
  ([#88](https://github.com/lulivi/pyball/pull/88),
  [`6912119`](https://github.com/lulivi/pyball/commit/69121193e7e63688406f951d07b87ce7f33ab607))

- **core**: Refuse to start behind https with an empty page token
  ([#88](https://github.com/lulivi/pyball/pull/88),
  [`6912119`](https://github.com/lulivi/pyball/commit/69121193e7e63688406f951d07b87ce7f33ab607))

### Continuous Integration

- Smoke-test the Docker image before merging ([#80](https://github.com/lulivi/pyball/pull/80),
  [`3240722`](https://github.com/lulivi/pyball/commit/3240722e30fcbfc3684107a11dfc20145663cf71))


## v15.2.0 (2026-12-04)

### Bug Fixes

- **teams**: Keep the strongest players apart and count goalkeepers' strength
  ([#79](https://github.com/lulivi/pyball/pull/79),
  [`42d7ab5`](https://github.com/lulivi/pyball/commit/42d7ab546a4ee82db996c25e06b983efa08e18e1))

### Features

- **players**: Rate players with a skill level that counts in team balance
  ([#79](https://github.com/lulivi/pyball/pull/79),
  [`42d7ab5`](https://github.com/lulivi/pyball/commit/42d7ab546a4ee82db996c25e06b983efa08e18e1))

- **teams**: Blend season and all-time stats and weigh wins less
  ([#79](https://github.com/lulivi/pyball/pull/79),
  [`42d7ab5`](https://github.com/lulivi/pyball/commit/42d7ab546a4ee82db996c25e06b983efa08e18e1))

- **teams**: Keep the best players apart and let clubs rate players from 1 to 5
  ([#79](https://github.com/lulivi/pyball/pull/79),
  [`42d7ab5`](https://github.com/lulivi/pyball/commit/42d7ab546a4ee82db996c25e06b983efa08e18e1))


## v15.1.1 (2026-12-04)

### Bug Fixes

- **docker**: Copy the core's message tables into the image build
  ([#77](https://github.com/lulivi/pyball/pull/77),
  [`7b3d7b3`](https://github.com/lulivi/pyball/commit/7b3d7b3df65b1c7b5b9a0d263d17ded6ecd06beb))


## v15.1.0 (2026-12-04)

### Documentation

- Describe the club's message tables and translated team colors
  ([#76](https://github.com/lulivi/pyball/pull/76),
  [`53457c0`](https://github.com/lulivi/pyball/commit/53457c04cbbca6332703174d6830555719397d5c))

### Features

- Let a club override message tables and translate team colors
  ([#76](https://github.com/lulivi/pyball/pull/76),
  [`53457c0`](https://github.com/lulivi/pyball/commit/53457c04cbbca6332703174d6830555719397d5c))

- **core**: Read the club's message tables and translate team colors
  ([#76](https://github.com/lulivi/pyball/pull/76),
  [`53457c0`](https://github.com/lulivi/pyball/commit/53457c04cbbca6332703174d6830555719397d5c))

- **plugins**: Read the club's message tables in activity and siesta
  ([#76](https://github.com/lulivi/pyball/pull/76),
  [`53457c0`](https://github.com/lulivi/pyball/commit/53457c04cbbca6332703174d6830555719397d5c))

- **telegram**: Read the club's message tables and translate team colors
  ([#76](https://github.com/lulivi/pyball/pull/76),
  [`53457c0`](https://github.com/lulivi/pyball/commit/53457c04cbbca6332703174d6830555719397d5c))

- **web**: Serve the club's page message tables over the built-in ones
  ([#76](https://github.com/lulivi/pyball/pull/76),
  [`53457c0`](https://github.com/lulivi/pyball/commit/53457c04cbbca6332703174d6830555719397d5c))


## v15.0.0 (2026-12-04)

### Continuous Integration

- Re-trigger the workflow ([#75](https://github.com/lulivi/pyball/pull/75),
  [`c78102d`](https://github.com/lulivi/pyball/commit/c78102d49f6a516317691ffc44fcf61d7c84d46c))

### Features

- Add an empty es_ES table to every consumer ([#75](https://github.com/lulivi/pyball/pull/75),
  [`c78102d`](https://github.com/lulivi/pyball/commit/c78102d49f6a516317691ffc44fcf61d7c84d46c))

- Follow the club's locale and use English names ([#75](https://github.com/lulivi/pyball/pull/75),
  [`c78102d`](https://github.com/lulivi/pyball/commit/c78102d49f6a516317691ffc44fcf61d7c84d46c))

- **core**: English color names, algorithm name and operator messages
  ([#75](https://github.com/lulivi/pyball/pull/75),
  [`c78102d`](https://github.com/lulivi/pyball/commit/c78102d49f6a516317691ffc44fcf61d7c84d46c))

- **core**: Write the match summary and the manifests in the club's locale
  ([#75](https://github.com/lulivi/pyball/pull/75),
  [`c78102d`](https://github.com/lulivi/pyball/commit/c78102d49f6a516317691ffc44fcf61d7c84d46c))

- **siesta,activity**: Write the messages in the club's locale
  ([#75](https://github.com/lulivi/pyball/pull/75),
  [`c78102d`](https://github.com/lulivi/pyball/commit/c78102d49f6a516317691ffc44fcf61d7c84d46c))

- **telegram**: Write the messages in the club's locale
  ([#75](https://github.com/lulivi/pyball/pull/75),
  [`c78102d`](https://github.com/lulivi/pyball/commit/c78102d49f6a516317691ffc44fcf61d7c84d46c))

- **web**: Follow the club's locale in /manage ([#75](https://github.com/lulivi/pyball/pull/75),
  [`c78102d`](https://github.com/lulivi/pyball/commit/c78102d49f6a516317691ffc44fcf61d7c84d46c))

- **web**: Follow the club's locale in /match ([#75](https://github.com/lulivi/pyball/pull/75),
  [`c78102d`](https://github.com/lulivi/pyball/commit/c78102d49f6a516317691ffc44fcf61d7c84d46c))

- **web**: Load the pages' messages from web/lang by the club's locale
  ([#75](https://github.com/lulivi/pyball/pull/75),
  [`c78102d`](https://github.com/lulivi/pyball/commit/c78102d49f6a516317691ffc44fcf61d7c84d46c))

### Refactoring

- **core**: Read the stats image's labels from lang/
  ([#75](https://github.com/lulivi/pyball/pull/75),
  [`c78102d`](https://github.com/lulivi/pyball/commit/c78102d49f6a516317691ffc44fcf61d7c84d46c))


## v14.0.0 (2026-12-03)

### Documentation

- Describe the page API's web/openapi.json ([#71](https://github.com/lulivi/pyball/pull/71),
  [`5578945`](https://github.com/lulivi/pyball/commit/5578945b8cdf38c184701aa376d5a9a8e2ecf416))

### Features

- **api**: Answer errors with a code and params instead of prose
  ([#73](https://github.com/lulivi/pyball/pull/73),
  [`405bdd6`](https://github.com/lulivi/pyball/commit/405bdd6a9dbb1db81b27c5d062cf23683c48ab3f))

- **clients**: Expose the code and params of a refusal
  ([#73](https://github.com/lulivi/pyball/pull/73),
  [`405bdd6`](https://github.com/lulivi/pyball/commit/405bdd6a9dbb1db81b27c5d062cf23683c48ab3f))

- **web**: Word the error codes in English for every club
  ([#73](https://github.com/lulivi/pyball/pull/73),
  [`405bdd6`](https://github.com/lulivi/pyball/commit/405bdd6a9dbb1db81b27c5d062cf23683c48ab3f))

- **web**: Word the error codes in Spanish ([#73](https://github.com/lulivi/pyball/pull/73),
  [`405bdd6`](https://github.com/lulivi/pyball/commit/405bdd6a9dbb1db81b27c5d062cf23683c48ab3f))

### Testing

- **contract**: Check page-API replies against web/openapi.json
  ([#71](https://github.com/lulivi/pyball/pull/71),
  [`5578945`](https://github.com/lulivi/pyball/commit/5578945b8cdf38c184701aa376d5a9a8e2ecf416))

- **contract**: Drop a useless conversion ([#73](https://github.com/lulivi/pyball/pull/73),
  [`405bdd6`](https://github.com/lulivi/pyball/commit/405bdd6a9dbb1db81b27c5d062cf23683c48ab3f))


## v13.0.0 (2026-12-03)

### Bug Fixes

- **core**: Page API error details all in English ([#70](https://github.com/lulivi/pyball/pull/70),
  [`f50716d`](https://github.com/lulivi/pyball/commit/f50716d26ac377e389c26203997dd14bbf80bf26))

### Documentation

- **core**: Name the player PATCH route in the players module
  ([#70](https://github.com/lulivi/pyball/pull/70),
  [`f50716d`](https://github.com/lulivi/pyball/commit/f50716d26ac377e389c26203997dd14bbf80bf26))

### Features

- REST-style routes for the page API ([#70](https://github.com/lulivi/pyball/pull/70),
  [`f50716d`](https://github.com/lulivi/pyball/commit/f50716d26ac377e389c26203997dd14bbf80bf26))

- **matches**: REST routes for the matches page API
  ([#70](https://github.com/lulivi/pyball/pull/70),
  [`f50716d`](https://github.com/lulivi/pyball/commit/f50716d26ac377e389c26203997dd14bbf80bf26))

- **meetups**: REST routes for the meetups page API
  ([#70](https://github.com/lulivi/pyball/pull/70),
  [`f50716d`](https://github.com/lulivi/pyball/commit/f50716d26ac377e389c26203997dd14bbf80bf26))

- **players**: Edit a player with PATCH /api/players/{id}
  ([#70](https://github.com/lulivi/pyball/pull/70),
  [`f50716d`](https://github.com/lulivi/pyball/commit/f50716d26ac377e389c26203997dd14bbf80bf26))

- **teams**: REST routes for a meetup's teams in the page API
  ([#70](https://github.com/lulivi/pyball/pull/70),
  [`f50716d`](https://github.com/lulivi/pyball/commit/f50716d26ac377e389c26203997dd14bbf80bf26))


## v12.0.1 (2026-12-03)

### Bug Fixes

- **match**: Escape player and team names in the players tab and pickers
  ([#69](https://github.com/lulivi/pyball/pull/69),
  [`ea3e1e8`](https://github.com/lulivi/pyball/commit/ea3e1e843ee8d8affed4479ef406e5298794bb8e))

### Build System

- **web**: Report test coverage of web/js ([#68](https://github.com/lulivi/pyball/pull/68),
  [`e231681`](https://github.com/lulivi/pyball/commit/e231681d66fb9b7173f477972c21cae3cc7263e0))

### Documentation

- Say how to run the web tests and where new ones go
  ([#68](https://github.com/lulivi/pyball/pull/68),
  [`e231681`](https://github.com/lulivi/pyball/commit/e231681d66fb9b7173f477972c21cae3cc7263e0))

- Say where tests of the modules only page flows reach go
  ([#68](https://github.com/lulivi/pyball/pull/68),
  [`e231681`](https://github.com/lulivi/pyball/commit/e231681d66fb9b7173f477972c21cae3cc7263e0))

### Testing

- **web**: Cover the /manage and /match view builders
  ([#68](https://github.com/lulivi/pyball/pull/68),
  [`e231681`](https://github.com/lulivi/pyball/commit/e231681d66fb9b7173f477972c21cae3cc7263e0))

- **web**: Cover the API client, store, match state and timer
  ([#68](https://github.com/lulivi/pyball/pull/68),
  [`e231681`](https://github.com/lulivi/pyball/commit/e231681d66fb9b7173f477972c21cae3cc7263e0))

- **web**: Cover web/js with Vitest ([#68](https://github.com/lulivi/pyball/pull/68),
  [`e231681`](https://github.com/lulivi/pyball/commit/e231681d66fb9b7173f477972c21cae3cc7263e0))

- **web**: Drop a no-op click from the roster edit flow
  ([#68](https://github.com/lulivi/pyball/pull/68),
  [`e231681`](https://github.com/lulivi/pyball/commit/e231681d66fb9b7173f477972c21cae3cc7263e0))

- **web**: Run the /manage flows over jsdom with a stubbed API
  ([#68](https://github.com/lulivi/pyball/pull/68),
  [`e231681`](https://github.com/lulivi/pyball/commit/e231681d66fb9b7173f477972c21cae3cc7263e0))

- **web**: Run the /match flows over jsdom with fake clocks
  ([#68](https://github.com/lulivi/pyball/pull/68),
  [`e231681`](https://github.com/lulivi/pyball/commit/e231681d66fb9b7173f477972c21cae3cc7263e0))


## v12.0.0 (2026-12-02)

### Features

- Siesta opens the next meetup through the core; weekdays as 1–7
  ([#66](https://github.com/lulivi/pyball/pull/66),
  [`726a601`](https://github.com/lulivi/pyball/commit/726a60151e7def0d54c0f55626548009e6f46dcd))

- **api**: Create the next meetup with POST /api/v1/meetups/next
  ([#66](https://github.com/lulivi/pyball/pull/66),
  [`726a601`](https://github.com/lulivi/pyball/commit/726a60151e7def0d54c0f55626548009e6f46dcd))

- **core**: Give default_week_day as a number, 1 (Monday) to 7 (Sunday)
  ([#66](https://github.com/lulivi/pyball/pull/66),
  [`726a601`](https://github.com/lulivi/pyball/commit/726a60151e7def0d54c0f55626548009e6f46dcd))

- **siesta**: Draw only when weekday and time are set, weekday as 1 (Monday) to 7 (Sunday)
  ([#66](https://github.com/lulivi/pyball/pull/66),
  [`726a601`](https://github.com/lulivi/pyball/commit/726a60151e7def0d54c0f55626548009e6f46dcd))

- **siesta**: Open the next meetup through the core with open_next_meetup
  ([#66](https://github.com/lulivi/pyball/pull/66),
  [`726a601`](https://github.com/lulivi/pyball/commit/726a60151e7def0d54c0f55626548009e6f46dcd))


## v11.1.0 (2026-12-02)

### Features

- **core**: Serve the club's date settings to the pages
  ([#64](https://github.com/lulivi/pyball/pull/64),
  [`580e375`](https://github.com/lulivi/pyball/commit/580e375ad28ca05a803baaab2f2e618bd0334ca6))

- **web**: Write /manage and /match dates with display_date_format
  ([#64](https://github.com/lulivi/pyball/pull/64),
  [`580e375`](https://github.com/lulivi/pyball/commit/580e375ad28ca05a803baaab2f2e618bd0334ca6))

### Testing

- **web**: Add a Vitest harness over jsdom ([#64](https://github.com/lulivi/pyball/pull/64),
  [`580e375`](https://github.com/lulivi/pyball/commit/580e375ad28ca05a803baaab2f2e618bd0334ca6))


## v11.0.0 (2026-12-02)

### Build System

- Drop the Makefile aliases ([#60](https://github.com/lulivi/pyball/pull/60),
  [`7e66cab`](https://github.com/lulivi/pyball/commit/7e66cab6ea69e30e654af6ccb29c8e1d6bbd6f2a))

- Drop the Python core's pylintrc and FastAPI wording
  ([#60](https://github.com/lulivi/pyball/pull/60),
  [`7e66cab`](https://github.com/lulivi/pyball/commit/7e66cab6ea69e30e654af6ccb29c8e1d6bbd6f2a))

- Name the validation error schemas after the core's
  ([#60](https://github.com/lulivi/pyball/pull/60),
  [`7e66cab`](https://github.com/lulivi/pyball/commit/7e66cab6ea69e30e654af6ccb29c8e1d6bbd6f2a))

- Remove the Python core ([#60](https://github.com/lulivi/pyball/pull/60),
  [`7e66cab`](https://github.com/lulivi/pyball/commit/7e66cab6ea69e30e654af6ccb29c8e1d6bbd6f2a))

- **core**: Move the bootstrap templates to core/templates
  ([#60](https://github.com/lulivi/pyball/pull/60),
  [`7e66cab`](https://github.com/lulivi/pyball/commit/7e66cab6ea69e30e654af6ccb29c8e1d6bbd6f2a))

- **deploy**: Run the local image on a bootstrapped workspace
  ([#60](https://github.com/lulivi/pyball/pull/60),
  [`7e66cab`](https://github.com/lulivi/pyball/commit/7e66cab6ea69e30e654af6ccb29c8e1d6bbd6f2a))

### Continuous Integration

- Pin semantic-release to the major uv.lock had ([#60](https://github.com/lulivi/pyball/pull/60),
  [`7e66cab`](https://github.com/lulivi/pyball/commit/7e66cab6ea69e30e654af6ccb29c8e1d6bbd6f2a))

### Documentation

- Document every Rust item and lint missing docs ([#61](https://github.com/lulivi/pyball/pull/61),
  [`0e4707a`](https://github.com/lulivi/pyball/commit/0e4707a16c3cd607868b0df295dda28a703a481a))

- Drop the last Python core mentions and wrap long lines
  ([#60](https://github.com/lulivi/pyball/pull/60),
  [`7e66cab`](https://github.com/lulivi/pyball/commit/7e66cab6ea69e30e654af6ccb29c8e1d6bbd6f2a))

- Require a doc comment on every Rust item ([#61](https://github.com/lulivi/pyball/pull/61),
  [`0e4707a`](https://github.com/lulivi/pyball/commit/0e4707a16c3cd607868b0df295dda28a703a481a))

- **activity**: Document every item and lint missing docs
  ([#61](https://github.com/lulivi/pyball/pull/61),
  [`0e4707a`](https://github.com/lulivi/pyball/commit/0e4707a16c3cd607868b0df295dda28a703a481a))

- **client**: Document every item and lint missing docs
  ([#61](https://github.com/lulivi/pyball/pull/61),
  [`0e4707a`](https://github.com/lulivi/pyball/commit/0e4707a16c3cd607868b0df295dda28a703a481a))

- **contract**: Document every item and lint missing docs
  ([#61](https://github.com/lulivi/pyball/pull/61),
  [`0e4707a`](https://github.com/lulivi/pyball/commit/0e4707a16c3cd607868b0df295dda28a703a481a))

- **contract**: Give Core's base URL with its /api/v1 path
  ([#61](https://github.com/lulivi/pyball/pull/61),
  [`0e4707a`](https://github.com/lulivi/pyball/commit/0e4707a16c3cd607868b0df295dda28a703a481a))

- **core**: Correct doc comments that misdescribed their items
  ([#61](https://github.com/lulivi/pyball/pull/61),
  [`0e4707a`](https://github.com/lulivi/pyball/commit/0e4707a16c3cd607868b0df295dda28a703a481a))

- **core**: Document every item and lint missing docs
  ([#61](https://github.com/lulivi/pyball/pull/61),
  [`0e4707a`](https://github.com/lulivi/pyball/commit/0e4707a16c3cd607868b0df295dda28a703a481a))

- **siesta**: Document every item and lint missing docs
  ([#61](https://github.com/lulivi/pyball/pull/61),
  [`0e4707a`](https://github.com/lulivi/pyball/commit/0e4707a16c3cd607868b0df295dda28a703a481a))

### Features

- Report teams, substitute search and meetup changes in the activity feed
  ([#62](https://github.com/lulivi/pyball/pull/62),
  [`dfd08a5`](https://github.com/lulivi/pyball/commit/dfd08a5b0c2845a40d0c331805394502568bbfb2))

- **activity**: Post teams, substitute search and meetup changes
  ([#62](https://github.com/lulivi/pyball/pull/62),
  [`dfd08a5`](https://github.com/lulivi/pyball/commit/dfd08a5b0c2845a40d0c331805394502568bbfb2))

- **core**: Emit a specific event for each meetup change
  ([#62](https://github.com/lulivi/pyball/pull/62),
  [`dfd08a5`](https://github.com/lulivi/pyball/commit/dfd08a5b0c2845a40d0c331805394502568bbfb2))

### Testing

- **contract**: Drop the per-area features ([#60](https://github.com/lulivi/pyball/pull/60),
  [`7e66cab`](https://github.com/lulivi/pyball/commit/7e66cab6ea69e30e654af6ccb29c8e1d6bbd6f2a))


## v10.3.0 (2026-12-02)

### Build System

- **core**: Drop the logs/ folder from the workspace
  ([#58](https://github.com/lulivi/pyball/pull/58),
  [`e8e4638`](https://github.com/lulivi/pyball/commit/e8e4638089b5bb7ef2910743d05430ea9a359c93))

- **core**: Serve the pages and web/ from the Rust core
  ([#58](https://github.com/lulivi/pyball/pull/58),
  [`e8e4638`](https://github.com/lulivi/pyball/commit/e8e4638089b5bb7ef2910743d05430ea9a359c93))

### Features

- **core**: Switch the image to the Rust core ([#58](https://github.com/lulivi/pyball/pull/58),
  [`e8e4638`](https://github.com/lulivi/pyball/commit/e8e4638089b5bb7ef2910743d05430ea9a359c93))

### Refactoring

- **web**: Move the frontend to web/ at the repository root
  ([#58](https://github.com/lulivi/pyball/pull/58),
  [`e8e4638`](https://github.com/lulivi/pyball/commit/e8e4638089b5bb7ef2910743d05430ea9a359c93))


## v10.2.0 (2026-12-01)

### Build System

- **core**: Host plugins and send alerts from the Rust core
  ([#56](https://github.com/lulivi/pyball/pull/56),
  [`d16c473`](https://github.com/lulivi/pyball/commit/d16c473143d3ce075b1931a8583ebfb1aaee104a))

- **core**: Host the declared plugins in the Rust core
  ([#56](https://github.com/lulivi/pyball/pull/56),
  [`d16c473`](https://github.com/lulivi/pyball/commit/d16c473143d3ce075b1931a8583ebfb1aaee104a))

- **core**: Send alerts from the Rust core ([#56](https://github.com/lulivi/pyball/pull/56),
  [`d16c473`](https://github.com/lulivi/pyball/commit/d16c473143d3ce075b1931a8583ebfb1aaee104a))

### Features

- **alerts**: Send alerts to a configurable Bot API URL
  ([#56](https://github.com/lulivi/pyball/pull/56),
  [`d16c473`](https://github.com/lulivi/pyball/commit/d16c473143d3ce075b1931a8583ebfb1aaee104a))

- **plugins**: Say how a plugin ended and its last output in the crash alert
  ([#56](https://github.com/lulivi/pyball/pull/56),
  [`d16c473`](https://github.com/lulivi/pyball/commit/d16c473143d3ce075b1931a8583ebfb1aaee104a))

### Testing

- **contract**: Add the plugins and alerts areas ([#56](https://github.com/lulivi/pyball/pull/56),
  [`d16c473`](https://github.com/lulivi/pyball/commit/d16c473143d3ce075b1931a8583ebfb1aaee104a))


## v10.1.0 (2026-12-01)

### Bug Fixes

- **stats**: Render a past meetup's stats image as of that meetup
  ([#55](https://github.com/lulivi/pyball/pull/55),
  [`c1da467`](https://github.com/lulivi/pyball/commit/c1da46715a85791817aa3818e042bddbd8a7d3a2))

### Build System

- **core**: Count the stats and serve GET /api/v1/stats
  ([#55](https://github.com/lulivi/pyball/pull/55),
  [`c1da467`](https://github.com/lulivi/pyball/commit/c1da46715a85791817aa3818e042bddbd8a7d3a2))

- **core**: Draw the stats image and serve it from the Rust core
  ([#55](https://github.com/lulivi/pyball/pull/55),
  [`c1da467`](https://github.com/lulivi/pyball/commit/c1da46715a85791817aa3818e042bddbd8a7d3a2))

- **core**: Place the stats table's columns where the current image has them
  ([#55](https://github.com/lulivi/pyball/pull/55),
  [`c1da467`](https://github.com/lulivi/pyball/commit/c1da46715a85791817aa3818e042bddbd8a7d3a2))

- **core**: Serve the stats and the stats image from the Rust core
  ([#55](https://github.com/lulivi/pyball/pull/55),
  [`c1da467`](https://github.com/lulivi/pyball/commit/c1da46715a85791817aa3818e042bddbd8a7d3a2))

### Documentation

- Define the stats terms in the glossary ([#55](https://github.com/lulivi/pyball/pull/55),
  [`c1da467`](https://github.com/lulivi/pyball/commit/c1da46715a85791817aa3818e042bddbd8a7d3a2))

### Features

- **api**: Serve the stats as JSON on GET /api/v1/stats
  ([#55](https://github.com/lulivi/pyball/pull/55),
  [`c1da467`](https://github.com/lulivi/pyball/commit/c1da46715a85791817aa3818e042bddbd8a7d3a2))

### Testing

- **contract**: Pin the stats and the stats images ([#55](https://github.com/lulivi/pyball/pull/55),
  [`c1da467`](https://github.com/lulivi/pyball/commit/c1da46715a85791817aa3818e042bddbd8a7d3a2))


## v10.0.4 (2026-12-01)

### Bug Fixes

- **match**: Refuse the summary of a meetup closed without a result
  ([#54](https://github.com/lulivi/pyball/pull/54),
  [`9fee118`](https://github.com/lulivi/pyball/commit/9fee118b51ed32b55426e60c9c9c5516677bf6c6))

- **teams**: Start new teams without the round pending between the old ones
  ([#54](https://github.com/lulivi/pyball/pull/54),
  [`9fee118`](https://github.com/lulivi/pyball/commit/9fee118b51ed32b55426e60c9c9c5516677bf6c6))

### Build System

- **core**: Port team building and the triangular rounds
  ([#54](https://github.com/lulivi/pyball/pull/54),
  [`9fee118`](https://github.com/lulivi/pyball/commit/9fee118b51ed32b55426e60c9c9c5516677bf6c6))

- **core**: Serve the matches area from the Rust core
  ([#54](https://github.com/lulivi/pyball/pull/54),
  [`9fee118`](https://github.com/lulivi/pyball/commit/9fee118b51ed32b55426e60c9c9c5516677bf6c6))

- **core**: Serve the teams and matches areas from the Rust core
  ([#54](https://github.com/lulivi/pyball/pull/54),
  [`9fee118`](https://github.com/lulivi/pyball/commit/9fee118b51ed32b55426e60c9c9c5516677bf6c6))

- **core**: Serve the teams area from the Rust core
  ([#54](https://github.com/lulivi/pyball/pull/54),
  [`9fee118`](https://github.com/lulivi/pyball/commit/9fee118b51ed32b55426e60c9c9c5516677bf6c6))

### Refactoring

- **core**: Group modules by contract area ([#54](https://github.com/lulivi/pyball/pull/54),
  [`9fee118`](https://github.com/lulivi/pyball/commit/9fee118b51ed32b55426e60c9c9c5516677bf6c6))

### Testing

- **contract**: Add a teams area for lineups and the teams page API
  ([#54](https://github.com/lulivi/pyball/pull/54),
  [`9fee118`](https://github.com/lulivi/pyball/commit/9fee118b51ed32b55426e60c9c9c5516677bf6c6))

- **contract**: Cover the matches page API ([#54](https://github.com/lulivi/pyball/pull/54),
  [`9fee118`](https://github.com/lulivi/pyball/commit/9fee118b51ed32b55426e60c9c9c5516677bf6c6))


## v10.0.3 (2026-11-30)

### Bug Fixes

- **meetups**: Answer meetup creation with the shape /api/meetup/active has
  ([#53](https://github.com/lulivi/pyball/pull/53),
  [`ef9df0e`](https://github.com/lulivi/pyball/commit/ef9df0eff38b34d2c3e490066501129135e020e6))

- **meetups**: Drop the unreachable 409 of POST /api/meetup/close
  ([#53](https://github.com/lulivi/pyball/pull/53),
  [`ef9df0e`](https://github.com/lulivi/pyball/commit/ef9df0eff38b34d2c3e490066501129135e020e6))

- **meetups**: Name a missing meetup alike when changing its date or location
  ([#53](https://github.com/lulivi/pyball/pull/53),
  [`ef9df0e`](https://github.com/lulivi/pyball/commit/ef9df0eff38b34d2c3e490066501129135e020e6))

- **meetups**: Read a pasted callup's date with the club's date format
  ([#53](https://github.com/lulivi/pyball/pull/53),
  [`ef9df0e`](https://github.com/lulivi/pyball/commit/ef9df0eff38b34d2c3e490066501129135e020e6))

- **meetups**: Refuse a date or location change on a closed meetup with a 409
  ([#53](https://github.com/lulivi/pyball/pull/53),
  [`ef9df0e`](https://github.com/lulivi/pyball/commit/ef9df0eff38b34d2c3e490066501129135e020e6))

- **meetups**: Sort player names ignoring case and accents, not by locale
  ([#53](https://github.com/lulivi/pyball/pull/53),
  [`ef9df0e`](https://github.com/lulivi/pyball/commit/ef9df0eff38b34d2c3e490066501129135e020e6))

### Build System

- **core**: Serve /api/v1/meetups from the Rust core
  ([#53](https://github.com/lulivi/pyball/pull/53),
  [`ef9df0e`](https://github.com/lulivi/pyball/commit/ef9df0eff38b34d2c3e490066501129135e020e6))

- **core**: Serve the meetups area from the Rust core
  ([#53](https://github.com/lulivi/pyball/pull/53),
  [`ef9df0e`](https://github.com/lulivi/pyball/commit/ef9df0eff38b34d2c3e490066501129135e020e6))

- **core**: Serve the meetups page API from the Rust core
  ([#53](https://github.com/lulivi/pyball/pull/53),
  [`ef9df0e`](https://github.com/lulivi/pyball/commit/ef9df0eff38b34d2c3e490066501129135e020e6))

### Documentation

- **glossary**: Define active meetup and signup ([#53](https://github.com/lulivi/pyball/pull/53),
  [`ef9df0e`](https://github.com/lulivi/pyball/commit/ef9df0eff38b34d2c3e490066501129135e020e6))

### Testing

- **contract**: Cover the meetups page API ([#53](https://github.com/lulivi/pyball/pull/53),
  [`ef9df0e`](https://github.com/lulivi/pyball/commit/ef9df0eff38b34d2c3e490066501129135e020e6))

- **contract**: Run cores under en_US.UTF-8 and check meetup events in meetups
  ([#53](https://github.com/lulivi/pyball/pull/53),
  [`ef9df0e`](https://github.com/lulivi/pyball/commit/ef9df0eff38b34d2c3e490066501129135e020e6))


## v10.0.2 (2026-11-29)

### Bug Fixes

- **players**: Quote names in player errors with fixed double quotes
  ([#51](https://github.com/lulivi/pyball/pull/51),
  [`50a2569`](https://github.com/lulivi/pyball/commit/50a2569a51be2f83542d0112e75f2806d9a37cf4))

### Build System

- **core**: Add the event log and the /api/v1/events stream
  ([#48](https://github.com/lulivi/pyball/pull/48),
  [`6d997e0`](https://github.com/lulivi/pyball/commit/6d997e05882dec053bab7d3b6f92e18b6f3991b8))

- **core**: Add the page token layer for /manage and /match
  ([#48](https://github.com/lulivi/pyball/pull/48),
  [`6d997e0`](https://github.com/lulivi/pyball/commit/6d997e05882dec053bab7d3b6f92e18b6f3991b8))

- **core**: Add the Rust core skeleton, data round-trip and CI
  ([#48](https://github.com/lulivi/pyball/pull/48),
  [`6d997e0`](https://github.com/lulivi/pyball/commit/6d997e05882dec053bab7d3b6f92e18b6f3991b8))

- **core**: Add the Rust core with config loading and --bootstrap
  ([#48](https://github.com/lulivi/pyball/pull/48),
  [`6d997e0`](https://github.com/lulivi/pyball/commit/6d997e05882dec053bab7d3b6f92e18b6f3991b8))

- **core**: Load and save every data/ file, byte-identical to the Python core
  ([#48](https://github.com/lulivi/pyball/pull/48),
  [`6d997e0`](https://github.com/lulivi/pyball/commit/6d997e05882dec053bab7d3b6f92e18b6f3991b8))

- **core**: Port fuzzy player-name matching ([#51](https://github.com/lulivi/pyball/pull/51),
  [`50a2569`](https://github.com/lulivi/pyball/commit/50a2569a51be2f83542d0112e75f2806d9a37cf4))

- **core**: Serve /api/players and /api/v1/players ([#51](https://github.com/lulivi/pyball/pull/51),
  [`50a2569`](https://github.com/lulivi/pyball/commit/50a2569a51be2f83542d0112e75f2806d9a37cf4))

- **core**: Serve /api/v1 settings, openapi.json and bearer scopes
  ([#48](https://github.com/lulivi/pyball/pull/48),
  [`6d997e0`](https://github.com/lulivi/pyball/commit/6d997e05882dec053bab7d3b6f92e18b6f3991b8))

- **core**: Serve openapi.json with its base path, as FastAPI does
  ([#48](https://github.com/lulivi/pyball/pull/48),
  [`6d997e0`](https://github.com/lulivi/pyball/commit/6d997e05882dec053bab7d3b6f92e18b6f3991b8))

- **core**: Serve the players area from the Rust core
  ([#51](https://github.com/lulivi/pyball/pull/51),
  [`50a2569`](https://github.com/lulivi/pyball/commit/50a2569a51be2f83542d0112e75f2806d9a37cf4))

- **core**: Write occurred_at as the Python core does
  ([#48](https://github.com/lulivi/pyball/pull/48),
  [`6d997e0`](https://github.com/lulivi/pyball/commit/6d997e05882dec053bab7d3b6f92e18b6f3991b8))

### Continuous Integration

- Let check fail when the CI image build fails ([#48](https://github.com/lulivi/pyball/pull/48),
  [`6d997e0`](https://github.com/lulivi/pyball/commit/6d997e05882dec053bab7d3b6f92e18b6f3991b8))

- Run the core checks and the contract suite against both cores behind one check job
  ([#48](https://github.com/lulivi/pyball/pull/48),
  [`6d997e0`](https://github.com/lulivi/pyball/commit/6d997e05882dec053bab7d3b6f92e18b6f3991b8))

### Refactoring

- **bootstrap**: Move the workspace templates to pyball/templates/
  ([#48](https://github.com/lulivi/pyball/pull/48),
  [`6d997e0`](https://github.com/lulivi/pyball/commit/6d997e05882dec053bab7d3b6f92e18b6f3991b8))

- **core**: Describe the data formats, not the Python core
  ([#48](https://github.com/lulivi/pyball/pull/48),
  [`6d997e0`](https://github.com/lulivi/pyball/commit/6d997e05882dec053bab7d3b6f92e18b6f3991b8))

- **core**: Type player group and position, and lock players.json updates
  ([#51](https://github.com/lulivi/pyball/pull/51),
  [`50a2569`](https://github.com/lulivi/pyball/commit/50a2569a51be2f83542d0112e75f2806d9a37cf4))

- **persistence**: Write data/ JSON with UTF-8 characters, not \u escapes
  ([#48](https://github.com/lulivi/pyball/pull/48),
  [`6d997e0`](https://github.com/lulivi/pyball/commit/6d997e05882dec053bab7d3b6f92e18b6f3991b8))

### Testing

- **contract**: Add the core area: settings, auth, openapi and the event stream
  ([#48](https://github.com/lulivi/pyball/pull/48),
  [`6d997e0`](https://github.com/lulivi/pyball/commit/6d997e05882dec053bab7d3b6f92e18b6f3991b8))

- **contract**: Assert the error texts /manage shows for players
  ([#51](https://github.com/lulivi/pyball/pull/51),
  [`50a2569`](https://github.com/lulivi/pyball/commit/50a2569a51be2f83542d0112e75f2806d9a37cf4))

- **contract**: Cover the players page API and /api/v1/players
  ([#51](https://github.com/lulivi/pyball/pull/51),
  [`50a2569`](https://github.com/lulivi/pyball/commit/50a2569a51be2f83542d0112e75f2806d9a37cf4))

- **core**: Track the round-trip inputs and round-trip events.jsonl
  ([#48](https://github.com/lulivi/pyball/pull/48),
  [`6d997e0`](https://github.com/lulivi/pyball/commit/6d997e05882dec053bab7d3b6f92e18b6f3991b8))


## v10.0.1 (2026-11-28)

### Bug Fixes

- **api**: Document the error replies of /api/v1 ([#47](https://github.com/lulivi/pyball/pull/47),
  [`c173e8b`](https://github.com/lulivi/pyball/commit/c173e8b7eb03f45a2ff048a9c835acd1636a44e9))

- **api**: Subscribe /events before its 200 and document error replies
  ([#47](https://github.com/lulivi/pyball/pull/47),
  [`c173e8b`](https://github.com/lulivi/pyball/commit/c173e8b7eb03f45a2ff048a9c835acd1636a44e9))

- **api**: Subscribe the event stream before sending its 200
  ([#47](https://github.com/lulivi/pyball/pull/47),
  [`c173e8b`](https://github.com/lulivi/pyball/commit/c173e8b7eb03f45a2ff048a9c835acd1636a44e9))

### Continuous Integration

- Run the contract suite against the Python core ([#46](https://github.com/lulivi/pyball/pull/46),
  [`66150fe`](https://github.com/lulivi/pyball/commit/66150fe8ba0cbfdd4307593e60543054aeca80eb))

### Documentation

- Document the contract suite and the Rust core ADR
  ([#46](https://github.com/lulivi/pyball/pull/46),
  [`66150fe`](https://github.com/lulivi/pyball/commit/66150fe8ba0cbfdd4307593e60543054aeca80eb))

### Testing

- **contract**: Add the black-box contract suite for the core
  ([#46](https://github.com/lulivi/pyball/pull/46),
  [`66150fe`](https://github.com/lulivi/pyball/commit/66150fe8ba0cbfdd4307593e60543054aeca80eb))

- **contract**: Add the black-box contract suite harness and players area
  ([#46](https://github.com/lulivi/pyball/pull/46),
  [`66150fe`](https://github.com/lulivi/pyball/commit/66150fe8ba0cbfdd4307593e60543054aeca80eb))

- **contract**: Cover a lineup's event and a search on a meetup with teams
  ([#46](https://github.com/lulivi/pyball/pull/46),
  [`66150fe`](https://github.com/lulivi/pyball/commit/66150fe8ba0cbfdd4307593e60543054aeca80eb))

- **contract**: Cover the events area ([#46](https://github.com/lulivi/pyball/pull/46),
  [`66150fe`](https://github.com/lulivi/pyball/commit/66150fe8ba0cbfdd4307593e60543054aeca80eb))

- **contract**: Cover the matches and stats areas ([#46](https://github.com/lulivi/pyball/pull/46),
  [`66150fe`](https://github.com/lulivi/pyball/commit/66150fe8ba0cbfdd4307593e60543054aeca80eb))

- **contract**: Cover the meetups area ([#46](https://github.com/lulivi/pyball/pull/46),
  [`66150fe`](https://github.com/lulivi/pyball/commit/66150fe8ba0cbfdd4307593e60543054aeca80eb))

- **contract**: Drop the fixed wait from the no-backlog stream test
  ([#46](https://github.com/lulivi/pyball/pull/46),
  [`66150fe`](https://github.com/lulivi/pyball/commit/66150fe8ba0cbfdd4307593e60543054aeca80eb))

- **contract**: Run the suite in the slim CI image ([#46](https://github.com/lulivi/pyball/pull/46),
  [`66150fe`](https://github.com/lulivi/pyball/commit/66150fe8ba0cbfdd4307593e60543054aeca80eb))


## v10.0.0 (2026-11-28)

### Documentation

- Remove web signup from the documentation ([#43](https://github.com/lulivi/pyball/pull/43),
  [`bc8060a`](https://github.com/lulivi/pyball/commit/bc8060a2a9f697851baf65837e910ce100da5e68))

### Features

- Remove web signup ([#43](https://github.com/lulivi/pyball/pull/43),
  [`bc8060a`](https://github.com/lulivi/pyball/commit/bc8060a2a9f697851baf65837e910ce100da5e68))


## v9.0.1 (2026-11-23)

### Bug Fixes

- **images**: Import pymupdf instead of the deprecated fitz
  ([#31](https://github.com/lulivi/pyball/pull/31),
  [`1148fa3`](https://github.com/lulivi/pyball/commit/1148fa38553e4e09d3719703e53570d2d4c8bf5a))


## v9.0.0 (2026-11-23)

### Chores

- Add the license header to every source file ([#29](https://github.com/lulivi/pyball/pull/29),
  [`3d70ff5`](https://github.com/lulivi/pyball/commit/3d70ff52e45b75b743cc4e9181ca739a42acb2cf))

### Features

- Run Telegram only as the telegram plugin ([#29](https://github.com/lulivi/pyball/pull/29),
  [`3d70ff5`](https://github.com/lulivi/pyball/commit/3d70ff52e45b75b743cc4e9181ca739a42acb2cf))

- Run the Telegram bot as a bundled plugin on the plugin API
  ([#29](https://github.com/lulivi/pyball/pull/29),
  [`3d70ff5`](https://github.com/lulivi/pyball/commit/3d70ff52e45b75b743cc4e9181ca739a42acb2cf))

- **clients**: Add the Python plugin client pyball-client-py
  ([#29](https://github.com/lulivi/pyball/pull/29),
  [`3d70ff5`](https://github.com/lulivi/pyball/commit/3d70ff52e45b75b743cc4e9181ca739a42acb2cf))

- **plugins**: Add the bundled telegram plugin ([#29](https://github.com/lulivi/pyball/pull/29),
  [`3d70ff5`](https://github.com/lulivi/pyball/commit/3d70ff52e45b75b743cc4e9181ca739a42acb2cf))

- **plugins**: Serve team colors, meetup lookup by date, summary, stats and settings
  ([#29](https://github.com/lulivi/pyball/pull/29),
  [`3d70ff5`](https://github.com/lulivi/pyball/commit/3d70ff52e45b75b743cc4e9181ca739a42acb2cf))

### Refactoring

- Move the Rust plugin client to clients/pyball-client-rs
  ([#29](https://github.com/lulivi/pyball/pull/29),
  [`3d70ff5`](https://github.com/lulivi/pyball/commit/3d70ff52e45b75b743cc4e9181ca739a42acb2cf))

- **deploy**: Name the one PyBall image in compose.app.yaml
  ([#29](https://github.com/lulivi/pyball/pull/29),
  [`3d70ff5`](https://github.com/lulivi/pyball/commit/3d70ff52e45b75b743cc4e9181ca739a42acb2cf))

### Testing

- Find source files without git in the license header check
  ([#29](https://github.com/lulivi/pyball/pull/29),
  [`3d70ff5`](https://github.com/lulivi/pyball/commit/3d70ff52e45b75b743cc4e9181ca739a42acb2cf))


## v8.0.0 (2026-11-23)

### Documentation

- **activity**: Say date_format writes names in English, and list crates/ in AGENTS.md
  ([#28](https://github.com/lulivi/pyball/pull/28),
  [`5b880e8`](https://github.com/lulivi/pyball/commit/5b880e8daf0d713ad70733adb7259021a80c2163))

### Features

- Post the activity feed from a bundled plugin and share the Rust plugin client
  ([#28](https://github.com/lulivi/pyball/pull/28),
  [`5b880e8`](https://github.com/lulivi/pyball/commit/5b880e8daf0d713ad70733adb7259021a80c2163))

- **activity**: Post the activity feed from a bundled plugin
  ([#28](https://github.com/lulivi/pyball/pull/28),
  [`5b880e8`](https://github.com/lulivi/pyball/commit/5b880e8daf0d713ad70733adb7259021a80c2163))

- **activity**: Read the Telegram chat from a [pyball.plugins.activity.telegram] table
  ([#28](https://github.com/lulivi/pyball/pull/28),
  [`5b880e8`](https://github.com/lulivi/pyball/commit/5b880e8daf0d713ad70733adb7259021a80c2163))

- **siesta**: Read the Telegram chat from a [pyball.plugins.siesta.telegram] table
  ([#28](https://github.com/lulivi/pyball/pull/28),
  [`5b880e8`](https://github.com/lulivi/pyball/commit/5b880e8daf0d713ad70733adb7259021a80c2163))

- **telegram**: Remove the activity feed from the Telegram notifier
  ([#28](https://github.com/lulivi/pyball/pull/28),
  [`5b880e8`](https://github.com/lulivi/pyball/commit/5b880e8daf0d713ad70733adb7259021a80c2163))

### Refactoring

- **siesta**: Move the plugin API client to a shared pyball-client crate
  ([#28](https://github.com/lulivi/pyball/pull/28),
  [`5b880e8`](https://github.com/lulivi/pyball/commit/5b880e8daf0d713ad70733adb7259021a80c2163))


## v7.3.0 (2026-11-22)

### Documentation

- Point plugins at the committed schema and the contract checks
  ([#27](https://github.com/lulivi/pyball/pull/27),
  [`5c73485`](https://github.com/lulivi/pyball/commit/5c734857450040b500f788ea0cae5aada34bc0ba))

### Features

- **plugins**: Commit the plugin API schema and check siesta against it
  ([#27](https://github.com/lulivi/pyball/pull/27),
  [`5c73485`](https://github.com/lulivi/pyball/commit/5c734857450040b500f788ea0cae5aada34bc0ba))

- **plugins**: Commit the plugin API schema as plugins/openapi.json
  ([#27](https://github.com/lulivi/pyball/pull/27),
  [`5c73485`](https://github.com/lulivi/pyball/commit/5c734857450040b500f788ea0cae5aada34bc0ba))

- **plugins**: Declare the 404 of GET /meetups/active in the contract
  ([#27](https://github.com/lulivi/pyball/pull/27),
  [`5c73485`](https://github.com/lulivi/pyball/commit/5c734857450040b500f788ea0cae5aada34bc0ba))

- **plugins**: Serve /api/v1/events with FastAPI's native server-sent events
  ([#27](https://github.com/lulivi/pyball/pull/27),
  [`5c73485`](https://github.com/lulivi/pyball/commit/5c734857450040b500f788ea0cae5aada34bc0ba))

### Refactoring

- **siesta**: Declare each call's request body in the endpoints! table
  ([#27](https://github.com/lulivi/pyball/pull/27),
  [`5c73485`](https://github.com/lulivi/pyball/commit/5c734857450040b500f788ea0cae5aada34bc0ba))

- **siesta**: Decode each answer as the type its endpoint declares
  ([#27](https://github.com/lulivi/pyball/pull/27),
  [`5c73485`](https://github.com/lulivi/pyball/commit/5c734857450040b500f788ea0cae5aada34bc0ba))

- **siesta**: Send every PyBall call through one endpoints! table
  ([#27](https://github.com/lulivi/pyball/pull/27),
  [`5c73485`](https://github.com/lulivi/pyball/commit/5c734857450040b500f788ea0cae5aada34bc0ba))

### Testing

- **siesta**: Check siesta's calls against the committed plugin contract
  ([#27](https://github.com/lulivi/pyball/pull/27),
  [`5c73485`](https://github.com/lulivi/pyball/commit/5c734857450040b500f788ea0cae5aada34bc0ba))


## v7.2.0 (2026-11-22)

### Bug Fixes

- **alerts**: Keep an alert whose send failed free to retry
  ([#26](https://github.com/lulivi/pyball/pull/26),
  [`8f65181`](https://github.com/lulivi/pyball/commit/8f651815b817b3c355d3c7616ae9113f69c03044))

- **alerts**: Keep an alert's first word visible in Telegram
  ([#26](https://github.com/lulivi/pyball/pull/26),
  [`8f65181`](https://github.com/lulivi/pyball/commit/8f651815b817b3c355d3c7616ae9113f69c03044))

- **alerts**: Name the real source line of the shutdown alert
  ([#26](https://github.com/lulivi/pyball/pull/26),
  [`8f65181`](https://github.com/lulivi/pyball/commit/8f651815b817b3c355d3c7616ae9113f69c03044))

- **alerts**: Send HTTP server errors to the alert chat
  ([#26](https://github.com/lulivi/pyball/pull/26),
  [`8f65181`](https://github.com/lulivi/pyball/commit/8f651815b817b3c355d3c7616ae9113f69c03044))

### Features

- **alerts**: Post to the alert chat when PyBall starts and stops
  ([#26](https://github.com/lulivi/pyball/pull/26),
  [`8f65181`](https://github.com/lulivi/pyball/commit/8f651815b817b3c355d3c7616ae9113f69c03044))

- **alerts**: Rate-limit repeated alerts so a plugin crash loop stays bounded
  ([#26](https://github.com/lulivi/pyball/pull/26),
  [`8f65181`](https://github.com/lulivi/pyball/commit/8f651815b817b3c355d3c7616ae9113f69c03044))

- **alerts**: Send core warnings and errors to [pyball.alerts.telegram]
  ([#26](https://github.com/lulivi/pyball/pull/26),
  [`8f65181`](https://github.com/lulivi/pyball/commit/8f651815b817b3c355d3c7616ae9113f69c03044))

- **alerts**: Send core warnings and errors to an alert channel in every topology
  ([#26](https://github.com/lulivi/pyball/pull/26),
  [`8f65181`](https://github.com/lulivi/pyball/commit/8f651815b817b3c355d3c7616ae9113f69c03044))


## v7.1.0 (2026-11-22)

### Bug Fixes

- **siesta**: Keep manual commands' changes while the plugin runs
  ([#25](https://github.com/lulivi/pyball/pull/25),
  [`d2d9b47`](https://github.com/lulivi/pyball/commit/d2d9b47436c1b7468f93c83579367f5dd9cda3fd))

### Build System

- **docker**: Ship siesta in the PyBall images ([#25](https://github.com/lulivi/pyball/pull/25),
  [`d2d9b47`](https://github.com/lulivi/pyball/commit/d2d9b47436c1b7468f93c83579367f5dd9cda3fd))

### Chores

- **siesta**: Import the siesta tool into plugins/siesta
  ([#25](https://github.com/lulivi/pyball/pull/25),
  [`d2d9b47`](https://github.com/lulivi/pyball/commit/d2d9b47436c1b7468f93c83579367f5dd9cda3fd))

### Continuous Integration

- Check bundled plugins with make plugins-check ([#25](https://github.com/lulivi/pyball/pull/25),
  [`d2d9b47`](https://github.com/lulivi/pyball/commit/d2d9b47436c1b7468f93c83579367f5dd9cda3fd))

### Documentation

- Document bundled plugins and siesta ([#25](https://github.com/lulivi/pyball/pull/25),
  [`d2d9b47`](https://github.com/lulivi/pyball/commit/d2d9b47436c1b7468f93c83579367f5dd9cda3fd))

### Features

- **siesta**: Run siesta as a scheduled plugin on the plugin API
  ([#25](https://github.com/lulivi/pyball/pull/25),
  [`d2d9b47`](https://github.com/lulivi/pyball/commit/d2d9b47436c1b7468f93c83579367f5dd9cda3fd))

- **siesta**: Run siesta as a scheduled plugin shipped with PyBall
  ([#25](https://github.com/lulivi/pyball/pull/25),
  [`d2d9b47`](https://github.com/lulivi/pyball/commit/d2d9b47436c1b7468f93c83579367f5dd9cda3fd))


## v7.0.0 (2026-11-22)

### Bug Fixes

- **plugins**: Harden supervision and make reopening a search a no-op
  ([#21](https://github.com/lulivi/pyball/pull/21),
  [`7f23574`](https://github.com/lulivi/pyball/commit/7f235740de83e397a801568364710dd7817dbad0))

- **settings**: Resolve workspace paths from the folder holding config.toml
  ([#21](https://github.com/lulivi/pyball/pull/21),
  [`7f23574`](https://github.com/lulivi/pyball/commit/7f235740de83e397a801568364710dd7817dbad0))

### Build System

- **ci**: Install uv and nox with --root-user-action=ignore
  ([#16](https://github.com/lulivi/pyball/pull/16),
  [`21037dc`](https://github.com/lulivi/pyball/commit/21037dc3520c75b4913b55ae01b709173ffe1e6e))

### Continuous Integration

- Move actions off Node.js 20 and clear the pipeline warnings
  ([#16](https://github.com/lulivi/pyball/pull/16),
  [`21037dc`](https://github.com/lulivi/pyball/commit/21037dc3520c75b4913b55ae01b709173ffe1e6e))

- Move every action to its Node.js 24 major ([#16](https://github.com/lulivi/pyball/pull/16),
  [`21037dc`](https://github.com/lulivi/pyball/commit/21037dc3520c75b4913b55ae01b709173ffe1e6e))

### Documentation

- **plugins**: Keep each plugin's state in data/plugins/<name>/
  ([#21](https://github.com/lulivi/pyball/pull/21),
  [`7f23574`](https://github.com/lulivi/pyball/commit/7f235740de83e397a801568364710dd7817dbad0))

- **plugins**: Show a neutral long-running plugin in the examples
  ([#21](https://github.com/lulivi/pyball/pull/21),
  [`7f23574`](https://github.com/lulivi/pyball/commit/7f235740de83e397a801568364710dd7817dbad0))

### Features

- Expose a versioned plugin API with an event stream and host plugins
  ([#21](https://github.com/lulivi/pyball/pull/21),
  [`7f23574`](https://github.com/lulivi/pyball/commit/7f235740de83e397a801568364710dd7817dbad0))

- **api**: Declare bearer authentication in the plugin API schema
  ([#21](https://github.com/lulivi/pyball/pull/21),
  [`7f23574`](https://github.com/lulivi/pyball/commit/7f235740de83e397a801568364710dd7817dbad0))

- **api**: Expose a versioned plugin API at /api/v1 with an event stream
  ([#21](https://github.com/lulivi/pyball/pull/21),
  [`7f23574`](https://github.com/lulivi/pyball/commit/7f235740de83e397a801568364710dd7817dbad0))

- **events**: Record every meetup event in a persistent, ordered log
  ([#21](https://github.com/lulivi/pyball/pull/21),
  [`7f23574`](https://github.com/lulivi/pyball/commit/7f235740de83e397a801568364710dd7817dbad0))

- **manage**: Set a meetup's capacity and open or close its substitute search
  ([#21](https://github.com/lulivi/pyball/pull/21),
  [`7f23574`](https://github.com/lulivi/pyball/commit/7f235740de83e397a801568364710dd7817dbad0))

- **meetup**: Give meetups a capacity and a substitute search
  ([#21](https://github.com/lulivi/pyball/pull/21),
  [`7f23574`](https://github.com/lulivi/pyball/commit/7f235740de83e397a801568364710dd7817dbad0))

- **plugins**: Give each declared plugin its own scoped credential
  ([#21](https://github.com/lulivi/pyball/pull/21),
  [`7f23574`](https://github.com/lulivi/pyball/commit/7f235740de83e397a801568364710dd7817dbad0))

- **plugins**: Run declared plugins as supervised child processes
  ([#21](https://github.com/lulivi/pyball/pull/21),
  [`7f23574`](https://github.com/lulivi/pyball/commit/7f235740de83e397a801568364710dd7817dbad0))

- **signup**: Announce web joins and leaves like Telegram ones
  ([#21](https://github.com/lulivi/pyball/pull/21),
  [`7f23574`](https://github.com/lulivi/pyball/commit/7f235740de83e397a801568364710dd7817dbad0))

- **telegram**: Post the substitutes callup when the core opens a search
  ([#21](https://github.com/lulivi/pyball/pull/21),
  [`7f23574`](https://github.com/lulivi/pyball/commit/7f235740de83e397a801568364710dd7817dbad0))

### Refactoring

- Drop dead code and transition wording ([#21](https://github.com/lulivi/pyball/pull/21),
  [`7f23574`](https://github.com/lulivi/pyball/commit/7f235740de83e397a801568364710dd7817dbad0))

- **telegram**: Refresh the callups from the join and leave hooks
  ([#21](https://github.com/lulivi/pyball/pull/21),
  [`7f23574`](https://github.com/lulivi/pyball/commit/7f235740de83e397a801568364710dd7817dbad0))


## v6.10.0 (2026-11-19)

### Build System

- Run nox through uvx ([#12](https://github.com/lulivi/pyball/pull/12),
  [`3b1d2e6`](https://github.com/lulivi/pyball/commit/3b1d2e6122d9963cd122e3156731440baa260919))

### Chores

- Remove graphify and Superpowers tooling ([#12](https://github.com/lulivi/pyball/pull/12),
  [`3b1d2e6`](https://github.com/lulivi/pyball/commit/3b1d2e6122d9963cd122e3156731440baa260919))

- **agents**: Move agent skills to .agents/skills ([#12](https://github.com/lulivi/pyball/pull/12),
  [`3b1d2e6`](https://github.com/lulivi/pyball/commit/3b1d2e6122d9963cd122e3156731440baa260919))

### Continuous Integration

- Deploy every club with one compose file and one SSH call
  ([#13](https://github.com/lulivi/pyball/pull/13),
  [`7bf8041`](https://github.com/lulivi/pyball/commit/7bf8041340f18036a7dc8b19af5c81d59af58679))

### Documentation

- Add contributing and development guides ([#12](https://github.com/lulivi/pyball/pull/12),
  [`3b1d2e6`](https://github.com/lulivi/pyball/commit/3b1d2e6122d9963cd122e3156731440baa260919))

- **agents**: Slim down AGENTS.md ([#12](https://github.com/lulivi/pyball/pull/12),
  [`3b1d2e6`](https://github.com/lulivi/pyball/commit/3b1d2e6122d9963cd122e3156731440baa260919))

### Features

- **caddy**: Route clubs through one templated Caddyfile
  ([#15](https://github.com/lulivi/pyball/pull/15),
  [`a57f65f`](https://github.com/lulivi/pyball/commit/a57f65fdac1b6f9a6a897b478a384053cc3201dc))

### Testing

- **caddy**: Cover funnelbot's club discovery and routing state
  ([#15](https://github.com/lulivi/pyball/pull/15),
  [`a57f65f`](https://github.com/lulivi/pyball/commit/a57f65fdac1b6f9a6a897b478a384053cc3201dc))


## v6.9.1 (2026-11-17)

### Bug Fixes

- Point contributor conventions and bootstrap docs links at GitHub
  ([#6](https://github.com/lulivi/pyball/pull/6),
  [`62ccec5`](https://github.com/lulivi/pyball/commit/62ccec5d6fd9a1760a4bb6e68844919eeac6f668))

- **bootstrap**: Link the generated workspace README to the docs on GitHub
  ([#6](https://github.com/lulivi/pyball/pull/6),
  [`62ccec5`](https://github.com/lulivi/pyball/commit/62ccec5d6fd9a1760a4bb6e68844919eeac6f668))

### Continuous Integration

- Add GitHub Actions checks workflow with GHCR CI image
  ([#9](https://github.com/lulivi/pyball/pull/9),
  [`c5c8898`](https://github.com/lulivi/pyball/commit/c5c88987b365a529f42505bcbeb2b5c2b6b3d23b))

- Disable the GitLab pipeline until the move to GitHub Actions
  ([#6](https://github.com/lulivi/pyball/pull/6),
  [`62ccec5`](https://github.com/lulivi/pyball/commit/62ccec5d6fd9a1760a4bb6e68844919eeac6f668))

- Let the release job push to main past the required checks
  ([#10](https://github.com/lulivi/pyball/pull/10),
  [`1426289`](https://github.com/lulivi/pyball/commit/1426289c4c51b3ef3a132c666e1e80f9278ec12e))

- Lint the GitHub Actions workflows with actionlint ([#9](https://github.com/lulivi/pyball/pull/9),
  [`c5c8898`](https://github.com/lulivi/pyball/commit/c5c88987b365a529f42505bcbeb2b5c2b6b3d23b))

- Move checks, release, publish and deploy to GitHub Actions
  ([#9](https://github.com/lulivi/pyball/pull/9),
  [`c5c8898`](https://github.com/lulivi/pyball/commit/c5c88987b365a529f42505bcbeb2b5c2b6b3d23b))

- Push releases to main with a deploy key that bypasses the ruleset
  ([#10](https://github.com/lulivi/pyball/pull/10),
  [`1426289`](https://github.com/lulivi/pyball/commit/1426289c4c51b3ef3a132c666e1e80f9278ec12e))

- Release, publish and deploy from GitHub Actions ([#9](https://github.com/lulivi/pyball/pull/9),
  [`c5c8898`](https://github.com/lulivi/pyball/commit/c5c88987b365a529f42505bcbeb2b5c2b6b3d23b))

- Remove GitLab CI pipeline ([#9](https://github.com/lulivi/pyball/pull/9),
  [`c5c8898`](https://github.com/lulivi/pyball/commit/c5c88987b365a529f42505bcbeb2b5c2b6b3d23b))

- Run the checks only on pull requests and main ([#9](https://github.com/lulivi/pyball/pull/9),
  [`c5c8898`](https://github.com/lulivi/pyball/commit/c5c88987b365a529f42505bcbeb2b5c2b6b3d23b))

- Trust the workspace in the release job's container
  ([#10](https://github.com/lulivi/pyball/pull/10),
  [`1426289`](https://github.com/lulivi/pyball/commit/1426289c4c51b3ef3a132c666e1e80f9278ec12e))

### Documentation

- Drop references to the previous commit convention from AGENTS.md
  ([#6](https://github.com/lulivi/pyball/pull/6),
  [`62ccec5`](https://github.com/lulivi/pyball/commit/62ccec5d6fd9a1760a4bb6e68844919eeac6f668))

- Point the AGENTS.md commit, branch and PR conventions at GitHub
  ([#6](https://github.com/lulivi/pyball/pull/6),
  [`62ccec5`](https://github.com/lulivi/pyball/commit/62ccec5d6fd9a1760a4bb6e68844919eeac6f668))

### Testing

- **bootstrap**: Only assert the GitHub docs link in the generated README
  ([#6](https://github.com/lulivi/pyball/pull/6),
  [`62ccec5`](https://github.com/lulivi/pyball/commit/62ccec5d6fd9a1760a4bb6e68844919eeac6f668))


## v6.9.0 (2026-10-26)

### Features

- **GL-238**: Rank stats standings by points, then fewest matches played
  ([`551e4b6`](https://gitlab.com/lulivi/pyball/-/commit/551e4b613340a08760f640eadf1aa8a738cf9b30))


## v6.8.0 (2026-09-30)

### Features

- **GL-236..GL-237**: Add test-sound buttons and an idle clock screen to /match
  ([`04d05a5`](https://gitlab.com/lulivi/pyball/-/commit/04d05a5a6e94b8159c562128eeafebec90aefbc0))


## v6.7.0 (2026-09-28)

### Features

- **GL-235**: Reuse the teams edit mode for the signup roster in /manage
  ([`93348fe`](https://gitlab.com/lulivi/pyball/-/commit/93348fe629ef48e7fe91fd6a716d85f72053f661))


## v6.6.0 (2026-09-28)

### Features

- **GL-233..GL-234**: Close the substitute search automatically when its target is reached
  ([`6f4117b`](https://gitlab.com/lulivi/pyball/-/commit/6f4117b5dcdcaf49e5fe1f40f2f69a3d7a18e254))


## v6.5.0 (2026-09-23)

### Features

- **GL-232**: Restyle timer tab into titled cards with matching time size
  ([`ac363aa`](https://gitlab.com/lulivi/pyball/-/commit/ac363aa5667f87b19305a46a06e08d5c2a70dc8e))


## v6.4.0 (2026-09-23)

### Features

- **GL-230..GL-231**: Distinct match whistles and remove meetup lock
  ([`cee5247`](https://gitlab.com/lulivi/pyball/-/commit/cee52470fd643f2081d8f7f4de3d18927380ce59))

### Refactoring

- **GL-228..GL-229**: Unify season-boundary and match-outcome duplication
  ([`1df9698`](https://gitlab.com/lulivi/pyball/-/commit/1df96983bc48f634a83b2ded0bdf8e98d81f103c))


## v6.3.0 (2026-09-19)

### Features

- **GL-222..GL-227**: Add pitch-time warning alarm to /match Tiempo tab
  ([`3ac0434`](https://gitlab.com/lulivi/pyball/-/commit/3ac0434cd3c73f17ef755a5ba71d0bd34fc7cbf8))


## v6.2.0 (2026-09-16)

### Features

- **GL-218..GL-221**: Add copyable roster panel with unified convocatoria header format
  ([`f27af01`](https://gitlab.com/lulivi/pyball/-/commit/f27af01eb91acee2948e6c346b36a7d2bc06d293))


## v6.1.1 (2026-09-15)

### Bug Fixes

- **GL-217**: Pin match save button as fixed footer with scrollable events list
  ([`a637b4d`](https://gitlab.com/lulivi/pyball/-/commit/a637b4d1b0539438855ade61dbcc32f8cae86fab))


## v6.1.0 (2026-09-10)

### Features

- **GL-214..GL-216**: Meetup lifecycle activity feed and logging review
  ([`a7e706f`](https://gitlab.com/lulivi/pyball/-/commit/a7e706f0ef60e58c29b5cdca3d7a4e636168f56c))


## v6.0.0 (2026-09-10)

### Features

- **GL-210..GL-213**: Uniform Telegram ChatConfig tree for every message destination
  ([`4f6bb2a`](https://gitlab.com/lulivi/pyball/-/commit/4f6bb2a3ceed5673fbcc15be246291960027afb5))

### Breaking Changes

- **GL-210..GL-213**: Telegram `config.toml` keys change. `[pyball.telegram.regulars]`
  (`chat_id`/`meetups_thread_id`/`stats_thread_id`), `[pyball.telegram.substitutes]` `chat_id`,
  `[pyball.telegram.management]` `chat_id` and `[pyball.telegram.activity]` are replaced by
  `[pyball.telegram.regulars.meetups]`, `[pyball.telegram.regulars.stats]`,
  `[pyball.telegram.substitutes.meetups]`, `[pyball.telegram.management.logging]` and
  `[pyball.telegram.management.activity]`, each with `chat_id` + optional `message_thread_id`.
  Required: `telegram.regulars.meetups.chat_id` and `telegram.substitutes.meetups.chat_id`.


## v5.6.0 (2026-09-09)

### Features

- **GL-207..GL-209**: Notify activity chat on player join/leave
  ([`b359420`](https://gitlab.com/lulivi/pyball/-/commit/b359420bcb7684e220e864b4fe56521aa9c017e6))


## v5.5.0 (2026-09-09)

### Features

- **GL-203..GL-206**: Add a rotation timer to the /match wall
  ([`9145eed`](https://gitlab.com/lulivi/pyball/-/commit/9145eedbaf2d6284f42015e6490436bebd88183a))


## v5.4.2 (2026-09-08)

### Bug Fixes

- **GL-201**: Agrupar el panel de detalle de convocatoria pasada en /manage
  ([`407243a`](https://gitlab.com/lulivi/pyball/-/commit/407243a5f35a9ee1aa665ad41ec78c65569137ce))


## v5.4.1 (2026-09-07)

### Bug Fixes

- **GL-197..GL-200**: Remove suppressed native dialogs from the match page and make it
  offline-capable
  ([`36f121d`](https://gitlab.com/lulivi/pyball/-/commit/36f121d7ca099ca3900be1e419b9d686dd2bb938))


## v5.4.0 (2026-09-07)

### Features

- **GL-193..GL-196**: Self-contained copy-teams message + swap-teams in /manage
  ([`f2a0ca0`](https://gitlab.com/lulivi/pyball/-/commit/f2a0ca0fd4fac49a7cc10490e2a14bdb2a8e9c64))


## v5.3.2 (2026-09-07)

### Bug Fixes

- **GL-191**: Honor a 2-color team_colors list instead of silently defaulting
  ([`c88c9de`](https://gitlab.com/lulivi/pyball/-/commit/c88c9def2c203a9775e8d9a4d4021f13e9fec1cd))

### Testing

- **GL-192**: Derive season-boundary test dates from the current season
  ([`ed510ca`](https://gitlab.com/lulivi/pyball/-/commit/ed510ca7eaeacb49497365a71bc6815e986c89bc))


## v5.3.1 (2026-08-21)

### Bug Fixes

- **GL-190**: Precache page shells and add /manage offline screen
  ([`998c5fb`](https://gitlab.com/lulivi/pyball/-/commit/998c5fb2652bda76b664e752089d83d7d08ec08e))


## v5.3.0 (2026-08-12)

### Features

- **GL-185..GL-189**: Simplify sharing signup codes and links from /manage
  ([`89c8026`](https://gitlab.com/lulivi/pyball/-/commit/89c802669b1735405e2701d240cd81fc913748c2))


## v5.2.0 (2026-08-01)

### Documentation

- **GL-181**: Document self-hosting without a VPS (Windows WSL2 + deployment guide)
  ([`cf20078`](https://gitlab.com/lulivi/pyball/-/commit/cf20078a37262761c8e0de1de768519c3d44ecb2))

### Features

- **GL-182..GL-184**: Add pages reference docs and goalkeeper indicators in /manage
  ([`841f224`](https://gitlab.com/lulivi/pyball/-/commit/841f224c8387ca568ef8e7c1e6d24c724405e9ee))


## v5.1.0 (2026-07-17)

### Features

- **GL-177..GL-180**: Add signup code copy modal and improve /signup team visuals
  ([`40d741b`](https://gitlab.com/lulivi/pyball/-/commit/40d741bee805dc98b5e59ec435270ec09689f237))


## v5.0.0 (2026-07-17)

### Features

- **GL-153..GL-176**: Add self-service /signup and unify FastAPI topologies
  ([`9c64ada`](https://gitlab.com/lulivi/pyball/-/commit/9c64adaac3a340d6b738894f834c4376cdb7d9e7))


## v4.19.0 (2026-07-16)

### Features

- **GL-144..GL-152**: Add meetup signup lock, destroy-teams, and /meetup_show
  ([`60528d6`](https://gitlab.com/lulivi/pyball/-/commit/60528d6a18df37073d0294bcf5c81515f986f28c))


## v4.18.0 (2026-07-15)

### Features

- **GL-117..GL-143**: Move meetup management to /manage, keep Telegram for signup/search/stats
  ([`7cfa10e`](https://gitlab.com/lulivi/pyball/-/commit/7cfa10eec9ec44e64871453fabff0af1f8d25474))


## v4.17.1 (2026-07-14)

### Bug Fixes

- **GL-103..GL-108**: Refactor balanced algorithm, fix scoring bugs, cache pair keys
  ([`e670a3c`](https://gitlab.com/lulivi/pyball/-/commit/e670a3c5f6faf7da80891f3f2c4d5e0995342b06))


## v4.17.0 (2026-07-13)

### Features

- **GL-92..GL-102**: Add player positions and a per-team goalkeeper
  ([`d49219c`](https://gitlab.com/lulivi/pyball/-/commit/d49219c393954efa79eb880fb4b1cafd67d53fe2))


## v4.16.0 (2026-07-11)

### Features

- **GL-88,GL-89,GL-90**: Unify Telegram subs header, add search + separator keyboard buttons
  ([`85dfca7`](https://gitlab.com/lulivi/pyball/-/commit/85dfca71cedc34ee5577f8d030a02f0b1c10ab88))


## v4.15.0 (2026-07-10)

### Features

- **GL-60..GL-87**: Add triangular (3-team) tournament support
  ([`9e5a46b`](https://gitlab.com/lulivi/pyball/-/commit/9e5a46b09c14822b16e1f33fa15e7e2adc8aed7c))


## v4.14.0 (2026-07-06)

### Features

- **GL-47,GL-48,GL-49**: Add --bootstrap command for first-time deployment setup
  ([`5e2a4a8`](https://gitlab.com/lulivi/pyball/-/commit/5e2a4a813453b7c11cc2219391101451e0443531))


## v4.13.0 (2026-06-17)

### Features

- **GL-46**: Refresh Telegram messages from web UI meetup mutations
  ([`d5837c4`](https://gitlab.com/lulivi/pyball/-/commit/d5837c4c7411e29454950c61f783f543057ee8fb))


## v4.12.0 (2026-06-16)

### Features

- **GL-44,GL-45**: Rename bot commands and fix old Chrome match wall
  ([`f33d1c6`](https://gitlab.com/lulivi/pyball/-/commit/f33d1c6eafe8e2a2b5dd3c072887642d0efca2ed))


## v4.11.3 (2026-06-14)

### Bug Fixes

- **GL-43**: Default funnelbot APPS_DIR to the new pyball layout
  ([`3cd2850`](https://gitlab.com/lulivi/pyball/-/commit/3cd2850594064753c6ada369b805a5b12873307c))


## v4.11.2 (2026-06-14)

### Bug Fixes

- **GL-43**: Adapt funnelbot and deploy to the new VPS layout
  ([`182b05f`](https://gitlab.com/lulivi/pyball/-/commit/182b05fdd5826c971100f8aecd00a01aac990cfa))


## v4.11.1 (2026-06-13)

### Bug Fixes

- **GL-42**: Run tag pipelines and skip caddy deploys when unchanged
  ([`077b00f`](https://gitlab.com/lulivi/pyball/-/commit/077b00f1c077af1572011b94c36019bb1d55d42b))


## v4.11.0 (2026-06-12)

### Continuous Integration

- **GL-40**: Add semantic-release continuous delivery pipeline
  ([`09c9230`](https://gitlab.com/lulivi/pyball/-/commit/09c92303ec2e44327db6cde2fe073c636d305cf8))

### Features

- **GL-41**: Identify rename target by player name instead of ID
  ([`cbe5e6a`](https://gitlab.com/lulivi/pyball/-/commit/cbe5e6a5a95018f7b9e0a79faa467d7a9f545823))
