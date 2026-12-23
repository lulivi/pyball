# Directorio de datos

🇬🇧 [English](data-directory.md) | 🇪🇸 Español

Este documento describe la estructura del espacio de trabajo que crea `--bootstrap` y
el formato de los archivos JSON que PyBall lee y escribe. Útil si quieres hacer copia
de seguridad de tus datos, inspeccionarlos directamente, o migrarlos a otro sitio.

## Estructura del espacio de trabajo

El espacio de trabajo es la carpeta que contiene `config.toml`: PyBall busca ahí `data/` y
`plugins/`, y ejecuta los plugins desde ella, lo arranques desde donde lo
arranques. Después de ejecutar `--bootstrap` (ver [docs/setup.es.md](setup.es.md)),
queda así:

```
pyball/
├── config.toml       # tu configuración
├── compose.yaml       # definición del servicio de docker compose
├── .env               # UID/GID/PORT/TAG
├── README.md          # enlace corto de vuelta a docs/setup.es.md
├── plugins/           # tus propios plugins, si los hay — ver docs/plugins/README.es.md
├── data/
│   ├── players.json   # todos los jugadores, independientemente del partido
│   ├── legacy_stats.json   # opcional — asistencias históricas de antes de usar PyBall
│   ├── signup_claims.json   # los nombres reclamados en /signup, si hay — ver más abajo
│   ├── events.jsonl   # todos los eventos que leen los plugins — ver más abajo
│   ├── meetups/
│   │   ├── 20260415T2000.json
│   │   ├── 20260422T2000.json
│   │   └── ...         # un archivo por partido, nombrado según su fecha/hora
│   ├── backups/       # zips de data/, guardados antes de cada importación
│   ├── lang/          # opcional — tus propias tablas de mensajes, ver más abajo
│   │   ├── core/      # el núcleo: resumen, manifiestos, imagen de estadísticas
│   │   └── web/       # /manage y /match
│   └── plugins/
│       └── <nombre>/   # el estado propio de cada plugin — ver docs/plugins/README.es.md
```

Cada archivo es JSON plano, escrito con sangrado de 2 espacios, seguro de leer (o incluso
editar a mano, con cuidado) con cualquier editor de texto. La excepción es
`events.jsonl`: un objeto JSON por línea, y nunca se edita a mano. Cada plugin decide el formato de
su carpeta `plugins/<nombre>/`.

## `data/players.json`

Un único archivo compartido que lista a todos los jugadores creados alguna vez,
independientemente de cualquier partido:

```json
{
  "players": [
    { "id": "11111111-1111-4111-8111-111111111111", "name": "Juan Pérez", "group": "regular", "position": "defensa" },
    { "id": "22222222-2222-4222-8222-222222222222", "name": "Manu García", "group": "substitute", "position": null }
  ]
}
```

- `id` — un UUID, generado al crear el jugador.
- `name` — nombre visible, usado en todas partes (interfaz, mensajes de Telegram,
  coincidencia difusa de la convocatoria).
- `group` — `"regular"` o `"substitute"`, el grupo por defecto usado al parsear una
  convocatoria.
