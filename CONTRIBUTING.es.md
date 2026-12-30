# Contribuir a PyBall

🇬🇧 [English](CONTRIBUTING.md) | 🇪🇸 Español

Cómo construir PyBall desde el código fuente, ejecutar sus comprobaciones y conseguir que
se integre un cambio. Para ver cómo está organizado el código, consulta
[docs/development.es.md](docs/development.es.md).

## Preparación

Necesitas:

- [rustup](https://rustup.rs/) para el núcleo, `funnelbot` y los plugins en Rust, con
  `rustup component add llvm-tools` y `cargo install --locked cargo-llvm-cov cargo-crap`
  para `make core`
- [Docker](https://docs.docker.com/get-docker/) para `make check` y las pruebas de smoke
- Node >= 22.12 para los tests de `web/`; sin él, ejecuta `make web` en la imagen de la CI:

  ```bash
  docker build -f docker/Dockerfile.ci -t pyball-ci-local .
  docker run --rm -u "$(id -u)" -e HOME=/tmp -v "$PWD:/repo" -w /repo pyball-ci-local make web
  ```

## Ejecutar desde el código fuente

```bash
# solo la primera vez, y edítalo después
cp templates/config.toml config.toml
# /manage + /match y los plugins declarados
cargo run --manifest-path core/Cargo.toml

make run                        # construye la imagen y la ejecuta con Docker Compose
```

## Comprobaciones

La CI ejecuta las comprobaciones de abajo y las pruebas de smoke en cada pull request. Antes de
abrir una, ejecuta `make check`, `make smoke-docker` y `make smoke-archive`; las tres necesitan
Docker. El job `native`, el lint y los tests en Windows y macOS, solo corre en la CI.

```bash
make license     # cada archivo fuente lleva la cabecera de licencia
make funnelbot   # formato, lint y tests de funnelbot, deploy/funnelbot/
make plugins-check  # formato, lint y tests de cada plugin de plugins/
make plugins-build  # compilación release de cada plugin, para desarrollo local
make core        # formato, lint, tests y gate de CRAP del núcleo, core/, suite de contrato incluida
make web         # los tests de web/ (Vitest sobre jsdom)
make actionlint shellcheck caddyfile  # el workflow de CI, los scripts de shell y el Caddyfile
make fail2ban    # el registro de Caddy no contiene tokens y el filtro de fail2ban lo lee
make check       # todo lo anterior, como lo ejecuta la CI
make smoke-docker   # construye la imagen, la arranca y le pide /manage
make smoke-archive  # lo mismo con el archivo comprimido de la release de esta máquina
make smoke-apk   # compila el APK de Android y lo prueba en el dispositivo o emulador al que llegue adb

# Un solo test, dentro de la carpeta de un crate
cargo test nombre_del_test
```

## Ramas

El trabajo de una issue de GitHub va en `<tipo>/gh-<n>[-<slug>]`, donde `<tipo>` es
`feature`, `fix` o `docs` y `<n>` es el número de la issue (p. ej.
`feature/gh-4-github-conventions`).

## Mensajes de commit

Los commits siguen [Conventional Commits](https://www.conventionalcommits.org/es/v1.0.0/).
El scope opcional nombra el área afectada (p. ej. `match`, `telegram`, `bootstrap`). La
última línea del cuerpo referencia la issue o issues de GitHub a las que pertenece el
commit, separadas por comas si hay varias:

```
type(scope): <descripción>

[cuerpo opcional]

[footer(s) opcional(es)]
Refs: #<n>[, #<m>...]
```

El job `release` del workflow `ci` de GitHub Actions etiqueta `main` a partir de estos
tipos:

- `feat` → versión minor
- `fix`, `perf` → versión patch
- footer `BREAKING CHANGE:` o `!` tras el tipo/scope (p. ej. `feat(match)!:`) → versión major
- `build`, `chore`, `ci`, `docs`, `refactor`, `style`, `test` → sin versión

## Pull requests

Las pull requests se integran con squash: el título de la PR se convierte en el asunto del
commit en `main`, así que debe seguir el formato de commit de arriba, y los mensajes de
commit de la rama forman su cuerpo, con sus líneas `Refs:`. La descripción de la PR
incluye `Closes #<n>` por cada issue que resuelve, para que GitHub las cierre al
integrarla.
