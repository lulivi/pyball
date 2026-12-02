# Guía de desarrollo

🇬🇧 [English](development.md) | 🇪🇸 Español

Cómo está organizado el código de PyBall: sus capas, cómo arranca el proceso y los
plugins que aloja. Para preparar un entorno de desarrollo, ejecutar las
comprobaciones y las convenciones de commits y pull requests, consulta
[CONTRIBUTING.es.md](../CONTRIBUTING.es.md).

## Capas

La imagen ejecuta el núcleo en Rust, `core/` (ver [Núcleo en Rust](#núcleo-en-rust)).
`pyball/` es el núcleo de Python: ninguna peña lo ejecuta, y se mantiene como segunda
implementación contra la que corre la suite de contrato hasta que se elimine. Esta sección,
[Arranque](#arranque) y las clases que nombra [Plugins](#plugins) lo describen.

Sigue una arquitectura limpia con límites de capa estrictos:

```
pyball/
├── domain/            # Modelos e interfaces de repositorio — no depende de otra capa
│   ├── player/
│   └── meetup/        #   Meetup, Match, Team, ... y las reglas de ronda del triangular
├── application/       # Casos de uso — un archivo por acción, con repositorios inyectados
│   ├── player/
│   └── meetup/        #   create_meetup, create_teams, finish_match, close_meetup, ...
├── infrastructure/    # Implementaciones concretas de las interfaces del dominio
│   ├── persistence/   #   Repositorios JSON
│   ├── images/        #   Renderizado de la imagen de estadísticas (WeasyPrint + Jinja2)
│   ├── plugins/       #   API de plugins (/api/v1), registro de eventos, credenciales, supervisor
│   ├── alerts.py      #   Avisos y errores del núcleo enviados al chat de alertas
│   └── http/          #   App FastAPI, rutas, autenticación por token
├── cmd/               # El punto de entrada, run_pyball.py — el Composition Root
├── templates/         # Los archivos que escribe --bootstrap, compartidos con el núcleo en Rust
└── settings.py        # AppSettings y el cargador de config.toml
```

- `domain/` no importa nada de las otras capas.
- `application/` contiene un caso de uso por archivo. Las piezas compartidas de la
  aplicación están en su nivel superior: `bootstrap.py`, el contenedor de dependencias, la
  interfaz `MatchNotifier` e `init_workspace.py` (el generador del espacio de trabajo de
  `--bootstrap`).
- `templates/` contiene los archivos que escribe `--bootstrap` (`config.toml`,
  `compose.yaml`, `README.md`), que leen los dos núcleos.

Fuera de `pyball/`:

- `docs/` — documentación para el usuario, en inglés y español.
- `plugins/` — los plugins incluidos, una carpeta cada uno (ver [Plugins incluidos](#plugins-incluidos)).
- `clients/` — los clientes de la API de plugins que comparten los plugins incluidos, uno por
  lenguaje; ninguno es un plugin.
- `web/` — las páginas `/manage` y `/match`, su service worker e iconos: HTML y JavaScript
  sin más, sin paso de compilación, que sirven los dos núcleos.
- `core/` — el núcleo en Rust, el que ejecuta la imagen (ver [Núcleo en Rust](#núcleo-en-rust)).
- `contract/` — la suite de contrato que pasan los dos núcleos (ver
  [Suite de contrato](#suite-de-contrato)).

## Arranque

`bootstrap_core()` (en `application/bootstrap.py`) carga `AppSettings`, configura los
logs, fija el locale y construye el contenedor de dependencias. `cmd/run_pyball.py` es el
Composition Root: llama a `bootstrap_core()`, conecta los componentes de infraestructura
y gestiona el apagado ordenado: los plugins arrancan cuando el servidor HTTP ya acepta
conexiones, y se paran primero, antes de cerrar los flujos de eventos y salir del
servidor.

`pyball --bootstrap` solo genera un espacio de trabajo de despliegue (`config.toml`,
`compose.yaml`, `.env`, ...) y termina. Nunca toca una aplicación en marcha.

## Un servidor

`pyball` siempre sirve `/manage` y `/match`. Toda integración, Telegram incluido, es un
plugin. Todas las funciones son accesibles solo con `/manage` y `/match`. Telegram es una
capa de comodidad sobre los mismos casos de uso, nunca un requisito: un administrador
siempre puede añadir, quitar o mover a un jugador entre equipos desde `/manage`, sin
ningún plugin en marcha.

## Plugins

Un plugin es un programa aparte, en cualquier lenguaje, declarado en
`[pyball.plugins.<nombre>]`. PyBall los aloja así:

- `PluginSupervisor` ejecuta cada uno como proceso hijo, lo reinicia con espera
  creciente cuando termina y lo para al apagar.
- `PluginCredentials` da a cada plugin un token bearer aleatorio en cada arranque,
  limitado a los permisos (scopes) que declara.
- `create_plugin_api()` sirve el contrato en `/api/v1`, una subaplicación FastAPI con su
  propio esquema OpenAPI. Sus rutas devuelven los modelos de `plugins/schemas.py`,
  separados de los presenters que usa `/manage`, así cada uno puede cambiar por su lado.
- `EventLogNotifier` escribe cada evento de `MatchNotifier` en `data/events.jsonl`, y
  `GET /api/v1/events` sirve ese registro como server-sent events.

`plugins/schemas.py` y las rutas de `/api/v1` son el contrato de plugins, guardado en el
repositorio como `plugins/openapi.json`. Un cambio en cualquiera de ellos ejecuta
`make openapi` para regenerar ese fichero y actualiza los plugins que lo usan y
`docs/plugins/README.es.md`, todo en el mismo cambio; un test unitario falla mientras el
fichero guardado difiera de lo que sirve `create_plugin_api()`.

### Plugins incluidos

Un plugin incluido vive en `plugins/<nombre>/` en la raíz del repositorio, en cualquier
lenguaje, y usa solo la API de plugins, como cualquier otro plugin. Cada uno:

- tiene un `Makefile` con un objetivo `check` (su comprobación de formato, lint y tests,
  que falla ante cualquier error) y un objetivo `build` (una compilación release, para
  desarrollo local). Los `make plugins-check` y `make plugins-build` de la raíz los
  ejecutan para cada plugin, y el job `plugins` de la CI ejecuta `make plugins-check` en
  la imagen de CI, que lleva la herramienta de cada plugin;
- tiene su propia etapa en `docker/Dockerfile`, que lo instala en las dos imágenes fuera
  de `/pyball/plugins`, la carpeta que monta encima el espacio de trabajo: un binario va
  a `/usr/local/bin/<nombre>`, así `command = ["<nombre>", ...]` lo encuentra;
- comprueba, en su objetivo `check`, cada llamada que hace contra
  `plugins/openapi.json`: cada ruta que llama, los campos que lee con sus tipos y los
  cuerpos que envía;
- se documenta en `docs/plugins/<nombre>/README.es.md` (EN/ES) y aparece en
  `docs/plugins/README.es.md`.

`siesta` y `activity` están escritos en Rust: cada `rust-toolchain.toml` fija la misma
versión de Rust, y `docker/Dockerfile.ci` y sus etapas de `docker/Dockerfile` la usan también.
`telegram` está escrito en Python: su etapa lo instala con sus dependencias fijadas en su
propio venv, `/opt/telegram`, enlazado como `/usr/local/bin/telegram`: el único Python de la
imagen.

Un plugin en Rust habla con PyBall a través de `clients/pyball-client-rs`, una dependencia por
ruta: el cliente de la API de plugins y su flujo de eventos, la tabla `endpoints!` por la
que pasa cada llamada, la comprobación de esas llamadas contra `plugins/openapi.json`, y
el entorno, la tabla de `config.toml` y la carpeta `data/plugins/<nombre>/` de un plugin.
Cada plugin define sus propios tipos, solo con los campos que lee. `clients/pyball-client-rs`
tiene los mismos objetivos `check` y `build` y la misma versión de Rust, y la etapa de
`docker/Dockerfile` de cada plugin que lo usa también lo copia.

Un plugin en Python habla con PyBall a través de `clients/pyball-client-py`, una
dependencia por ruta de uv con las mismas piezas: un `Api` asíncrono sobre httpx y su flujo
de eventos, los `Endpoint` por los que pasa cada llamada, `contract.check_endpoints` contra
`plugins/openapi.json`, y las utilidades de `pyball_client.plugin`. Cada plugin define sus
propios modelos de pydantic, solo con los campos que lee. Su objetivo `check` ejecuta
black, isort, mypy, pylint y pytest.

## Suite de contrato

`contract/` es la comprobación permanente del contrato público del núcleo: un crate de
Rust con tests de caja negra que solo ven un núcleo a través de `/api/v1`, de la API de
páginas `/api/*` que llaman `/manage` y `/match`, y de sus ficheros de `data/`, de modo
que los mismos tests valen para cualquier núcleo, esté en el lenguaje que esté (ver [ADR
0001](adr/0001-rust-core-behind-contract-suite.es.md)).

- Cada test arranca su propio núcleo sobre un workspace temporal: `data/` copiado de
  `contract/fixtures/club`, y un `config.toml` con un `api_port` libre y un token de manage
  nuevo. `PYBALL_CORE_CMD` es el comando de shell que lo arranca, ejecutado en el
  workspace; por defecto es el núcleo de Python, `uv run --project <repo> pyball`, y un
  binario se indica por su ruta absoluta. `Core::start_with_events` escribe antes
  `data/events.jsonl`, y `Core::start_with_env` da variables de entorno al núcleo, como un
  `PYBALL_CORE_*` que sobrescribe la configuración; el `config.toml` de la suite pone
  `locale = "en_US.UTF-8"`. `Core::write_data` escribe un fichero de `data/`, para un
  estado que las rutas de un área no pueden crear.
- Cada respuesta de `/api/v1`, correcta o de error, se valida contra el esquema que
  `plugins/openapi.json` documenta para su código, y un código que no documenta hace
  fallar el test. La API de páginas no tiene esquema: `Core::page` la llama con la cookie
  de manage, y sus tests comparan las respuestas enteras.
- Tras cada escritura, los tests leen los ficheros que guarda el núcleo:
  `data/players.json`, `data/meetups/*.json` y `data/events.jsonl`.
- Cada área es una feature de Cargo, todas activas por defecto: `core` (ajustes, tokens
  bearer, `openapi.json` y el stream de eventos sobre un log dado), `players`, `meetups`,
  `teams`, `matches`, `stats`, `events`, `plugins` (arrancar, reiniciar y detener los
  plugins declarados, y sus tokens), `alerts` (envíos a una Bot API de pega,
  `FakeTelegram`) y `pages` (el health check `/`, `/match`, `/manage`, el service worker,
  los manifiestos y los ficheros de `web/`, con los iconos sustituidos por `icons_dir`).
  Un núcleo que implementa solo algunas áreas ejecuta esas:
  `cargo test --no-default-features --features core`.

`make contract` compila el núcleo en Rust y ejecuta contra él la comprobación de formato,
el lint y todas las áreas; `make contract-py` ejecuta la suite entera contra el núcleo de
Python. Los jobs `contract` y `contract-py` de CI las ejecutan. Un cambio en `/api/v1`, en
la API de páginas o en los formatos de `data/` actualiza estos tests en el mismo cambio.

## Núcleo en Rust

`core/` es el crate `pyball`, el núcleo que ejecuta la imagen (ver
[ADR 0001](adr/0001-rust-core-behind-contract-suite.es.md)). Lee el mismo
`config.toml`, es dueño de los mismos ficheros de `data/` y responde la misma `/api/v1`:

- `config.rs` carga `config.toml`, con sus valores por defecto y variables de entorno;
  `bootstrap.rs` es `--bootstrap`, que escribe `pyball/templates/`.
- `data.rs` lee y escribe `players.json`, `meetups/*.json` y `legacy_stats.json`, cada
  actualización de `players.json` bajo un cerrojo y cada cambio de `meetups/` bajo otro,
  que dura hasta registrar su evento; `events.rs` es `events.jsonl` y sus suscriptores en
  vivo.
- `api.rs` es `/api/v1`, sus scopes de bearer y el token aleatorio de cada plugin;
  `pages.rs` los tokens de las páginas `/manage` y `/match`; `web.rs` sirve `web/`,
  incluido en el binario, y los manifiestos; `server.rs` los conecta y sirve hasta SIGINT
  o SIGTERM.
- `VERSION`, en `lib.rs`, es `PYBALL_VERSION` al compilar, que la construcción de la
  imagen fija a la release; `/sw.js` nombra su caché con ella. Sin fijar, es `0.0.0`.
- `plugins.rs` ejecuta los plugins declarados: los arranca, reinicia y detiene como
  `PluginSupervisor`; `alerts.rs` es una capa de `tracing` que envía los avisos y errores
  del núcleo al chat de alertas desde un hilo propio.

Cada área de la suite de contrato tiene su carpeta: `mod.rs` guarda sus reglas y rutas, y
`page.rs`, en un área que también tiene rutas de `/api/v1`, sus rutas de la API de páginas:

- `players/` es `/api/players` de la API de páginas; `players/fuzzy.rs` empareja un nombre
  escrito con un jugador, un port de `get_close_matches` de difflib.
- `meetups/` guarda las reglas de un partido, los eventos que registran sus cambios,
  `/api/v1/meetups` y `/api/meetup/*` de la API de páginas; `meetups/callup.rs` lee los
  jugadores y la fecha de una convocatoria pegada.
- `teams/` fija los equipos de un partido, los hace con el algoritmo aleatorio, elige la
  siguiente ronda de un triangular, y sirve `/api/v1/meetups/{id}/lineup` y
  `/api/meetup/*-teams` de la API de páginas; `teams/balanced.rs` es el algoritmo
  equilibrado.
- `matches/` lee los goles de un resultado, escribe el resumen de un partido terminado, y
  sirve `/api/v1/meetups/{id}/summary` y `/api/match/*` de la API de páginas.
- `stats/` cuenta las estadísticas de la temporada y de siempre a fecha de un partido, y
  sirve `/api/v1/stats`, `/api/v1/stats.png` y `/api/match/{date}/stats.png` de la API de
  páginas; `stats/image.rs` dibuja la imagen como SVG y la rasteriza con resvg, en la Noto
  Sans incluida en `core/assets/fonts/`, con las fuentes del sistema para sus emojis.

Guardar un fichero escribe los mismos bytes que el núcleo de Python.
`core/tests/fixtures/data/` tiene un fichero de cada forma, y `expected/` a su lado lo que
el núcleo de Python escribe al guardarlos de nuevo, generado con
`uv run python core/tests/fixtures/regenerate.py`; un test de pytest comprueba que sigue
siendo lo que escribe Python, y el test de ida y vuelta de Rust se compara con él. Para
comprobar los ficheros reales de una peña, copia el `data/` de una copia de seguridad en
una carpeta vacía, ejecuta `regenerate.py <carpeta>` y luego
`PYBALL_ROUNDTRIP_DIR=<carpeta> cargo test --test roundtrip -- --ignored` en `core/`.

`make core` ejecuta su comprobación de formato, lint y tests, igual que el job `core` de
CI.

## Formatos de partido

Un partido tiene 2 o 3 equipos. Con 2 equipos es un único partido clásico, que se cierra
con su propio resultado. Con 3 equipos es un triangular: el dominio calcula cada
siguiente emparejamiento según un reglamento fijo, y el partido sigue abierto entre
rondas hasta que se cierra explícitamente. Consulta [workflow.es.md](workflow.es.md) para
las reglas completas y el ciclo de vida.
