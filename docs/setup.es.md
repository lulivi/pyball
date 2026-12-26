# Guía de instalación

🇬🇧 [English](setup.md) | 🇪🇸 Español

Esta guía cubre instalar, configurar y ejecutar PyBall como usuario final. Si quieres
construir PyBall desde el código fuente o contribuir, mira en su lugar la
[guía de contribución](../CONTRIBUTING.es.md).

Esta guía asume Linux con Docker instalado — la forma más simple y probada de
ejecutar PyBall. ¿Vas a instalarlo en un PC con Windows? Sigue esta misma guía tal
cual, pero lee antes [Ejecutar en Windows (WSL2)](#ejecutar-en-windows-wsl2).

¿Sin Docker? PyBall también se distribuye en archivos comprimidos para Linux, Windows y
macOS: ver
[Sin Docker](deployment.es.md#sin-docker).

## 1. Qué ejecuta PyBall

Esta guía ejecuta PyBall desde su imagen Docker, `lulivi/pyball`: el servidor web con
`/manage` y `/match`, más los plugins incluidos, que solo se ejecutan cuando `config.toml` los declara.

Todas las funciones — crear partidos, generar equipos (clásico o triangular), seguir un
partido, cerrar una sesión triangular, ver estadísticas — están disponibles desde
`/manage` y `/match`; Telegram es una capa de conveniencia añadida encima, nunca un
requisito. Activa el plugin
[telegram](plugins/telegram/README.es.md) si quieres que las convocatorias se publiquen
automáticamente en un grupo, con botones para unirse o salir, y comandos de admin desde
Telegram.

## 2. Genera un espacio de trabajo

Elige un directorio vacío para la configuración y los datos de esta instancia, y ejecuta:

```bash
mkdir pyball && cd pyball
docker run --rm --user "$(id -u):$(id -g)" -v "$(pwd):/pyball" lulivi/pyball --bootstrap
```

Esto crea, en el directorio actual:

```
config.toml     # tu configuración — edítalo a continuación
compose.yaml    # definición del servicio de docker compose
.env            # UID/GID/PORT/TAG usados por compose.yaml
README.md       # un enlace corto de vuelta a esta guía
data/           # archivos de datos en JSON (ver docs/data-directory.es.md)
```

`--bootstrap` se niega a ejecutarse si `config.toml`, `compose.yaml` o `.env` ya existen
en el directorio destino, así que es seguro volver a ejecutarlo — no sobrescribirá tu
configuración.

## 3. Configura `config.toml`

Cualquier clave también se puede fijar con una variable de entorno,
`PYBALL_<SECCIÓN>_<CLAVE>` (ej. `PYBALL_CORE_LOCATION`, `PYBALL_ALERTS_TELEGRAM_BOT_TOKEN`) —
útil para mantener secretos fuera de `config.toml` o sobrescribir un valor por
despliegue sin editar el archivo.

### `[pyball.core]`

| Clave | Descripción | Por defecto |
|---|---|---|
| `location` | Ubicación por defecto del partido | *(obligatorio)* |
| `name` | Nombre de la instancia mostrado en la interfaz | *(obligatorio)* |
| `default_week_day` | Día por defecto de los nuevos partidos, de `1` (lunes) a `7` (domingo) | `3` |
| `default_hour` | Hora de inicio por defecto (`HH:MM`) | `20:00` |
| `meetup_capacity` | Jugadores con los que juega un partido nuevo; la capacidad de cada partido se cambia luego desde `/manage` | `10` |
| `display_date_format` | Formato de fecha de los mensajes, de las fechas que muestran `/manage` y `/match` y de la línea de fecha de una convocatoria pegada, que los plugins leen de `GET /api/v1/settings`; una convocatoria pegada lee `%d %m %Y %y %H %M %A %a %B %b` | `%Y-%m-%d %H:%M` |
| `team_colors` | Dos o tres nombres de color: los dos primeros son los equipos del partido clásico, el tercero solo se usa en triangulares (se rellena solo si indicas dos) | `["white", "black", "red"]` |
| `base_url` | URL pública usada para construir el enlace de `/match` | *(obligatorio)* |
| `api_port` | Puerto del servidor HTTP | `8000` |
| `listen_address` | Dirección IP en la que escucha el servidor: `0.0.0.0` es todas las interfaces, `127.0.0.1` solo esta máquina; los plugins llegan al core ahí (loopback si es `0.0.0.0` o `::`) | `0.0.0.0` |
| `locale` | Idioma de los textos que lee la gente: los mensajes de `/manage`, `/match` y los plugins, y los nombres de días y meses que muestran y lee una convocatoria pegada. Cada uno busca `lang/<locale>.json` (`es_AR`), luego el del idioma (`es`), luego `en`, y avisa al arrancar cuando el locale exacto no tiene archivo; `C` y `POSIX` significan `en`. Tus propias tablas van en `data/lang/` ([tablas de mensajes](data-directory.es.md#tablas-de-mensajes-opcional)). Los plugins lo leen de `GET /api/v1/settings` | `en_US.UTF-8` |
| `data_dir` | Directorio para los archivos de datos JSON; una ruta relativa parte de la carpeta de `config.toml` | `data` |
| `match_token` | Token de acceso solo para `/match`, de 8 caracteres o más (ver [Tokens de acceso](#6-tokens-de-acceso)) | *(obligatorio)* |
| `manage_token` | Token de acceso para todo, incluyendo `/manage`, de 32 caracteres o más | *(obligatorio)* |
| `signup_enabled` | `true` enciende la página de apuntarse, `/signup`. Lo cambia el interruptor de `/manage`. Necesita `signup_token`: el núcleo se niega a arrancar sin él | `false` |
| `signup_token` | Token del enlace para apuntarse, de 32 caracteres o más, que se conserva con la página apagada. Lo escribe `/manage` | *(vacío)* |
| `icons_dir` | Directorio de iconos PWA personalizados (opcional); una ruta relativa parte de la carpeta de `config.toml` | *(vacío)* |

Colores de equipo disponibles: `white` `black` `red` `orange` `yellow` `green`
`blue` `purple` `brown`.

`deploy/deploy.sh` envía sus propias notificaciones de despliegue con el token del
bot, el chat y el tema del foro de los secretos de GitHub `DEPLOY_NOTIFY_TOKEN`,
`DEPLOY_NOTIFY_CHAT_ID` y `DEPLOY_NOTIFY_THREAD_ID` — apúntalos al mismo chat y tema
que [`alerts.telegram`](#pyballalertstelegram--alertas). Sin `DEPLOY_NOTIFY_TOKEN`, los despliegues no
envían notificaciones.

`/manage` edita por ti las claves editables, en su pestaña Ajustes: todas las de arriba
salvo `base_url`, `api_port`, `listen_address`, `data_dir`, `icons_dir`, `match_token`, `manage_token`, `signup_enabled` y `signup_token`; ver
[páginas](pages.es.md#ajustes). Al guardar se reescribe `config.toml`, conservando sus
comentarios, y el servidor se reinicia con él.

### `[pyball.alerts.telegram]` — alertas

Los avisos y errores del propio PyBall, incluido un plugin que falla o se reinicia una y
otra vez, llegan a este chat de Telegram. Los envía el núcleo, así que no necesitan ningún
plugin en marcha. La misma alerta se envía como mucho una vez cada 10 minutos, y la
siguiente indica cuántas repeticiones omitió, así que un plugin que falla en bucle no
inunda el chat. La alerta de un plugin dice cómo terminó, su código de salida o la señal
que lo detuvo, y tras un fallo repite sus últimas líneas de salida. PyBall también avisa
ahí cuando arranca y cuando se detiene. Sin la sección, o con `chat_id = 0`, las alertas
están desactivadas y PyBall lo indica en su log de arranque. Las variables de entorno
siguen `PYBALL_ALERTS_TELEGRAM_<CLAVE>`.

| Clave | Descripción | Requerido |
|---|---|---|
| `bot_token` | Token del bot que envía las alertas; puede ser el mismo bot que el del plugin telegram | Si se fija `chat_id` |
| `chat_id` | Chat que recibe las alertas (negativo para grupos; `0` / omitir para desactivar) | No |
| `message_thread_id` | Hilo de foro para las alertas (vacío = ninguno) | No |
| `api_url` | URL de la Bot API a la que se envían las alertas; cámbiala solo para un servidor propio de la Bot API (por defecto `https://api.telegram.org`) | No |

### `[pyball.plugins.<nombre>]` — plugins opcionales

Una tabla por plugin, con su nombre (ver [Plugins](#8-plugins)). Estas tablas no admiten variables de entorno.

| Clave | Descripción | Obligatorio |
|---|---|---|
| `command` | Programa y argumentos que arrancan el plugin, ejecutado desde el espacio de trabajo, p. ej. `["./plugins/example-plugin", "--verbose"]` | **Sí** |
| `scopes` | Lo que el plugin puede hacer con la API de plugins: cualquiera de `players:read`, `players:write`, `meetups:read` (incluye el flujo de eventos), `meetups:write` | No (ninguno) |
| `enabled` | `false` apaga el plugin: el núcleo no lo arranca y conserva su tabla. El interruptor del plugin en `/manage` lo cambia | No (`true`) |

Cualquier otra clave de la tabla es un ajuste propio del plugin: cada plugin incluido
documenta las suyas, p. ej. [siesta](plugins/siesta/README.es.md#actívalo). `/manage` las
edita, en un formulario o como TOML
([esquema de ajustes](plugins/README.es.md#esquema-de-ajustes)), salvo las claves que
guardan un token.

## 4. Arranca la aplicación

```bash
docker compose up -d
docker compose logs -f
```

Una vez en marcha, abre `http://<host>:<PORT>/manage` en un navegador (el puerto es el
que hayas puesto en `.env`).

## 5. `/manage` frente a `/match`

La interfaz web de PyBall son dos páginas, y una tercera apagada por defecto:

- **`/manage`** — la página de administración. Pega una convocatoria, añade/quita
  jugadores, genera equipos (clásico o triangular), edita equipos manualmente,
  regenera, cierra una sesión triangular, y consulta/comparte el resumen del último
  partido terminado.
- **`/match`** — el marcador en directo. Muestra el partido pendiente actual, deja
  registrar goles/asistencias, y finalizar el partido. Pensado para dejarlo abierto en
  un móvil o tablet durante la sesión — carga automáticamente el partido activo en cada
  momento, sin configuración manual una vez superado el aviso de token (abajo).
- **`/signup`** — donde los jugadores se apuntan o se borran ellos mismos, desde un enlace que
  comparte todo el club (ver [páginas](pages.es.md#signup)).

Ver [docs/workflow.es.md](workflow.es.md) para el flujo completo paso a paso.

## 6. Tokens de acceso

`match_token` y `manage_token` deciden quién abre `/match` y `/manage`. El núcleo se niega a
arrancar, y nombra las claves que hay que corregir, salvo que:

- `manage_token` tenga 32 caracteres o más;
- `match_token` tenga 8 o más, para que pueda ser corto y teclearse en una tablet;
- `signup_token` tenga 32 o más, si está puesto. Lo crea `/manage` al encender la página de apuntarse;
- todos sean distintos;
- solo tengan letras sin acentos, dígitos y `-` `.` `_` `~`, que los enlaces y las cookies llevan tal cual.

Usa un UUID v4 para cada uno, con o sin guiones:

```bash
uuidgen
```

Cómo expongas la aplicación públicamente (proxy inverso,
VPN, túnel, etc.) depende de ti — estos tokens funcionan igual en cualquier caso.

| Ruta | Token requerido |
|---|---|
| `/`, archivos estáticos, manifiestos PWA | Ninguno (siempre público) |
| `/match`, `GET /api/settings`, `GET /api/matches/active`, `POST /api/matches/{date}/result` | `match_token` **o** `manage_token` |
| `/api/v1/*` (la API de plugins) | `Authorization: Bearer` con el token propio de un plugin **o** `manage_token` — ver [Plugins](#8-plugins) |
| `/signup`, `/api/signup/*` | `signup_token`, o la cookie de un nombre reclamado ahí |
| `/manage` y todo lo demás bajo `/api/*` | Solo `manage_token` |

Dale el `match_token` (solo marcador) a un dispositivo que solo deba ver `/match` (ej.
una tablet montada en el campo), y el `manage_token` a los admins. Visitar una URL con `?token=<valor>` una vez valida el
token y guarda una cookie `HttpOnly` que dura un año (también `Secure` cuando `base_url` empieza por `https://`) — no hace falta volver a pasar el
token en ese mismo dispositivo/navegador.

## 7. Actualizar

```bash
docker compose pull
docker compose up -d
```

Fija una versión concreta en vez de seguir siempre `latest` poniendo `TAG=4.13.0` en
`.env`.

## 8. Plugins

Un plugin es un programa opcional y de larga duración que amplía PyBall sin tocar su
código. Algunos vienen incluidos en la imagen de PyBall:
[telegram](plugins/telegram/README.es.md), el bot de Telegram;
[siesta](plugins/siesta/README.es.md), el sorteo justo de quién descansa, que también puede abrir el siguiente partido; y
[activity](plugins/activity/README.es.md), la actividad de las convocatorias. También puedes
añadir los tuyos en la carpeta `plugins/` del espacio de trabajo. Los dos tipos solo se
ejecutan cuando los declaras en
[`[pyball.plugins.<nombre>]`](#pyballpluginsnombre--plugins-opcionales).

Consulta **[docs/plugins/README.es.md](plugins/README.es.md)** para los plugins
incluidos, cómo ejecuta PyBall un plugin, la API de plugins y el flujo de eventos.

## Ejecutar en Windows (WSL2)

Las imágenes Docker de PyBall son contenedores Linux; en Windows, la forma más
simple de ejecutarlas es dentro de WSL2 (Subsistema de Windows para Linux), donde
el resto de esta guía se aplica sin cambios. Para ejecutarlo sin Docker, usa en
su lugar el [archivo comprimido nativo para Windows](deployment.es.md#sin-docker).

1. **Activa WSL2.** Abre PowerShell como Administrador y ejecuta:

   ```powershell
   wsl --install
   ```

   Esto instala WSL2 y una distribución Ubuntu por defecto. Reinicia si se te pide.

2. **Instala [Docker Desktop para Windows](https://www.docker.com/products/docker-desktop/).**
   Su instalador detecta WSL2 y activa la integración por defecto — no hace falta
   instalar Docker Engine a mano dentro de la distribución.

3. **Abre la app "Ubuntu"** desde el menú Inicio — es una terminal WSL2 normal.
   Docker Desktop comparte su daemon con ella, así que todos los comandos
   `docker`/`docker compose` de esta guía funcionan tal cual desde aquí, empezando
   en [el paso 2, "Genera un espacio de trabajo"](#2-genera-un-espacio-de-trabajo).

4. Si la aplicación necesita seguir accesible (p. ej. durante un partido),
   desactiva la suspensión de Windows durante ese tiempo: Configuración → Sistema →
   Pantalla y suspensión.

Consulta [docs/deployment.es.md](deployment.es.md) para exponer esta instancia
fuera de la red local del PC.

## Siguientes pasos

- [docs/workflow.es.md](workflow.es.md) — el ciclo de vida completo de un partido: crear
  el partido, generar equipos, los formatos clásico y triangular, seguir el marcador, y
  estadísticas.
- [docs/data-directory.es.md](data-directory.es.md) — qué hay dentro de `data/`, y el
  formato JSON de cada archivo.
- [docs/deployment.es.md](deployment.es.md) — cómo exponer tu instancia fuera de tu
  red local (¿sin VPS? mira la opción de ngrok puntual).
