---
name: add-config-key
description: Add, rename or remove a PyBall config.toml key. Use whenever a change touches PyballConfig, core/src/config.rs or any [pyball.*] section, so both cores and the key's documentation stay in sync.
---

# Add a config key

A config key lives in both cores' loaders, the template and the setup docs, and each one
drifts if only another is updated. A change to any key — adding, renaming, removing, or changing its default —
touches all of them in the same commit.

## Steps

1. **Settings.** Add the field and its loading in the loader for its section:
   - `[pyball.core]`: a `PyballConfig` field, plus the key in `core_keys` in
     `load_app_settings()` (`pyball/settings.py`). An optional key gets its default
     there, beside `theme_color`'s; any other key missing from the file is reported as
     missing.
   - `[pyball.plugins.<name>]`: `PluginConfig` and `_parse_plugins()` in
     `pyball/settings.py`. These tables have no env override; skip the next paragraph
     and the env-override test. A bundled plugin's own keys live in its own code and
     `docs/plugins/<name>/README.md` (EN/ES) instead of these three places.

   Read the value through the module's `_get_env_override()`, so it can be overridden by
   the env var `PYBALL_<SECTION>_<KEY>`: the `pyball.` prefix dropped, dots turned into
   underscores, upper-cased (`pyball.core.location` → `PYBALL_CORE_LOCATION`,
   `pyball.alerts.telegram.chat_id` → `PYBALL_ALERTS_TELEGRAM_CHAT_ID`). Parse and validate it beside the
   existing `_parse_*` helpers, raising `SettingsValidationError` for bad values.

   Do the same in the Rust core, `core/src/config.rs`: a `Config` field, the key in
   `CORE_KEYS` for `[pyball.core]`, read through `override_or()`, with the same default and
   the same Spanish message as Python.
2. **Template.** Add the key, with its default and a one-line comment, to the
   `config.toml` template, `pyball/templates/config.toml`: the `[pyball.core]` table for
   core keys and the commented `[pyball.plugins.example]` example.
3. **Docs.** Add a row to the section's table in `docs/setup.md` and the same row,
   translated, in `docs/setup.es.md`.
4. **Tests.** Cover the default, a `config.toml` value and the env override in
   `tests/unit/test_settings.py` and in the tests of `core/src/config.rs`.

Done when the key appears in both loaders, the template and both setup tables, and
`make lint`, `make test` and `make -C core check` pass.
