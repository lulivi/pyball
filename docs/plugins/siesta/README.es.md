# siesta

🇬🇧 [English](README.md) | 🇪🇸 Español

siesta decide, de forma justa, quién descansa cuando se apuntan más jugadores de los que
caben en un partido, hace los equipos y abre el siguiente partido cuando termina uno. Es
un [plugin incluido](../README.es.md#plugins-incluidos): la imagen de PyBall lo trae y se
ejecuta en cuanto lo declaras.

## La regla

Los jugadores se ordenan por cuántas veces han descansado ya, de menos a más, con un
orden aleatorio entre iguales. Los primeros que hagan falta descansan y suman +1 en la
lista de siesta.

Así, un fijo que ya descansó queda protegido hasta que todos los demás apuntados esa
semana hayan descansado las mismas veces. Cuando todos están igualados es un sorteo
aleatorio, pero los contadores nunca se reinician. Un fijo nuevo en la lista empieza en
el contador más bajo del momento, para que no descanse semana tras semana hasta
alcanzar a los demás. La lista solo muestra a los jugadores `regular`.

## El sorteo semanal

Con `weekday` y `time` definidos, a esa hora siesta sortea sobre el partido activo, según
su capacidad; sin ellos solo sortea cuando ejecutas `siesta draw`:

- **Más apuntados que la capacidad:** el exceso descansa según la regla, y el resto
  tiene sus equipos.
- **Justo la capacidad:** nadie descansa; se hacen los equipos (los hechos a mano se
  mantienen).
- **Menos que la capacidad:** siesta abre la búsqueda de suplentes. Cuando la búsqueda
  se cierra con la convocatoria llena, siesta hace los equipos; nadie tiene que ejecutar
  nada.

Cada sorteo se publica en Telegram: quién descansa, los equipos y la lista de siesta.

Un partido se sortea como mucho una vez. Si PyBall o siesta estaban parados a la hora
programada, el sorteo se hace cuando siesta vuelve a arrancar; nunca se hace dos veces.
En el primer arranque siesta solo recuerda la última hora programada, así que
instalarlo nunca sortea en el momento: para eso está `siesta draw`. Un partido creado
después de la hora programada espera a la siguiente.

## El siguiente partido

Con `meetup_weekday` y `meetup_time` definidos, cuando un partido termina, finalizado en
`/match` o cerrado desde `/manage`, siesta abre el siguiente, salvo que ya haya otro activo: un partido vacío el próximo `meetup_weekday`
a la hora `meetup_time`, nunca el mismo día, en la ubicación y con la capacidad del club.
La convocatoria de Telegram y el feed de actividad lo anuncian como cualquier partido
nuevo.

## Actívalo

Añade su tabla a `config.toml` y reinicia PyBall:

```toml
[pyball.plugins.siesta]
command = ["siesta", "run"]
scopes = ["players:read", "meetups:read", "meetups:write"]
weekday = "monday"
time = "10:00"
meetup_weekday = "wednesday"
meetup_time = "20:00"

[pyball.plugins.siesta.telegram]
bot_token = "123456789:ABCdefGHIjklMNOpqrsTUVwxyz"
chat_id = -1001234567890
```

| Clave | Descripción | Por defecto |
|---|---|---|
| `command`, `scopes` | Como arriba: cómo lo arranca PyBall y qué puede hacer | — |
| `weekday` | Día del sorteo, en inglés: `monday` ... `sunday`; se define junto con `time` | ninguno: sin sorteo programado |
| `time` | Hora del sorteo, `HH:MM` | ninguna |
| `timezone` | Zona horaria de `weekday` y `time`, y del día desde el que cuenta `meetup_weekday`, un nombre IANA | `Europe/Madrid` |
| `meetup_weekday` | Día del partido que siesta abre cuando termina uno, en inglés; se define junto con `meetup_time` | ninguno: no abre partidos |
| `meetup_time` | Hora de inicio de ese partido, `HH:MM`, en la hora local de PyBall | ninguna |
| `team_algorithm` | Cómo se hacen los equipos: `balanceado` o `random` | `balanceado` |
| `telegram.bot_token` | Bot que publica el sorteo; puede ser el mismo bot que el de PyBall | ninguno; obligatorio con un `chat_id` |
| `telegram.chat_id` | Chat del sorteo (negativo para grupos; `0` = ninguno) | ninguno |
| `telegram.message_thread_id` | Tema del foro para el sorteo (`0` o vacío = el chat principal) | ninguno |

Sin `telegram.chat_id`, el mensaje va al log de PyBall. Estas
claves no admiten variables de entorno.

## Comandos

Además de `run`, que arranca PyBall, siesta tiene comandos para ejecutar a mano dentro
del contenedor, desde el espacio de trabajo. Hablan con la API de plugins con el
`manage_token`, así que tiene que estar definido en `config.toml`:

```bash
docker compose exec -e PYBALL_API_TOKEN=<manage_token> pyball siesta status
```

Si `api_port` no es `8000`, pasa también `-e PYBALL_API_URL=http://127.0.0.1:<api_port>/api/v1`.

| Comando | Qué hace |
|---|---|
| `status` | Muestra la lista de siesta y el último sorteo. |
| `draw [--dry-run]` | Sortea ahora sobre el partido activo. `--dry-run` muestra el mensaje y no cambia nada. |
| `reinstate <jugador> --instead-of <quién>` | Alguien se baja: `<quién>` sale del partido y `<jugador>`, que se había quedado fuera, ocupa su sitio y recupera su +1. Se rehacen los equipos y se avisa al grupo. Omite `--instead-of` si el que se baja ya no está. |
| `set <jugador> <n>` | Fija a mano el contador de un fijo. |

Los nombres se reconocen sin importar mayúsculas ni tildes, y basta con un comienzo de
nombre que no se repita (`reinstate ivan --instead-of jose m`).

## Sus datos

siesta guarda su lista en `data/plugins/siesta/state.json`: el contador de cada fijo,
todos los sorteos y la última hora programada que atendió.
`data/plugins/siesta/last_event_id` guarda por dónde iba en el flujo de eventos. Los dos
solo guardan IDs de jugadores y partidos; los nombres vienen siempre de PyBall, así que renombrar a
un jugador no cambia nada.
