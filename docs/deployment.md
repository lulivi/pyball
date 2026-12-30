# Deployment: reaching PyBall from outside, and running it without Docker

🇬🇧 English | 🇪🇸 [Español](deployment.es.md)

By default PyBall is only reachable on its host machine's local network —
`/manage` and `/match` are plain HTTP on whatever port you configured.
This guide covers two ways to reach them from outside that network, depending on
what you have available. To run PyBall on a machine with no Docker, see
[Without Docker](#without-docker); to run it on a phone alone, see [Android app](#android-app).

| You have... | Use | Result |
|---|---|---|
| A server with a stable address (a VPS, a home server with port forwarding, etc.) | [DuckDNS + Caddy](#duckdns--caddy) | Automatic HTTPS, always-on, zero day-to-day steps |
| No server — just a PC that runs PyBall sometimes | [ngrok](#ngrok-on-demand) | On-demand tunnel, started only when needed |

Whichever you use, once the app is reachable from the public internet, only the
[access tokens](setup.md#6-access-tokens) keep whoever finds the URL out of `/manage`.

## DuckDNS + Caddy

This is the pattern used in production for the maintainer's own PyBall instances: a
[Caddy](https://caddyserver.com/) reverse proxy in front of PyBall, with a free
[DuckDNS](https://www.duckdns.org/) subdomain and Caddy's DuckDNS DNS plugin
handling automatic HTTPS certificates — no port 80/443 forwarding puzzle, no manual
certificate renewal.

1. Create a free DuckDNS account and subdomain (e.g. `myclub.duckdns.org`), and copy
   its token from the DuckDNS dashboard.

2. In the same directory as your PyBall `compose.yaml` (see
   [setup.md](setup.md#2-bootstrap-a-workspace)), create a `Caddyfile`:

   ```
   myclub.duckdns.org {
       tls {
           dns duckdns {env.DUCKDNS_TOKEN}
       }
       reverse_proxy localhost:8000
   }
   ```

   Replace `myclub.duckdns.org` with your subdomain, and `8000` with `PORT` in
   `.env` — the *host* port PyBall is published on (not `api_port`, which is the
   container's internal listening port and stays `8000` regardless).

3. Add the token to `.env` (kept out of the Caddyfile itself):

   ```
   DUCKDNS_TOKEN=your-duckdns-token
   ```

4. Add a `caddy` service alongside `pyball` — either in the same `compose.yaml` or a
   separate one run from the same directory:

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

   `network_mode: host` lets Caddy reach `localhost:8000` directly, without changing
   PyBall's own `compose.yaml` or Docker network.

5. Set `base_url` in `config.toml` (or `PYBALL_CORE_BASE_URL`) to
   `https://myclub.duckdns.org`, then `docker compose up -d` both services.

That's it — the subdomain and certificate don't change again, so there's nothing to
repeat before each match.

### Block repeated wrong tokens

Optional. Nothing limits how many tokens someone can try. With this step, the server blocks
any IP address that gets 20 "unauthorized" answers (HTTP 401) within 10 minutes, for 1 hour.
Caddy writes each request to a log, and [fail2ban](https://github.com/fail2ban/fail2ban), a
program on the server, reads that log and blocks the address.

1. Replace your `Caddyfile` with this one, which adds the log. It hides the tokens, so the
   log never holds one. As before, put your own subdomain and port:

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

   myclub.duckdns.org {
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

2. Let the server see the log: add this line to the `volumes` of the `caddy` service, then
   run `docker compose up -d`:

   ```yaml
         - "/var/log/caddy:/var/log/caddy"
   ```

3. Open PyBall once through its public address, so the log exists: fail2ban does not start
   without it.

4. Install fail2ban and PyBall's two files for it: how to read the log, and when to block.
   On Debian or Ubuntu:

   ```bash
   sudo apt install fail2ban
   url=https://raw.githubusercontent.com/lulivi/pyball/main/deploy/fail2ban
   sudo curl -fsSL "$url/filter.d/pyball.conf" -o /etc/fail2ban/filter.d/pyball.conf
   sudo curl -fsSL "$url/jail.d/pyball.conf" -o /etc/fail2ban/jail.d/pyball.conf
   sudo systemctl enable fail2ban
   sudo systemctl restart fail2ban
   ```

5. Check that it is running:

   ```bash
   sudo fail2ban-client status pyball
   ```

   It lists the addresses blocked now, under `Banned IP list`.

**If someone gets blocked by mistake**, PyBall stops loading for them, and for everyone on
the same Wi-Fi, as they share an address. It ends by itself after 1 hour. To end it now, with
the address from the list above:

```bash
sudo fail2ban-client set pyball unbanip 203.0.113.7
```

Only the web ports are blocked, so you can still reach the server over SSH. To change the
limits, edit `/etc/fail2ban/jail.d/pyball.conf` and run `sudo systemctl restart fail2ban`.

The log holds the IP address of everyone who opens PyBall. Caddy deletes old logs after
30 days, or sooner if they take up more than about 60 MB.

## ngrok (on demand)

If there's no server to leave running with a stable address — e.g. a PC that only
runs PyBall around match time — [ngrok](https://ngrok.com/) opens a temporary
public tunnel to a local port on demand, with no DNS or router configuration.

ngrok assigns a tunnel's public URL as soon as the tunnel opens, before anything is
even listening on the target port — so start ngrok *first*, capture the URL it was
given, and only then start PyBall, so it boots already knowing its own public
address (used in the startup log and anywhere `base_url` is used).

Add a two-line `environment:` entry to your `compose.yaml` once, wiring the
already-documented `PYBALL_CORE_BASE_URL` override (see
[setup.md's env var override](setup.md#3-configure-configtoml)) through to the
container from the shell:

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

Then, each time remote access is needed:

```bash
# 1. Install ngrok (https://ngrok.com/download) once, and authenticate it once
#    (ngrok config add-authtoken <your-token>, from your free ngrok dashboard).

# 2. Start ngrok pointed at the port PyBall will use — it doesn't need to be
#    running yet
ngrok http 8000 > /dev/null &

# 3. Wait for ngrok's local API to report the assigned public URL
until curl -s http://127.0.0.1:4040/api/tunnels | grep -q public_url; do sleep 1; done
export PYBALL_CORE_BASE_URL=$(curl -s http://127.0.0.1:4040/api/tunnels | python3 -c "import sys,json;print(json.load(sys.stdin)['tunnels'][0]['public_url'])")
echo "Public URL: $PYBALL_CORE_BASE_URL"

# 4. Start PyBall — it boots already knowing its public URL
docker compose up -d
```

`8000` in the `ngrok http` command is the *host* port PyBall is published on — i.e.
`PORT` in `.env` (`8000` by default from `--bootstrap`). If you changed `PORT`, use
that value instead; the container's own internal port stays `8000` either way.

This keeps `config.toml`'s own `base_url` untouched — it stays whatever your
LAN-only default is — since the override only applies for that shell
session/that `docker compose up` invocation. If PyBall is already running, just
re-run `docker compose up -d` after exporting; compose recreates the container with
the new environment.

Once ngrok is open, anyone who finds the URL reaches the app, and only the
[access tokens](setup.md#6-access-tokens) keep them out of `/match` and `/manage`: use a
UUID v4 for each.

The free ngrok tier assigns a new random URL every time the tunnel restarts —
that's fine with the steps above, since `PYBALL_CORE_BASE_URL` is re-captured each
time. Close the tunnel (`kill %1`, or `Ctrl+C` if run in the foreground) when done.

## Platforms without bind mounts

Some platforms cannot bind-mount a file, so the image cannot receive its `config.toml`,
and a fresh volume is owned by root. The image's entrypoint covers both:

- Mount a volume on `/pyball`.
- Set `PYBALL_CONFIG` to the full content of your `config.toml`. On start, if
  `/pyball/config.toml` does not exist, the entrypoint writes the variable's content to
  it. An existing file is never overwritten, so edits made later (and a changed
  `PYBALL_CONFIG`) leave it unchanged.
- Started as root, the entrypoint gives `/pyball` to `pyballuser` and runs PyBall as
  that user, which also changes the owner of any bind-mounted file it can write. Started
  with `--user UID:GID`, as `compose.yaml` does, it runs PyBall as that user directly and
  leaves the ownership of your files alone.

```bash
docker run -d -p 8000:8000 -v pyball:/pyball \
  -e PYBALL_CONFIG="$(cat config.toml)" lulivi/pyball
```

## Without Docker

Each [release](https://github.com/lulivi/pyball/releases) carries PyBall in these release
archives, each with its `.sha256`:

| System | Archive |
|---|---|
| Linux, 64-bit PC or most servers | `pyball-<version>-linux-x86_64.tar.gz` |
| Linux, 64-bit ARM, such as a Raspberry Pi with a 64-bit system | `pyball-<version>-linux-aarch64.tar.gz` |
| Windows, 64-bit | `pyball-<version>-windows-x86_64.zip` |
| macOS, Intel | `pyball-<version>-macos-x86_64.tar.gz` |
| macOS, Apple silicon | `pyball-<version>-macos-aarch64.tar.gz` |

The Apple silicon archive may be attached some time after the rest of a release: it is
uploaded once its tests pass on a macOS arm64 runner, which can take a while to be available.

Download yours, set `match_token` and `manage_token` in its `config.toml` (see
[Access tokens](setup.md#6-access-tokens)) and start it.

On Linux (its binaries are static, so they need no libraries from the distribution):

```bash
sha256sum -c pyball-<version>-linux-<arch>.tar.gz.sha256
tar -xzf pyball-<version>-linux-<arch>.tar.gz
cd pyball-<version>-linux-<arch>
./pyball
```

On macOS:

```bash
shasum -a 256 -c pyball-<version>-macos-<arch>.tar.gz.sha256
tar -xzf pyball-<version>-macos-<arch>.tar.gz
xattr -dr com.apple.quarantine pyball-<version>-macos-<arch>
cd pyball-<version>-macos-<arch>
./pyball
```

The binaries are not signed, and macOS quarantines what you download, which stops PyBall
and its plugins from starting; `xattr` lifts the quarantine from the whole folder.

On Windows, in PowerShell:

```powershell
Get-FileHash pyball-<version>-windows-x86_64.zip  # compare with the .sha256 file
tar -xf pyball-<version>-windows-x86_64.zip
cd pyball-<version>-windows-x86_64
.\pyball.exe
```

`pyball.exe` is not signed: if Windows SmartScreen stops it, choose **More info**, then
**Run anyway**.

The folder holds `pyball`, the bundled plugins in `plugins/`, a sample `config.toml` and a
`README.md`:

- `pyball` reads the `config.toml` of the current folder or, when it has none, the one next
  to the executable; for any other, run `pyball --config /path/to/config.toml`.
- A relative `data_dir` (`data` in the sample) starts from the folder of `config.toml`,
  and PyBall creates it.
- A Windows path in `config.toml` goes in single quotes, `'C:\pyball\data'`, or with `/`,
  `"C:/pyball/data"`: in double quotes, TOML reads `\` as an escape.
- Set `base_url` to the address people open PyBall with, such as `http://192.168.1.10:8000`:
  the sample's `http://pyball:8000` is for Docker, and match links are built from it.
- A plugin's `command` is a path from the folder of `config.toml`, the same on every system:
  `["./plugins/siesta", "run"]`, `["./plugins/activity"]` or `["./plugins/telegram"]`. The
  rest of its table is as in [its guide](plugins/README.md).
- The emoji of the stats image come from the system: on a Linux without an emoji font,
  install one (`sudo apt install fonts-noto-color-emoji` on Debian, Ubuntu and Raspberry
  Pi OS).

### Upgrade

Stop PyBall and extract the new release over its folder, leaving out the sample
`config.toml` so yours stays; `data/` is not in the archive. With the new archive's name
and your folder:

```bash
tar -xf <archive> -C <folder> --strip-components=1 --exclude='*/config.toml'
```

On macOS, run `xattr -dr com.apple.quarantine <folder>` again.

## Android app

PyBall also runs entirely on an Android phone (8.0 or later), with no server and no setup.
Download `pyball-<version>-android.apk` from a
[release](https://github.com/lulivi/pyball/releases), open it on the phone and allow
installing from that source. The app opens `/manage`.

- Only that phone reaches it: the server listens on `127.0.0.1`. Use **Open match** to
  score the match there, or [share the match](#share-the-match) with a tablet.
- It runs while the app is in recents, with a notification, and stops when you swipe the
  app away.
- The language of the club starts as the phone's (Spanish or English). Change it and the
  rest of the settings in `/manage`.
- The data stays in the app's private storage: **uninstalling the app deletes it**, and
  Android does not back it up. Export it from `/manage` from time to time; to move to
  another phone, import that file there.
- Pull down on `/manage` to reload it, for example after an import.
- Exports and stats images are saved where you choose, and **Share** opens the phone's
  share sheet.
- No plugin runs in the app, so there is no Telegram bot.
- To upgrade, install the new APK over the old one.

### Share the match

To score the match on a tablet or another phone, connect it to the phone's hotspot, or
both to the same Wi-Fi, and turn on **Share the match on this network** next to the teams
in `/manage`. The server restarts listening on the network, and **Show match QR** gives
the `/match` link with its match token for the other device to scan; the notification
shows the address. That device only needs a recent browser. On Android 17 and later, the
app first asks for the **Nearby devices** permission, without which Android blocks what the
other device sends.

- Any device on that network reaches the server, but `/manage` and the API still ask for
  the manage token; the link only carries the match token, which opens `/match` alone.
- The connection is plain HTTP: use a hotspot with a password.
- It turns off when you turn it off and whenever the app is swiped away or the phone
  restarts. The match token stays the same, so a device that had the link opens it again
  the next time the match is shared.
- If the phone's address changes, the app restarts the server on the new one when you
  come back to it. A device that had the old address loses its match in progress: scan
  the QR again.
- Browsers only allow these over HTTPS or on the device itself, so on the other device:
  `/match` can't keep the screen on (raise its screen timeout), and the page needs the
  connection to reload. A match in progress stays on screen when the connection drops:
  if saving its result fails, save again once the connection is back.
