# Plugins

🇬🇧 [English](README.md) | 🇪🇸 Español

Un plugin es un programa opcional y de larga duración, escrito en cualquier lenguaje, que
amplía PyBall sin tocar su código. Se ejecuta mientras PyBall esté en marcha, reaccionando
al flujo de eventos o con su propio calendario: una tarea que se ejecuta una vez y
termina va en cron.

Un plugin viene **incluido** con PyBall o es un programa tuyo en la carpeta
`plugins/` del espacio de trabajo, que el `compose.yaml` generado monta en
`/pyball/plugins`. En los dos casos solo se ejecuta cuando `config.toml` lo declara (ver
[`[pyball.plugins.<nombre>]`](../setup.es.md#pyballpluginsnombre--plugins-opcionales)).
Luego arranca PyBall como siempre: sigue siendo un solo comando.

## Plugins incluidos

| Plugin | Qué hace | `command` |
|---|---|---|
| [activity](activity/README.es.md) | Publica en un chat de Telegram lo que pasa en cada convocatoria: altas y bajas, equipos, búsquedas de suplentes, resultados, y la convocatoria creada, cambiada de fecha o de lugar, cerrada o cancelada | `["activity"]` |
| [siesta](siesta/README.es.md) | Decide de forma justa quién descansa cuando se apuntan más jugadores de los que caben en un partido, hace los equipos y abre el siguiente partido cuando termina uno | `["siesta", "run"]` |
| [telegram](telegram/README.es.md) | El bot de Telegram: convocatorias con botones para unirse o salir, la convocatoria de suplentes, resultados, estadísticas y comandos de administración | `["telegram"]` |

Esos `command` son los de la imagen Docker; [sin Docker](../deployment.es.md#sin-docker)
son rutas, como `["./plugins/siesta", "run"]`.

## Cómo ejecuta PyBall un plugin

PyBall ejecuta cada plugin declarado como proceso hijo, desde el espacio de trabajo:

- **Arranque:** cuando el servidor web ya está listo, con tres variables de entorno:
  `PYBALL_API_URL` (la API de plugins, p. ej. `http://127.0.0.1:8000/api/v1`),
  `PYBALL_API_TOKEN` (el token propio del plugin, nuevo en cada arranque) y
  `PYBALL_PLUGIN_NAME`.
- **Estado:** un plugin guarda lo que necesita recordar, como el último evento que
  procesó, en `data/plugins/<nombre>/`, y crea la carpeta él mismo. Esa carpeta está
  dentro del `data/` montado, así que sobrevive a los reinicios del contenedor y entra en
  tus copias de seguridad.
- **Salida:** lo que el plugin imprime va al log de PyBall, bajo
  `pyball.plugins.<nombre>`.
- **Caídas:** un plugin que termina se arranca otra vez tras 1 s, luego 2 s, 4 s, ...
  hasta 60 s; uno que llevaba un minuto en marcha vuelve tras 1 s. PyBall sigue
  funcionando.
- **Apagado:** PyBall envía `SIGTERM` a cada plugin y, 10 s después, `SIGKILL` a los que
  sigan en marcha. En Windows mata cada plugin al momento.

## Esquema de ajustes

Un esquema de ajustes describe las claves de un plugin en `[pyball.plugins.<name>]`, para que
`/manage` las muestre como un formulario en vez de TOML. Los plugins incluidos traen el suyo.
Para uno propio, pon `plugins/<name>.settings.json` en el espacio de trabajo, siendo `<name>`
el de la tabla; un archivo así también sustituye al de un plugin incluido.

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

| Propiedad | Significado |
|---|---|
| `key` | La clave en la tabla del plugin, con puntos para las de una subtabla |
| `type` | `text`, `number` (entero), `numbers` (una lista de ellos), `boolean`, `time` (`HH:MM`), `weekday` (1 = lunes a 7) o `choice` |
| `label` | El nombre del campo por locale o idioma; el locale del club elige uno, después su idioma, después `en` y por último la clave. Una entrada `manage.plugin.<name>.<key>` de las [tablas de mensajes de la web](../data-directory.es.md#tablas-de-mensajes-opcional) tiene preferencia, como en los plugins incluidos |
| `choices` | Para `choice`: cada `value` que se escribe y su `label`, nombrado en las tablas de mensajes como `manage.plugin.<name>.<key>.<value>` |
| `default` | Lo que toma el plugin si la clave no está, mostrado en el campo vacío y nunca escrito |
| `required` | Si el formulario lo marca como obligatorio (por defecto `false`) |

El esquema solo da forma al formulario: el plugin sigue comprobando sus valores al arrancar.
Un campo vacío quita su clave, así que se aplica el valor por defecto del plugin. Una clave
que el esquema no lista, o cuyo valor el campo no puede mostrar, se sigue editando como TOML;
una clave a `""` se muestra como un campo vacío.
`command`, `scopes` y los tokens nunca se muestran, aunque se listen. Un archivo que no es un
esquema queda como aviso en el log y las claves del plugin se muestran como TOML.

## La API de plugins

Un plugin habla con PyBall solo a través de `PYBALL_API_URL`, enviando
`Authorization: Bearer $PYBALL_API_TOKEN`. Cada escritura es una acción lógica y registra
un evento. Cada equipo de un partido lleva el `color` y el `emoji` del club para su posición.
El contrato completo, con cada petición y respuesta y los datos de cada
evento, es el esquema OpenAPI de `/api/v1/openapi.json`, navegable en `/api/v1/docs`. El
mismo esquema está guardado en el repositorio como
[`plugins/openapi.json`](../../plugins/openapi.json), así un plugin puede generar un
cliente a partir de él o comprobar sus propios tipos sin un PyBall en marcha.

Una respuesta de error es un JSON con un `code` que dice qué se rechazó y `params` con los
valores para redactarlo, como `{"code": "player_name_taken", "params": {"name": "Ana"}}`.
El núcleo no envía texto: cada plugin redacta los códigos en su idioma, y el esquema
`ErrorOut` los lista todos. `401` es un token ausente o incorrecto, `403` un token sin el
permiso, `404` un partido desconocido, `409` un partido que rechaza el cambio. Un `422` es
un valor rechazado o, cuando la petición no encaja con su esquema, el código `invalid_field`
con el `loc` del campo erróneo y el `type` del problema.

| Llamada | Scope | Qué hace |
|---|---|---|
| `GET /settings` | cualquiera | El `display_date_format` y el `locale` del club, y la `location` y la `default_hour` de un partido nuevo |
| `GET /players` | `players:read` | Todos los jugadores |
| `GET /meetups/active` | `meetups:read` | El partido activo, con su capacidad y su búsqueda de suplentes |
| `GET /meetups?date=<fecha>` | `meetups:read` | El partido de esa fecha, como una lista de cero o uno |
| `GET /meetups/{id}/summary` | `meetups:read` | El resumen del resultado de un partido cerrado, el que copia `/manage` |
| `GET /stats?scope=season&until={id}` | `meetups:read` | Las estadísticas de la temporada, o de siempre con `scope=alltime`: clasificación, las 10 mejores conexiones letales y las 5 mejores parejas ganadoras; a fecha de un partido cerrado con `until` |
| `GET /stats.png?scope=season` | `meetups:read` | La imagen de estadísticas de la temporada, o de siempre con `scope=alltime` |
| `POST /meetups` | `meetups:write` | Crea un partido; `location` y `capacity` son opcionales |
| `POST /meetups/next` | `meetups:write` | Crea un partido vacío el próximo `default_week_day` a la hora `default_hour`, nunca hoy; 409 si ya hay uno ahí |
| `DELETE /meetups/{id}` | `meetups:write` | Cancela el partido activo |
| `PUT` / `DELETE /meetups/{id}/players/{player_id}` | `meetups:write` | Apunta o quita a un jugador |
| `PUT /meetups/{id}/lineup` | `meetups:write` | Fija la convocatoria y, con `team_algorithm` (`balanced` o `random`), hace los equipos |
| `PUT /meetups/{id}/capacity` | `meetups:write` | Cambia la capacidad |
| `POST` / `DELETE /meetups/{id}/substitute-search` | `meetups:write` | Abre o cierra la búsqueda de suplentes |
| `GET /events` | `meetups:read` | El flujo de eventos, abajo |

## El flujo de eventos

`GET /api/v1/events` es un flujo de
[server-sent events](https://html.spec.whatwg.org/multipage/server-sent-events.html).
Cada evento tiene un `id`, su tipo como `event`, y un `data` JSON con el partido tal como
quedó justo después (ver [`data/events.jsonl`](../data-directory.es.md#dataeventsjsonl)
para los tipos y campos). Para no perderse nada, un plugin guarda el último `id` que
procesó y se reconecta con `Last-Event-ID: <id>` (o `?after=<id>`): recibe todos los
eventos posteriores, en orden y sin duplicados, y luego los nuevos según ocurren.
`?after=0` reproduce todo el registro; sin ninguno de los dos, el flujo empieza en el
siguiente evento: llega todo evento escrito después del `200`. Un flujo sin actividad
envía un comentario cada 15 s.