- `position` — `"portero"`, `"defensa"`, `"centrocampista"`, `"delantero"`, o `null` si
  no se ha fijado. Una posición orientativa, no una asignación rígida — solo se usa como
  señal por el algoritmo de generación de equipos equilibrados (ver
  [docs/workflow.es.md](workflow.es.md#3-generar-equipos)).
- `skill` — número entero opcional del 1 al 5 que el club da a un jugador; se omite si no
  tiene nivel. El algoritmo equilibrado lo cuenta tanto como las estadísticas de partidos
  del jugador, que no ven lo que los goles y las asistencias no recogen, como defender.
  Se fija en `/manage`.

## `data/meetups/<fecha>.json`

Un archivo por partido, nombrado según su fecha y hora en formato `YYYYMMDDTHHMM` (sin
dos puntos, que Windows no admite en un nombre de archivo).
Su forma depende de si ya se han asignado equipos, y de si es un partido clásico o
triangular — pero siempre es el mismo esquema, solo con más campos rellenos a medida
que avanza el partido.

Un partido **triangular** (3 equipos) terminado, tras 3 rondas y cerrado:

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

Notas de los campos:

- `players` — todos los convocados a este partido, hayan acabado o no en un equipo (un
  suplente que nunca se asignó a un equipo sigue apareciendo aquí).
- `teams` — `null` hasta que se generan los equipos. Una lista de 2 (clásico) o 3
  (triangular) equipos con nombre. Los nombres son siempre `"A"`, `"B"` y (en
  triangulares) `"C"` — son etiquetas posicionales, no los nombres de color visibles
  configurados en `team_colors`. El `goalkeeper` de cada equipo es el id de su portero
  designado para toda la sesión, o `null` si no se fijó ninguno — ver
  [docs/workflow.es.md](workflow.es.md#3-generar-equipos).
- `matches` — empieza como `[]`. Cada entrada es un partido jugado (o en curso) entre
  exactamente 2 de los equipos del meetup. `teams_playing` referencia los equipos por
  nombre, no por índice, así que reordenar `teams` nunca rompe las referencias de un
  partido. `result` es `null` mientras el partido sigue en curso (sin resultado
  registrado todavía); un meetup siempre tiene como mucho un partido con
  `result: null` a la vez — el que se muestra actualmente en `/match`.
  - Un partido **clásico** solo tiene nunca una entrada en `matches`.
  - Un partido **triangular** acumula una entrada por ronda jugada, en orden, y el par
    de equipos en `teams_playing` rota automáticamente según las reglas descritas en
    [docs/workflow.es.md](workflow.es.md#las-reglas-del-triangular).
- `events` — una entrada por gol, en el orden en que se marcaron. `team` es `"A"` o
  `"B"` **relativo al `teams_playing` de ese partido**, no a la lista `teams` general
  del meetup (esto importa en un triangular, donde un equipo que juega como lado "B" en
  una ronda puede jugar como "A" en la siguiente).
- `closed` — `true` cuando el meetup está completamente terminado. Un partido clásico se
  cierra solo en cuanto su único partido recibe un resultado; un triangular sigue
  abierto a través de varias rondas hasta que se cierra explícitamente (ver
  [docs/workflow.es.md](workflow.es.md#5-cerrar-una-sesión-triangular)).
- `capacity` — cuántos jugadores juegan este partido. Un partido nuevo toma
  `meetup_capacity` de `config.toml`; un archivo sin el campo también se carga con él.
- `substitute_search` — `true` mientras hay una búsqueda de suplentes abierta (ver
  [docs/workflow.es.md](workflow.es.md#2-gestionar-la-convocatoria)); un archivo sin el
  campo se carga con la búsqueda cerrada.

## `data/events.jsonl`

El registro de eventos que los plugins leen con `GET /api/v1/events`: una línea por cada
cosa que le pasa a un partido, en orden, guardada para siempre para que un plugin que
estuvo caído pueda ponerse al día.

```json
{"id": 41, "type": "player.joined", "occurred_at": "2026-04-13T18:02:11+02:00", "meetup": {"id": "a1b2c3d4-...", "date": "2026-04-15T20:00:00", "location": "Parque Central", "capacity": 10, "substitute_search": true, "players": ["11111111-...", "..."], "teams": null, "matches": [], "closed": false}, "player": {"id": "11111111-...", "name": "Manu García", "group": "substitute", "position": null}, "is_substitute": true}
{"id": 42, "type": "substitute_search.closed", "occurred_at": "2026-04-13T18:02:11+02:00", "meetup": {"...": "..."}}
```

- `id` — sube de uno en uno por evento; un plugin continúa desde el último id que vio.
- `type` — qué pasó, un evento por cambio:

  | Tipo | Cuándo |
  |---|---|
  | `meetup.created` | Se crea una convocatoria. |
  | `meetup.roster_replaced` | Se sustituye su lista de jugadores entera. |
  | `meetup.date_changed` | Cambia de fecha. |
  | `meetup.location_changed` | Cambia de lugar. |
  | `meetup.capacity_changed` | Cambia su número de plazas. |
  | `meetup.cancelled` | Se cancela. |
  | `meetup.closed` | Se cierra a mano. |
  | `player.joined`, `player.left` | Un jugador se apunta o se desapunta. |
  | `substitute_search.opened`, `substitute_search.closed` | Se abre o se cierra su búsqueda de suplentes. |
  | `teams.set` | Se generan o asignan sus equipos. |
  | `teams.dropped` | Se deshacen sus equipos y vuelven a abrirse las altas. |
  | `match.closed` | Se registra el resultado de una convocatoria de dos equipos, lo que la cierra. |
  | `match.edited` | Se corrige un resultado ya registrado. |
- `meetup` — el partido justo después del evento, con la misma forma que
  `GET /api/v1/meetups/active`.
- `player` e `is_substitute` — solo en `player.joined` y `player.left`;
  `previous_date` — solo en `meetup.date_changed`.

Haz copia de seguridad junto con el resto de `data/`. Borrarlo solo pierde el historial
desde el que continúan los plugins.

## `data/signup_claims.json`

Los nombres reclamados en la [página de apuntarse](pages.es.md#signup): qué navegador apunta y
borra a cada jugador. Existe desde que alguien reclama un nombre.

```json
[
  { "player_id": "11111111-...", "claimed_at": "2026-12-23T18:02:11", "token": "9f2c..." }
]
```

`token` es lo que guarda la cookie del navegador: quien lo tenga puede apuntar o borrar a ese
jugador. Un navegador guarda su cookie solo para la dirección de este servidor, así que
ninguna exportación ni copia de seguridad lleva este archivo y una importación lo deja como está.

## Tablas de mensajes (opcional)

Todo mensaje que lee la gente sale de una tabla `<locale>.json`, un objeto JSON plano de
claves y textos, incluida en PyBall. Para cambiar un texto o añadir un locale como `es_AR`,
pon un archivo con ese nombre en la carpeta de su consumidor. Se superpone a la tabla
incluida del mismo nombre, clave a clave, así que solo lleva las claves que cambia; un
locale que no está incluido añade una tabla propia (la búsqueda es `en`, luego el idioma,
luego el locale exacto).

| Consumidor | Carpeta |
|---|---|
| El núcleo: el resumen pegado, los manifiestos, la imagen de estadísticas y los nombres de equipo de las páginas | `data/lang/core/` |
| `/manage`, `/match` y `/signup` | `data/lang/web/` |
| `telegram`, `siesta`, `activity` | `data/plugins/<nombre>/lang/` |

Un archivo del `locale` exacto también silencia el aviso de arranque `no messages for es_AR`.
No se valida nada: una clave que falta se muestra como su nombre, y un archivo que no es un
objeto JSON de textos se avisa y se ignora. Conserva los escapes del texto incluido:
MarkdownV2 en `telegram` y `activity` (`\.`, `\(`), HTML en `siesta` (`<b>`, `&amp;`).
Los cambios se aplican al reiniciar.

Los colores de equipo son los nombres de `team_colors` (`white`, `black`, ...), y cada
consumidor los muestra desde una clave `color.<nombre>` (`color.white` es `blanco` en
`es`). Un color sin clave se muestra con su nombre en inglés.

## Copia de seguridad y restauración

`/manage` exporta e importa `data/` como un `.zip` (ver [docs/pages.es.md](pages.es.md#datos)).
Una importación guarda el `data/` actual en `data/backups/<fecha>.zip` antes de reemplazarlo;
esa carpeta nunca forma parte de una exportación, ni tampoco `signup_claims.json`, que una
importación no toca. Un zip contiene `data/` y un `config.toml`;
bajo `data/` solo se aceptan estos (`players.json`, `legacy_stats.json`,
`events.jsonl`, `meetups/`, `lang/` y `plugins/`).

## `data/legacy_stats.json` (opcional)

Solo hace falta si tu grupo llevaba las asistencias antes de adoptar PyBall y quiere que
ese histórico se sume a las estadísticas de temporada. Que no exista es perfectamente
correcto — PyBall lo trata igual que un archivo vacío:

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

## Documentación relacionada

- [docs/setup.es.md](setup.es.md) — instalar, configurar y ejecutar PyBall.
- [docs/workflow.es.md](workflow.es.md) — el ciclo de vida del partido que registran
  estos archivos.
