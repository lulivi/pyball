---
name: add-config-key
description: Add, rename or remove a PyBall config.toml key. Use whenever a change touches core/src/config.rs or any [pyball.*] section, so the loader and the key's documentation stay in sync.
---

# Add a config key

A config key lives in the core's loader, the template and the setup docs, and each one
drifts if only another is updated. A change to any key — adding, renaming, removing, or changing its default —
touches all of them in the same commit.

## Steps

1. **Settings.** Add the field and its loading in `core/src/config.rs`:
   - `[pyball.core]`: a `Config` field, plus the key in `CORE_KEYS` in `Config::load`.
     An optional key joins the `optional` list there and gets its default where it is
     read, beside the other optional keys'; any other key missing from the file is reported as
     missing.
   - `[pyball.plugins.<name>]`: `Plugin` and `plugins()`. These tables have no env
     override; skip the next paragraph and the env-override test. A bundled plugin's own
     keys live in its own code and `docs/plugins/<name>/README.md` (EN/ES) instead of
     these three places.

   Read the value through `override_or()`, so it can be overridden by the env var
   `PYBALL_<SECTION>_<KEY>`: the `pyball.` prefix dropped, dots turned into underscores,
   upper-cased (`pyball.core.location` → `PYBALL_CORE_LOCATION`,
   `pyball.alerts.telegram.chat_id` → `PYBALL_ALERTS_TELEGRAM_CHAT_ID`). Parse and validate
   it beside the existing helpers, returning a `ConfigError` with an English message for bad
   values.
2. **Template.** Add the key, with its default and a one-line comment, to the
   `config.toml` template, `core/templates/config.toml`: the `[pyball.core]` table for
   core keys and the commented `[pyball.plugins.example]` example.
3. **Docs.** Add a row to the section's table in `docs/setup.md` and the same row,
   translated, in `docs/setup.es.md`.
4. **Tests.** Cover the default, a `config.toml` value and the env override in the tests
   of `core/src/config.rs`.

Done when the key appears in the loader, the template and both setup tables, and
`make core` passes.
