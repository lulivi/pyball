# Plugins describe their settings in a static schema file

🇬🇧 English | 🇪🇸 [Español](0002-plugin-settings-schema.es.md)

So `/manage` can draw a form for a plugin's settings, the plugin describes them in a JSON
[settings schema](../plugins/README.md#settings-schema) that the core reads itself: built in
for the bundled plugins, `plugins/<name>.settings.json` in the workspace for any other. The
format is public, so changing it breaks the files clubs and plugin authors wrote; an unknown
property is refused, so a file using a newer one shows as TOML on an older PyBall.

Field names come from two places on purpose. The bundled plugins' are in the web message
tables, like every other text; a third-party plugin's are in its schema file, because the
pages cannot ship messages for keys they do not know. A club can rename either in
`data/lang/web/`.

## Considered options

- **Take the types from the current values.** It cannot show a key that is not set yet, nor
  offer choices such as `balanced` or `random`.
- **Each plugin registers its schema over `/api/v1`.** A misconfigured plugin exits before
  registering, which is when its form is needed.
