# Guía de desarrollo

🇬🇧 [English](development.md) | 🇪🇸 Español

Cómo está organizado el código de PyBall: sus capas, cómo arranca el proceso y los
plugins que aloja. Para preparar un entorno de desarrollo, ejecutar las
comprobaciones y las convenciones de commits y pull requests, consulta
[CONTRIBUTING.es.md](../CONTRIBUTING.es.md).

## Estructura

- `core/` — el núcleo, un crate de Rust (ver [Núcleo](#núcleo)).
- `web/` — las páginas `/manage`, `/match` y `/signup`, su service worker e iconos: HTML y JavaScript
  sin más, sin paso de compilación, incluidos en el núcleo. `web/tests/` guarda sus tests
  de Vitest (ver [Tests web](#tests-web)), que `make web` y el job `web` de la CI
  ejecutan sobre jsdom; ellos, `package.json`, `node_modules` y `openapi.json`, el esquema
  de la API de páginas, quedan fuera del binario
  del núcleo.
- `apps/android/` — la app de Android (ver [App de Android](#app-de-android)).
- `plugins/` — los plugins incluidos, una carpeta cada uno (ver
  [Plugins incluidos](#plugins-incluidos)), y `openapi.json`, el contrato de plugins.
- `clients/` — los clientes de la API de plugins que comparten los plugins incluidos, uno por
  lenguaje; ninguno es un plugin.
- `scripts/` — los scripts de build, comprobación y smoke que ejecutan el `Makefile` y la CI.
- `templates/` — lo que reciben los usuarios: el `config.toml` de ejemplo, el `compose.yaml`
  y el README del workspace de Docker, y el README del archivo comprimido de la release. El `--bootstrap`
  de la imagen, `docker/bootstrap-pyball.sh`, escribe con ellos el workspace de Docker.
- `deploy/` y `docker/` — el despliegue, las imágenes, el Caddy y el `funnelbot` compartidos, este
  un crate de Rust en `deploy/funnelbot/`
  (ver [deployment.es.md](deployment.es.md)).
- `docs/` — documentación para el usuario, en inglés y español.

## Arranque

`main.rs` lee los argumentos, carga `config.toml`, arranca el envío al chat de alertas y
los logs, y ejecuta `server::run`. Los plugins arrancan cuando el servidor HTTP ya acepta
conexiones, y se paran primero con Ctrl+C, SIGTERM o, en Windows, al cerrar la consola,
antes de cerrar los flujos de eventos y salir del servidor.

Una recarga (`server::Reload::trigger`, que llama guardar los ajustes desde `/manage`) vuelve a leer `config.toml`, para el
servidor y los plugins y los arranca de nuevo con ella, conservando el socket que escucha
cuando la dirección no cambia. Un archivo que no carga, o un puerto que no se puede abrir,
mantiene la configuración anterior en marcha y devuelve el error.

## Un servidor

`pyball` siempre sirve `/manage` y `/match`. Toda integración, Telegram incluido, es un
plugin. Todas las funciones son accesibles solo con `/manage` y `/match`. Telegram es una
capa de comodidad sobre los mismos casos de uso, nunca un requisito: un administrador
siempre puede añadir, quitar o mover a un jugador entre equipos desde `/manage`, sin
ningún plugin en marcha.

## Plugins

Un plugin es un programa aparte, en cualquier lenguaje, declarado en
`[pyball.plugins.<nombre>]`. PyBall los aloja así:

- `plugins.rs` ejecuta cada uno como proceso hijo, lo reinicia con espera creciente
  cuando termina y lo para al apagar.
- `api.rs` da a cada plugin un token bearer aleatorio en cada arranque, limitado a los
  permisos (scopes) que declara, y sirve el contrato en `/api/v1`. Sus respuestas son
  tipos propios, separados de la API de páginas que usa `/manage`, así cada una puede
  cambiar por su lado.
- `events.rs` añade cada cambio a `data/events.jsonl`, y `GET /api/v1/events` sirve ese
  registro como server-sent events.

`plugins/openapi.json` es el contrato de plugins, escrito a mano. Un cambio en `/api/v1`
lo actualiza, junto con los plugins que lo usan y `docs/plugins/README.es.md`, todo en el
mismo cambio; la suite de contrato falla con una respuesta que el fichero no describe.

`web/openapi.json` documenta la API de páginas `/api/*`, también escrito a mano. No tiene
versión ni forma parte del contrato de plugins, y el núcleo no lo sirve. Un cambio en una
ruta o respuesta de la API de páginas lo actualiza en el mismo cambio. Cada objeto cierra
con `unevaluatedProperties: false`, así que la suite de contrato también falla con un
campo de respuesta que no lista.

El núcleo nunca redacta un error. Una negativa es un `code` y unos `params` (`ErrorOut`), y
el enum `code` los lista en los dos esquemas, que deben ser idénticos. Un código nuevo se
añade a ese enum en ambos ficheros, al `ApiError` que lo envía y a `TEXTS` en
`web/js/errors.js`, el texto en inglés de cada código; un test de Vitest falla si un código
no tiene el suyo. Telegram y los demás plugins redactan en su idioma los códigos que muestran.

### Plugins incluidos

Un plugin incluido vive en `plugins/<nombre>/` en la raíz del repositorio, en cualquier
lenguaje, y usa solo la API de plugins, como cualquier otro plugin. Cada uno:

- tiene un `Makefile` con un objetivo `check` (su comprobación de formato, lint y tests,
  que falla ante cualquier error) y un objetivo `build` (una compilación release, para
  desarrollo local). Los `make plugins-check` y `make plugins-build` de la raíz los
  ejecutan para cada plugin, y el job `plugins` de la CI ejecuta `make plugins-check` en
  la imagen de CI, que lleva la herramienta de cada plugin;
- aparece en `scripts/dist.sh`, que lo compila para la imagen y los archivos comprimidos de la release,
  y en `scripts/smoke_archive.sh` (ver [Archivos comprimidos de la release](#archivos-comprimidos-de-la-release)). La
  imagen lo instala fuera de `/pyball/plugins`, la carpeta que monta encima el espacio de
  trabajo: un binario va a `/usr/local/bin/<nombre>`, así `command = ["<nombre>", ...]` lo
  encuentra;
- comprueba, en su objetivo `check`, cada llamada que hace contra
  `plugins/openapi.json`: cada ruta que llama, los campos que lee con sus tipos y los
  cuerpos que envía;
- describe sus ajustes en `settings.json`, su
  [esquema de ajustes](plugins/README.es.md#esquema-de-ajustes), listado en
  `core/src/schema.rs`, que lo incluye en el núcleo; los nombres de sus campos son
  `manage.plugin.<name>.<key>` en `web/lang/`;
- escribe sus mensajes desde sus propias tablas `lang/<locale>.json` (`en` y `es`), que
  busca por el `locale` del club de `GET /api/v1/settings`: el archivo del locale, luego el
  de su idioma, luego el inglés, clave a clave, avisando una vez al arrancar si el locale
  exacto no tiene, y superpone los archivos del club de `data/plugins/<nombre>/lang/` a cada
  uno; un plugin en Rust incluye sus tablas en el binario y las carga con
  `pyball_client::Messages`;
- se documenta en `docs/plugins/<nombre>/README.es.md` (EN/ES) y aparece en
  `docs/plugins/README.es.md`.

`siesta`, `activity` y `telegram` están escritos en Rust. Cada carpeta de Rust compila con la
versión que fija el `rust-toolchain.toml` de la raíz, y su `Makefile` incluye `rust.mk`, que
tiene el objetivo `check`. La imagen no lleva Python: sus binarios son estáticos y solo añade
fontconfig, la fuente de emojis que usan los títulos de sección de la imagen de
estadísticas y `setpriv` para el entrypoint.

Un plugin en Rust habla con PyBall a través de `clients/pyball-client-rs`, una dependencia por
ruta: el cliente de la API de plugins y su flujo de eventos, la tabla `endpoints!` por la
que pasa cada llamada, la comprobación de esas llamadas contra `plugins/openapi.json`, y
el entorno, la tabla de `config.toml` y la carpeta `data/plugins/<nombre>/` de un plugin.
Cada plugin define sus propios tipos, solo con los campos que lee. `clients/pyball-client-rs`
tiene los mismos objetivos `check` y `build`.

## Suite de contrato

`core/tests/contract/` es la comprobación permanente del contrato público del núcleo: un
test de integración del crate `pyball`, con tests de caja negra que solo ven el binario
del núcleo a través de `/api/v1`, de la API de páginas `/api/*` que llaman `/manage` y
`/match`, y de sus ficheros de `data/`. Nunca llaman al código del crate (ver [ADR
0003](adr/0003-contract-suite-in-core.es.md)). La suite solo se ejecuta en Linux.

- Cada test arranca su propio núcleo sobre un workspace temporal: `data/` copiado de
  `core/tests/contract/fixtures/club`, y un `config.toml` con un `api_port` libre y un
  token de manage nuevo. Ejecuta el binario del crate, `CARGO_BIN_EXE_pyball`, en el
  workspace. `Core::start_with_events` escribe antes
  `data/events.jsonl`, y `Core::start_with_env` da variables de entorno al núcleo, como un
  `PYBALL_CORE_*` que sobrescribe la configuración; el `config.toml` de la suite pone
  `locale = "en_US.UTF-8"`. `Core::write_data` escribe un fichero de `data/`, para un
  estado que las rutas de un área no pueden crear.
- Cada respuesta de `/api/v1`, correcta o de error, se valida contra el esquema que
  `plugins/openapi.json` documenta para su código, y un código que no documenta hace
  fallar el test. `Core::page` llama a la API de páginas con la cookie de manage y valida
  cada respuesta igual contra `web/openapi.json`, por la plantilla de ruta que casa con su
  ruta.
- Tras cada escritura, los tests leen los ficheros que guarda el núcleo:
  `data/players.json`, `data/meetups/*.json` y `data/events.jsonl`.
- Cada área es un módulo de `core/tests/contract/`, junto a `harness.rs`, el `Core` que
  manejan los tests: `basics` (ajustes, para los plugins y para las páginas, tokens bearer,
  `openapi.json` y el stream de eventos sobre un log dado), `players`, `meetups`, `teams`,
  `matches`, `stats`, `events`, `plugins` (arrancar, reiniciar y detener los plugins declarados, y sus tokens), `alerts` (envíos a una Bot API
  de pega, `FakeTelegram`), `signup` (la página de apuntarse, su enlace y los nombres reclamados) y
  `pages` (el health check `/`, `/match`, `/manage`, el service worker, los manifiestos y
  los ficheros de `web/`, con los iconos sustituidos por `icons_dir`).

`cargo test` en `core/` ejecuta la suite con el resto de tests del núcleo, así que
`make core`, el job `core` de CI y `cargo llvm-cov` la incluyen. Un cambio en `/api/v1`, en
la API de páginas o en los formatos de `data/` actualiza estos tests en el mismo cambio.
Cada test para su núcleo con SIGTERM y falla si 10 s después sigue en marcha: un núcleo
matado pierde lo que escribe al salir, su cobertura incluida.

`make core` ejecuta los tests con `cargo llvm-cov` y después `cargo crap --fail-above` sobre
la cobertura que escriben: falla con cualquier función cuya puntuación CRAP, la complejidad
ciclomática ponderada por cuánto de ella dejan sin ejecutar los tests, pase de 30. Una
función cubierta del todo puntúa su complejidad, así que una con más de 30 ramas se parte,
y una compleja se prueba. La imagen de CI lleva las dos herramientas; en local, se instalan
con `rustup component add llvm-tools` y `cargo install --locked cargo-llvm-cov cargo-crap`.

## Núcleo

`core/` es el crate `pyball`, el núcleo que ejecuta la imagen (ver
[ADR 0001](adr/0001-rust-core-behind-contract-suite.es.md)):

- `config.rs` carga `config.toml`, con sus valores por defecto y variables de entorno.
- `data.rs` lee y escribe `players.json`, `meetups/*.json`, `legacy_stats.json` y `signup_claims.json`, cada
  actualización de `players.json` bajo un cerrojo y cada cambio de `meetups/` bajo otro,
  que dura hasta registrar su evento; `events.rs` es `events.jsonl` y sus suscriptores en
  vivo.
- `api.rs` es `/api/v1`, sus scopes de bearer y el token aleatorio de cada plugin;
  `pages.rs` los tokens de las páginas `/manage` y `/match`; `signup.rs` la página de
  apuntarse, su API y quién entra, por el enlace compartido o por un nombre reclamado; `web.rs` sirve `web/`,
  incluido en el binario, los manifiestos y `/api/settings`, los ajustes del club con los
  que las páginas escriben las fechas y rellenan un partido nuevo, y los idiomas de los que `web/lang/` y `data/lang/web/` tienen mensajes; `server.rs` los conecta y sirve hasta que se le
  pide parar.
- `VERSION`, en `lib.rs`, es `PYBALL_VERSION` al compilar, que las construcciones de la
  imagen y de los archivos comprimidos fijan a la release; `/sw.js` nombra su caché con ella. Sin fijar, es `0.0.0`.
- `plugins.rs` ejecuta los plugins declarados; `alerts.rs` es una capa de `tracing` que
  envía los avisos y errores del núcleo al chat de alertas desde un hilo propio.

Cada área de la suite de contrato tiene su carpeta: `mod.rs` guarda sus reglas y rutas, y
`page.rs`, en un área que también tiene rutas de `/api/v1`, sus rutas de la API de páginas:

- `players/` es `/api/players` de la API de páginas; `players/fuzzy.rs` empareja un nombre
  escrito con un jugador, un port de `get_close_matches` de difflib.
- `meetups/` guarda las reglas de un partido, los eventos que registran sus cambios,
  `/api/v1/meetups`, y `/api/meetups/*` y `/api/callups/parse` de la API de páginas;
  `meetups/callup.rs` lee los jugadores y la fecha de una convocatoria pegada.
- `teams/` fija los equipos de un partido, los hace con el algoritmo aleatorio, elige la
  siguiente ronda de un triangular, y sirve `/api/v1/meetups/{id}/lineup` y
  `/api/meetups/{date}/teams` de la API de páginas; `teams/balanced.rs` es el algoritmo
  equilibrado.
- `matches/` lee los goles de un resultado, escribe el resumen de un partido terminado, y
  sirve `/api/v1/meetups/{id}/summary` y `/api/matches/*` de la API de páginas.
- `stats/` cuenta las estadísticas de la temporada y de siempre a fecha de un partido, y
  sirve `/api/v1/stats`, `/api/v1/stats.png` y `/api/matches/{date}/stats.png` de la API de
  páginas; `stats/image.rs` dibuja la imagen como SVG y la rasteriza con resvg, en la Noto
  Sans incluida en `core/assets/fonts/`, con las fuentes del sistema para sus emojis.

Guardar un fichero conserva sus bytes: `core/tests/fixtures/data/` tiene un fichero de
cada forma, y `expected/` a su lado los bytes con que se guarda cada uno, con los que se
compara el test de ida y vuelta. Para comprobar los ficheros reales de una peña, ejecuta
`PYBALL_ROUNDTRIP_DIR=<copia>/data cargo test --test roundtrip -- --ignored` en `core/`:
cada fichero debe guardarse con los bytes que ya tiene, así que un fichero con una forma
antigua, como un partido sin `capacity`, no la pasa.

`make core` ejecuta su comprobación de formato, lint y tests, igual que el job `core` de
CI. El job `native` de CI ejecuta el lint y los tests del núcleo, el cliente y los plugins
en Windows.

## Tests web

`make web` ejecuta los tests de `web/` con Vitest sobre jsdom e imprime la cobertura de
`web/js`, sin umbral; el job `web` de la CI hace lo mismo. Necesita Node >= 22.12, o la
imagen de la CI (ver [CONTRIBUTING.es.md](../CONTRIBUTING.es.md)). Un solo fichero,
dentro de `web/`: `npx vitest run tests/match/main.test.js`.

Un test va en `web/tests/`, en la ruta del módulo que cubre: `js/match/timer.js` se
prueba en `tests/match/timer.test.js`, mientras que un módulo al que solo llegan los
flujos de una página, como `js/match/actions.js`, se prueba en el `main.test.js` de esa
página. Un módulo puro o un constructor de vistas se importa y se llama. Los flujos de
una página van en su `main.test.js`, con `tests/page.js`: `loadPage` pone el HTML real de
la página en el documento, `serveApi` sustituye `fetch` por una tabla de rutas,
`startPage` importa de nuevo los módulos de la página, que la arrancan, y `stopPage`, en
`afterEach`, quita los listeners que añadieron. El test hace clic en la página como lo
haría un usuario; un test de `/match` usa los temporizadores falsos de Vitest para sus
relojes.

## Imagen

La imagen lleva los binarios del archivo comprimido de la release de esta máquina: `scripts/docker_build.sh`,
el script con el que `publish-deploy` publica, ejecuta `scripts/dist.sh` y los copia. El job
`image` de la CI se ejecuta siempre: construye la imagen con ese script, y
`scripts/smoke_docker.sh` arranca el contenedor con la tabla `[pyball.core]` de la
plantilla, más los dos tokens de las páginas, como única configuración y falla si `/manage` no responde 200.
`make smoke-docker` ejecuta ambos en local, como el job. Un archivo que el Dockerfile no copie hace fallar `check`
antes de fusionar, no después de la etiqueta de la versión. El job guarda en caché las carpetas
`target/` de los crates.

## Archivos comprimidos de la release

`scripts/dist.sh <target>` compila de forma cruzada el núcleo y los plugins incluidos con
`cargo-zigbuild` en Docker, para Linux (binarios estáticos), Windows o macOS, y empaqueta
`dist/pyball-<versión>-<os>-<arch>`, un `.zip` para Windows y un `.tar.gz` para el resto;
empaquetar el `.zip` necesita `zip` en el anfitrión. `scripts/smoke_archive.sh` extrae uno y
falla si `pyball` no sirve `/manage` y ejecuta el plugin `siesta`, así que necesita una
máquina del sistema y la arquitectura del archivo comprimido. `make smoke-archive` hace
ambas cosas para la de esta máquina Linux.

El job `dist` de la CI construye cada target de su matriz y `smoke` prueba cada uno en un
runner nativo, también en las pull requests; los dos forman parte de `check`, así que un
archivo comprimido roto para la release antes de su etiqueta. En `main`, `dist` pide a
`semantic-release` la versión que etiquetará el job `release`, y `publish-archives`
adjunta a esa release los ficheros probados.
`dist` cachea lo que compila cada target; el de Linux `x86_64` comparte la caché del job `image`.

El archivo de macOS arm64 se construye y prueba aparte, en `.github/workflows/macos-arm.yml`:
los runners arm64 de GitHub suelen andar escasos de capacidad, y un job que no encuentra
ninguno no debe detener una release. No forma parte de `check`. Se ejecuta en las pull
requests y cada semana con el lint y los tests del núcleo, los clientes y los plugins
(`native`), construye el archivo (`dist`) y lo prueba en un runner macOS arm64 (`smoke`).
Lanzado con una etiqueta, como hace `ci.yml`
tras cada release y puede hacer cualquiera con una anterior, también adjunta el archivo a
esa release (`upload`) cuando `native` y `smoke` pasan, así que nunca se adjunta sin probar.
Un job que no obtiene runner termina cancelado, y `result` lo muestra como aviso; un job
fallido o que agota su tiempo hace fallar la ejecución.

## App de Android

`apps/android/` es una app en Kotlin alrededor del núcleo: lo ejecuta como un programa,
muestra `/manage` en un WebView y da a las páginas lo que un WebView no tiene (el
selector de archivos, las descargas, deslizar para recargar y, a través de `window.PyBallApp`, compartir). En el
primer arranque escribe `config.toml` a partir de la plantilla con
`listen_address = "127.0.0.1"`, el puerto 8765 y un `manage_token` aleatorio. En cada
arranque pasa `PYBALL_CORE_MATCH_TOKEN`, un UUID guardado en el archivo `match_token` de la app.

[Compartir el partido](deployment.es.md#compartir-el-partido) deja `config.toml` como está:
el interruptor de `/manage`, a través de `PyBallApp.sharing()` y `PyBallApp.setSharing()`,
reinicia el núcleo con `PYBALL_CORE_LISTEN_ADDRESS=0.0.0.0` y `PYBALL_CORE_BASE_URL` en la
dirección del punto de acceso o la Wi-Fi del móvil, para que el `matchUrl` y el QR del núcleo
lleven a los otros dispositivos hasta él. Al desactivarlo, o en cualquier proceso nuevo del
núcleo, arranca sin ellos. El WebView abre los enlaces a esa dirección en `127.0.0.1`, así
que las páginas del móvil mantienen un solo origen. En Android 17 y posteriores la app pide
antes `ACCESS_LOCAL_NETWORK`: sin él, el núcleo acepta conexiones de la red pero nunca
recibe sus peticiones. La dirección es la primera IPv4 privada de una interfaz que no lleva
ninguna de las redes que informa Android, que es el punto de acceso (`ap0`, `wlan1`,
`ap_br_wlan2`... según el móvil), o si no la de la Wi-Fi a la que está conectado; los datos
móviles y las VPN nunca cuentan.

`make dist TARGETS=android` (`scripts/dist.sh android`) ejecuta `scripts/apk.sh`, que compila el
núcleo para `arm64-v8a` y `x86_64` como `libpyball.so` (Android solo ejecuta programas desde
la carpeta de bibliotecas nativas de la app) y escribe `dist/pyball-<versión>-android.apk`.
Compila (`scripts/apk_build.sh`) en la imagen de `docker/Dockerfile.android` (SDK y NDK de
Android, Gradle y Rust). La CI pone `APK_DOCKER=0` y compila en el runner, que ya tiene esas
herramientas, con las versiones de NDK y Gradle que nombra ese Dockerfile.

`scripts/smoke_apk.sh` instala uno en el dispositivo o emulador al que llegue `adb` y falla
si la app no muestra `/manage` o el núcleo no escucha solo en `127.0.0.1`. El APK es la
entrada `android` de las matrices `dist` y `smoke` (ver
[Archivos comprimidos de la release](#archivos-comprimidos-de-la-release)), cuyo `smoke`
ejecuta el script en un emulador x86_64, cuyas partes del SDK y AVD se guardan en caché y cuyos pasos se ejecutan una segunda vez si el primero falla.

### Clave de la release

Android solo instala una actualización firmada con la misma clave que la app instalada, así
que perderla obliga a cada usuario a desinstalar, perdiendo sus datos. Las releases se
firman con la clave de los secretos `ANDROID_KEYSTORE_BASE64` y `ANDROID_KEYSTORE_PASSWORD`,
y sin ellos `dist (android)` falla en `main`; las pull requests se firman con una clave de
depuración. Para crearla:

```bash
docker run --rm -it -u "$(id -u):$(id -g)" -v "$PWD:/key" eclipse-temurin:21-jdk-noble \
  keytool -genkeypair -keystore /key/pyball.keystore -alias pyball -keyalg RSA \
  -keysize 4096 -validity 10000 -dname CN=PyBall
base64 -w0 pyball.keystore | gh secret set ANDROID_KEYSTORE_BASE64
gh secret set ANDROID_KEYSTORE_PASSWORD   # la pide
```

Guarda `pyball.keystore` y su contraseña en un lugar seguro, fuera del repositorio.

## Formatos de partido

Un partido tiene 2 o 3 equipos. Con 2 equipos es un único partido clásico, que se cierra
con su propio resultado. Con 3 equipos es un triangular: el dominio calcula cada
siguiente emparejamiento según un reglamento fijo, y el partido sigue abierto entre
rondas hasta que se cierra explícitamente. Consulta [workflow.es.md](workflow.es.md) para
las reglas completas y el ciclo de vida.
