# Despliegue: acceder a PyBall desde fuera y ejecutarlo sin Docker

🇬🇧 [English](deployment.md) | 🇪🇸 Español

Por defecto, PyBall solo es accesible en la red local de la máquina que lo aloja —
`/manage` y `/match` son HTTP plano en el puerto que hayas configurado.
Esta guía cubre dos formas de acceder desde fuera de esa red, según lo que tengas
disponible. Para ejecutar PyBall en una máquina sin Docker, ver
[Sin Docker](#sin-docker); para ejecutarlo solo en un móvil, ver [App de Android](#app-de-android).

| Tienes... | Usa | Resultado |
|---|---|---|
| Un servidor con dirección estable (un VPS, un servidor doméstico con redirección de puertos, etc.) | [DuckDNS + Caddy](#duckdns--caddy) | HTTPS automático, siempre activo, cero pasos día a día |
| Ningún servidor — solo un PC que ejecuta PyBall a ratos | [ngrok](#ngrok-bajo-demanda) | Túnel puntual, activado solo cuando hace falta |

Uses lo que uses, en cuanto la app sea accesible desde internet, solo los
[tokens de acceso](setup.es.md#6-tokens-de-acceso) impiden que quien encuentre la URL use
`/manage`.

## DuckDNS + Caddy

Este es el patrón usado en producción para las propias instancias de PyBall del
mantenedor: un proxy inverso [Caddy](https://caddyserver.com/) delante de PyBall,
con un subdominio gratuito de [DuckDNS](https://www.duckdns.org/) y el plugin DNS
de DuckDNS para Caddy gestionando certificados HTTPS automáticos — sin el rompecabezas
de redirigir los puertos 80/443, sin renovación manual de certificados.

1. Crea una cuenta y subdominio gratuitos en DuckDNS (ej. `mipena.duckdns.org`), y
   copia el token desde el panel de DuckDNS.

2. En el mismo directorio que el `compose.yaml` de tu PyBall (ver
   [setup.es.md](setup.es.md#2-genera-un-espacio-de-trabajo)), crea un `Caddyfile`:

   ```
   mipena.duckdns.org {
       tls {
           dns duckdns {env.DUCKDNS_TOKEN}
       }
       reverse_proxy localhost:8000
   }
   ```

   Sustituye `mipena.duckdns.org` por tu subdominio, y `8000` por `PORT` en
   `.env` — el puerto del *host* en el que PyBall queda publicado (no `api_port`,
   que es el puerto interno del contenedor y sigue siendo `8000` en cualquier
   caso).

3. Añade el token a `.env` (así queda fuera del propio Caddyfile):

   ```
   DUCKDNS_TOKEN=tu-token-de-duckdns
   ```

4. Añade un servicio `caddy` junto a `pyball` — bien en el mismo `compose.yaml`, o
   en uno aparte ejecutado desde el mismo directorio:

   ```yaml
   services:
     caddy:
       image: lulivi/pyball-caddy:latest
       network_mode: host
       volumes:
         - "./Caddyfile:/etc/caddy/Caddyfile"
         - "caddy_data:/data"
         - "caddy_config:/config"
       env_file: .env
       restart: unless-stopped

   volumes:
     caddy_data:
     caddy_config:
   ```

   `network_mode: host` deja que Caddy llegue directamente a `localhost:8000`, sin
   tocar el `compose.yaml` de PyBall ni su red Docker.

5. Fija `base_url` en `config.toml` (o `PYBALL_CORE_BASE_URL`) a
   `https://mipena.duckdns.org`, y luego `docker compose up -d` en ambos servicios.

Y ya está — el subdominio y el certificado no vuelven a cambiar, así que no hay
nada que repetir antes de cada partido.

### Bloquear los intentos repetidos con tokens incorrectos

Opcional. Nada limita cuántos tokens puede probar alguien. Con este paso, el servidor bloquea
durante 1 hora cualquier dirección IP que reciba 20 respuestas de «no autorizado» (HTTP 401)
en 10 minutos. Caddy escribe cada petición en un registro, y
[fail2ban](https://github.com/fail2ban/fail2ban), un programa del servidor, lee ese registro y
bloquea la dirección.

1. Sustituye tu `Caddyfile` por este, que añade el registro. Oculta los tokens, así que el
   registro nunca contiene ninguno. Como antes, pon tu subdominio y tu puerto:

   ```
   (redacted) {
       format filter {
           request>uri query {
               replace token REDACTED
           }
           request>headers>Referer query {
               replace token REDACTED
           }
       }
   }

   {
       log default {
           import redacted
       }
   }

   mipena.duckdns.org {
       log {
           output file /var/log/caddy/access.log {
               roll_size 10MiB
               roll_keep 5
               roll_keep_for 30d
           }
           import redacted
       }
       tls {
           dns duckdns {env.DUCKDNS_TOKEN}
       }
       reverse_proxy localhost:8000
   }
   ```

2. Deja que el servidor vea el registro: añade esta línea a los `volumes` del servicio
   `caddy` y ejecuta `docker compose up -d`:

   ```yaml
         - "/var/log/caddy:/var/log/caddy"
   ```

3. Abre PyBall una vez por su dirección pública, para que exista el registro: fail2ban no
   arranca sin él.

4. Instala fail2ban y los dos archivos de PyBall para él: cómo leer el registro y cuándo
   bloquear. En Debian o Ubuntu:

   ```bash
   sudo apt install fail2ban
   url=https://raw.githubusercontent.com/lulivi/pyball/main/deploy/fail2ban
   sudo curl -fsSL "$url/filter.d/pyball.conf" -o /etc/fail2ban/filter.d/pyball.conf
   sudo curl -fsSL "$url/jail.d/pyball.conf" -o /etc/fail2ban/jail.d/pyball.conf
   sudo systemctl enable fail2ban
   sudo systemctl restart fail2ban
   ```

5. Comprueba que está funcionando:

   ```bash
   sudo fail2ban-client status pyball
   ```

   Muestra las direcciones bloqueadas ahora mismo, en `Banned IP list`.

**Si alguien queda bloqueado por error**, PyBall deja de cargarle, a él y a todos los que
estén en la misma wifi, porque comparten dirección. Se quita solo al cabo de 1 hora. Para
quitarlo ya, con la dirección de la lista anterior:

```bash
sudo fail2ban-client set pyball unbanip 203.0.113.7
```

Solo se bloquean los puertos web, así que sigues pudiendo entrar al servidor por SSH. Para
cambiar los límites, edita `/etc/fail2ban/jail.d/pyball.conf` y ejecuta
`sudo systemctl restart fail2ban`.

El registro contiene la dirección IP de todo el que abre PyBall. Caddy borra los registros
antiguos a los 30 días, o antes si ocupan más de unos 60 MB.

## ngrok (bajo demanda)

Si no hay ningún servidor que dejar encendido con una dirección estable — p. ej. un
PC que solo ejecuta PyBall los días de partido — [ngrok](https://ngrok.com/) abre
un túnel público temporal hacia un puerto local bajo demanda, sin configurar DNS ni
el router.

ngrok asigna la URL pública del túnel en cuanto este se abre, antes incluso de que
haya nada escuchando en el puerto de destino — así que arranca ngrok *primero*,
captura la URL que le han asignado, y solo entonces arranca PyBall, para que este
arranque ya sabiendo su propia dirección pública (usada en el log de arranque y en
cualquier sitio donde se use `base_url`).

Añade una entrada `environment:` de dos líneas a tu `compose.yaml`, una sola vez,
conectando el override ya documentado `PYBALL_CORE_BASE_URL` (ver
[el override por variable de entorno en setup.es.md](setup.es.md#3-configura-configtoml))
hasta el contenedor desde el shell:

```yaml
services:
  pyball:
    image: lulivi/pyball:${TAG:-latest}
    environment:
      - PYBALL_CORE_BASE_URL
    user: "${UID}:${GID}"
    ports:
      - "127.0.0.1:${PORT}:8000"
    volumes:
      - "./config.toml:/pyball/config.toml"
      - "./data:/pyball/data"
      - "./plugins:/pyball/plugins"
    restart: unless-stopped
```

Después, cada vez que haga falta acceso remoto:

```bash
# 1. Instala ngrok (https://ngrok.com/download) una vez, y autentícalo una vez
#    (ngrok config add-authtoken <tu-token>, desde tu panel gratuito de ngrok).

# 2. Arranca ngrok apuntando al puerto que usará PyBall — no hace falta que ya
#    esté corriendo
ngrok http 8000 > /dev/null &

# 3. Espera a que la API local de ngrok informe de la URL pública asignada
until curl -s http://127.0.0.1:4040/api/tunnels | grep -q public_url; do sleep 1; done
export PYBALL_CORE_BASE_URL=$(curl -s http://127.0.0.1:4040/api/tunnels | python3 -c "import sys,json;print(json.load(sys.stdin)['tunnels'][0]['public_url'])")
echo "URL pública: $PYBALL_CORE_BASE_URL"

# 4. Arranca PyBall — ya arranca sabiendo su URL pública
docker compose up -d
```

El `8000` del comando `ngrok http` es el puerto del *host* en el que PyBall queda
publicado — es decir, `PORT` en `.env` (`8000` por defecto tras `--bootstrap`). Si
cambiaste `PORT`, usa ese valor en su lugar; el puerto interno del contenedor sigue
siendo `8000` en cualquier caso.

Esto deja intacto el `base_url` propio de `config.toml` — se queda con el valor por
defecto de tu red local — ya que el override solo aplica a esa sesión de
shell/esa invocación de `docker compose up`. Si PyBall ya estaba corriendo, basta
con volver a ejecutar `docker compose up -d` tras exportar la variable; compose
recrea el contenedor con el nuevo entorno.

En cuanto ngrok está activo, quien encuentre la URL llega a la app, y solo los
[tokens de acceso](setup.es.md#6-tokens-de-acceso) le impiden abrir `/match` y `/manage`:
usa un UUID v4 para cada uno.

El plan gratuito de ngrok asigna una URL aleatoria nueva cada vez que el túnel se
reinicia — no supone ningún problema con los pasos anteriores, ya que
`PYBALL_CORE_BASE_URL` se vuelve a capturar cada vez. Cierra el túnel (`kill %1`, o
`Ctrl+C` si lo ejecutaste en primer plano) cuando termines.

## Plataformas sin bind mounts

Algunas plataformas no pueden montar un archivo, así que la imagen no puede recibir su
`config.toml`, y un volumen nuevo pertenece a root. El entrypoint de la imagen resuelve
ambas cosas:

- Monta un volumen en `/pyball`.
- Define `PYBALL_CONFIG` con el contenido completo de tu `config.toml`. Al arrancar, si
  `/pyball/config.toml` no existe, el entrypoint escribe en él el contenido de la
  variable. Un archivo existente nunca se sobrescribe, así que las ediciones posteriores
  (y un `PYBALL_CONFIG` distinto) lo dejan como está.
- Arrancado como root, el entrypoint entrega `/pyball` a `pyballuser` y ejecuta PyBall
  con ese usuario, lo que también cambia el propietario de cualquier archivo montado que
  pueda escribir. Arrancado con `--user UID:GID`, como hace `compose.yaml`, ejecuta
  PyBall directamente con ese usuario y no toca los permisos de tus archivos.

```bash
docker run -d -p 8000:8000 -v pyball:/pyball \
  -e PYBALL_CONFIG="$(cat config.toml)" lulivi/pyball
```

## Sin Docker

Cada [release](https://github.com/lulivi/pyball/releases) lleva PyBall en estos archivos
comprimidos, cada uno con su `.sha256`:

| Sistema | Archivo comprimido |
|---|---|
| Linux, PC de 64 bits o la mayoría de servidores | `pyball-<versión>-linux-x86_64.tar.gz` |
| Linux, ARM de 64 bits, como una Raspberry Pi con sistema de 64 bits | `pyball-<versión>-linux-aarch64.tar.gz` |
| Windows de 64 bits | `pyball-<versión>-windows-x86_64.zip` |
| macOS, Intel | `pyball-<versión>-macos-x86_64.tar.gz` |
| macOS, Apple silicon | `pyball-<versión>-macos-aarch64.tar.gz` |

El archivo de Apple silicon puede adjuntarse algún tiempo después del resto de una release:
se sube cuando sus tests pasan en un runner macOS arm64, que puede tardar en estar disponible.

Descarga el tuyo, define `match_token` y `manage_token` en su `config.toml` (ver
[Tokens de acceso](setup.es.md#6-tokens-de-acceso)) y arráncalo.

En Linux (sus binarios son estáticos, así que no necesitan bibliotecas de la
distribución):

```bash
sha256sum -c pyball-<versión>-linux-<arch>.tar.gz.sha256
tar -xzf pyball-<versión>-linux-<arch>.tar.gz
cd pyball-<versión>-linux-<arch>
./pyball
```

En macOS:

```bash
shasum -a 256 -c pyball-<versión>-macos-<arch>.tar.gz.sha256
tar -xzf pyball-<versión>-macos-<arch>.tar.gz
xattr -dr com.apple.quarantine pyball-<versión>-macos-<arch>
cd pyball-<versión>-macos-<arch>
./pyball
```

Los binarios no están firmados, y macOS pone en cuarentena lo que descargas, lo que impide
arrancar PyBall y sus plugins; `xattr` quita la cuarentena a toda la carpeta.

En Windows, en PowerShell:

```powershell
Get-FileHash pyball-<versión>-windows-x86_64.zip  # compáralo con el archivo .sha256
tar -xf pyball-<versión>-windows-x86_64.zip
cd pyball-<versión>-windows-x86_64
.\pyball.exe
```

`pyball.exe` no está firmado: si Windows SmartScreen lo detiene, elige **Más información**
y después **Ejecutar de todas formas**.

La carpeta contiene `pyball`, los plugins incluidos en `plugins/`, un `README.md` y un
`config.toml` de ejemplo:

- `pyball` lee el `config.toml` de la carpeta actual o, si no lo hay, el que está junto al
  ejecutable; para cualquier otro, ejecuta `pyball --config /ruta/a/config.toml`.
- Un `data_dir` relativo (`data` en el ejemplo) parte de la carpeta de `config.toml`, y
  PyBall la crea.
- Una ruta de Windows en `config.toml` va entre comillas simples, `'C:\pyball\data'`, o con
  `/`, `"C:/pyball/data"`: entre comillas dobles, TOML lee `\` como un escape.
- Pon en `base_url` la dirección con la que la gente abre PyBall, como
  `http://192.168.1.10:8000`: el `http://pyball:8000` del ejemplo es para Docker, y los
  enlaces del partido se construyen con él.
- El `command` de un plugin es una ruta desde la carpeta de `config.toml`, igual en todos
  los sistemas: `["./plugins/siesta", "run"]`, `["./plugins/activity"]` o
  `["./plugins/telegram"]`. El resto de su tabla es como en
  [su guía](plugins/README.es.md).
- Los emojis de la imagen de estadísticas salen del sistema: en un Linux sin fuente de
  emojis, instala una (`sudo apt install fonts-noto-color-emoji` en Debian, Ubuntu y
  Raspberry Pi OS).

### Actualizar

Para PyBall y extrae la nueva release sobre su carpeta, dejando fuera el `config.toml` de
ejemplo para conservar el tuyo; `data/` no está en el archivo comprimido. Con el nombre del
nuevo archivo comprimido y tu carpeta:

```bash
tar -xf <archivo> -C <carpeta> --strip-components=1 --exclude='*/config.toml'
```

En macOS, vuelve a ejecutar `xattr -dr com.apple.quarantine <carpeta>`.

## App de Android

PyBall también funciona entero en un móvil Android (8.0 o posterior), sin servidor y sin
configurar nada. Descarga `pyball-<versión>-android.apk` de una
[release](https://github.com/lulivi/pyball/releases), ábrelo en el móvil y permite instalar
desde ese origen. La app abre `/manage`.

- Solo ese móvil accede: el servidor escucha en `127.0.0.1`. Usa **Abrir partido** para
  llevar el marcador ahí, o [comparte el partido](#compartir-el-partido) con una tablet.
- Funciona mientras la app esté en recientes, con una notificación, y se detiene al quitarla
  de recientes.
- El idioma del club empieza siendo el del móvil (español o inglés). Cámbialo, como el resto
  de ajustes, en `/manage`.
- Los datos quedan en el almacenamiento privado de la app: **al desinstalarla se borran**, y
  Android no hace copia de ellos. Expórtalos desde `/manage` de vez en cuando; para cambiar de
  móvil, importa ese archivo en el nuevo.
- Desliza hacia abajo en `/manage` para recargarlo, por ejemplo tras una importación.
- Las exportaciones y las imágenes de estadísticas se guardan donde elijas, y **Compartir**
  abre el menú de compartir del móvil.
- La app no ejecuta ningún plugin, así que no hay bot de Telegram.
- Para actualizar, instala el APK nuevo encima del anterior.

### Compartir el partido

Para llevar el marcador en una tablet u otro móvil, conéctalo al punto de acceso del
móvil, o los dos a la misma Wi-Fi, y activa **Compartir el partido en esta red** junto a
los equipos en `/manage`. El servidor se reinicia escuchando en la red, y **Mostrar QR
partido** da el enlace de `/match` con su token de partido para que el otro dispositivo lo
escanee; la notificación muestra la dirección. Ese dispositivo solo necesita un navegador
reciente. En Android 17 y posteriores, la app pide antes el permiso **Dispositivos
cercanos**, sin el que Android bloquea lo que envía el otro dispositivo.

- Cualquier dispositivo de esa red llega al servidor, pero `/manage` y la API siguen
  pidiendo el token de gestión; el enlace solo lleva el token de partido, que abre
  `/match` y nada más.
- La conexión va en HTTP sin cifrar: usa un punto de acceso con contraseña.
- Se apaga al desactivarlo y siempre que la app se quita de recientes o el móvil se
  reinicia. El token de partido no cambia, así que un dispositivo que tenía el enlace lo
  vuelve a abrir la próxima vez que se comparta el partido.
- Si cambia la dirección del móvil, la app reinicia el servidor en la nueva al volver a
  ella. Un dispositivo que tenía la dirección antigua pierde el partido en curso: escanea
  el QR de nuevo.
- Los navegadores solo permiten esto con HTTPS o en el propio dispositivo, así que en el
  otro: `/match` no puede mantener la pantalla encendida (sube su tiempo de apagado de
  pantalla), y la página necesita la conexión para recargarse. Un partido en curso sigue
  en pantalla si se cae la conexión: si falla al guardar su resultado, guárdalo de nuevo
  cuando vuelva.
