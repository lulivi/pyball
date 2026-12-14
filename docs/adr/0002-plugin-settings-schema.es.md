# Los plugins describen sus ajustes en un archivo de esquema estático

🇬🇧 [English](0002-plugin-settings-schema.md) | 🇪🇸 Español

Para que `/manage` dibuje un formulario con los ajustes de un plugin, este los describe en un
[esquema de ajustes](../plugins/README.es.md#esquema-de-ajustes) en JSON que lee el propio
núcleo: incluido en él para los plugins incluidos, y `plugins/<name>.settings.json` en el
espacio de trabajo para cualquier otro. El formato es público, así que cambiarlo rompe los
archivos que hayan escrito peñas y autores de plugins; una propiedad desconocida se
rechaza, así que un archivo que use una más nueva se muestra como TOML en un PyBall
anterior.

Los nombres de los campos salen de dos sitios a propósito. Los de los plugins incluidos
están en las tablas de mensajes de la web, como cualquier otro texto; los de un plugin de
terceros están en su archivo de esquema, porque las páginas no pueden traer mensajes para
claves que no conocen. Una peña puede renombrar unos y otros en `data/lang/web/`.

## Opciones consideradas

- **Sacar los tipos de los valores actuales.** No puede mostrar una clave que aún no está,
  ni ofrecer opciones como `balanced` o `random`.
- **Que cada plugin registre su esquema por `/api/v1`.** Un plugin mal configurado termina
  antes de registrarlo, que es cuando hace falta su formulario.
