# Referencia de páginas

🇬🇧 [English](pages.md) | 🇪🇸 Español

Este documento es un recorrido estructural por las páginas web de PyBall — qué
pestañas o pantallas tiene cada una y qué muestra cada una. No repite el comportamiento
paso a paso, ya cubierto en [docs/workflow.es.md](workflow.es.md), ni cómo se protege
cada página, cubierto en
[la sección de tokens de acceso de docs/setup.es.md](setup.es.md#6-tokens-de-acceso) —
enlaza a ambos en su lugar.

## `/manage`

La página de administración. Cinco pestañas; la abierta se guarda en la URL
(`/manage#players`, `#current`, `#history`, `#stats`, `#settings`), así que al recargar sigue en ella:

Cada paso de Actual y la cabecera de cada otra pestaña tienen un botón "?": abre una breve
explicación de esa pantalla y sus términos, y termina con un enlace a su sección de estas
docs.

Lo que la página pregunta o avisa se muestra en un diálogo propio. Antes de una acción que
no se puede deshacer, su botón rojo la nombra y "Volver" lo deja todo como está.

### Jugadores

La base de datos de jugadores: buscar, añadir, editar o quitar un jugador. "Añadir
varios" toma un nombre por línea y añade cada uno como titular, omitiendo los nombres que
ya están en el club. El botón ⋮ de una fila abre sus acciones: "Ficha", "Editar" y
"Borrar". "Borrar" oculta al jugador al momento y ofrece "Deshacer" unos segundos; solo
entonces se borra. "Ficha" abre la ficha del jugador en lugar de su fila: partidos jugados, victorias, empates, derrotas, goles, asistencias y puntos, de cada
una de las últimas cinco temporadas y de todo el histórico, una línea cada uno; "Todas"
añade las más antiguas.

### Actual

La convocatoria activa, si existe, en tres pasos (crear, apuntarse, equipos y partido; ver
[el flujo](workflow.es.md)): pegar y reconocer una convocatoria
([paso 1](workflow.es.md#1-crear-un-partido)), gestionar la convocatoria
([paso 2](workflow.es.md#2-gestionar-la-convocatoria)), incluidas su capacidad y la
búsqueda de suplentes, generar o editar equipos
([paso 3](workflow.es.md#3-generar-equipos)), y abrir el enlace del partido o mostrarlo a
otro dispositivo. Cada paso tiene un botón principal en azul: "Siguiente convocatoria", "Crear 2 equipos"
y "Abrir partido". Las acciones que deshacen trabajo, destruir equipos, cancelar el
partido y, en un triangular, cerrar la sesión
([paso 5](workflow.es.md#5-cerrar-una-sesión-triangular)), están plegadas en la "Zona de
peligro" al final del paso. Vacía si no hay ningún partido activo.

"Mostrar QR partido", junto a "Abrir partido", abre el enlace de `/match` como código QR,
generado por el core sin ningún servicio externo, con el enlace en texto y un botón para
copiarlo, para que una tablet lo escanee o lo teclee. El enlace lleva `match_token`, nunca
`manage_token`. Cuando otro dispositivo no podría abrirlo, el diálogo explica por qué en
su lugar: `base_url` apunta a esta máquina (`localhost`, `127.0.0.1` o vacía), o
`manage_token` está puesto y `match_token` vacío, así que el enlace sería rechazado. En la
app de Android, encima de ellos hay un interruptor **Compartir el partido en esta red**, con
su ayuda: [Compartir el partido](deployment.es.md#compartir-el-partido).

### Historial

Historial de todos los partidos cerrados, del más reciente al más antiguo, cada fila con
su marcador, cada una desplegable en sus rondas y goles con las acciones para compartirlo,
copiarlo o corregirlo — ver [paso 6](workflow.es.md#6-ver-estadísticas).

### Estadísticas

La clasificación, los máximos goleadores y asistentes, las conexiones letales y las parejas
ganadoras de una temporada o de todo el histórico, con el cambio de posición desde la
convocatoria anterior, a partir de las convocatorias terminadas. Una fila de botones lista
las temporadas con convocatorias terminadas, de la más reciente a la más antigua, y luego
"Histórico"; se abre en la temporada actual, o en la más reciente con convocatorias
terminadas. Tres tarjetas nombran a los líderes en puntos, goles y asistencias, con "+N"
cuando N jugadores más comparten el primer puesto. La clasificación resalta a los tres
primeros; goleadores y asistentes se muestran como barras, y las parejas con las iniciales
de cada jugador. Los números son los de la imagen de estadísticas y los de `/meetup_stats` de
Telegram. Los partidos jugados, victorias, empates, derrotas, goles, asistencias y puntos de cada
jugador salen en la clasificación, de la temporada o de todo el histórico. No necesita un
bot de Telegram.

### Ajustes

Los ajustes del club, la página de apuntarse, y después la copia de seguridad y el traslado del club, sin acceso al
servidor.

Los **ajustes** editan `config.toml` desde la página, en tarjetas: "Club" (`name`),
"Convocatoria por defecto" (`default_week_day`, `default_hour`, `location`, y
`meetup_capacity` con botones − y +), "Colores de los equipos" (`team_colors`, un selector
por equipo con el círculo y el nombre de cada color), "Idioma y fechas" (`locale`,
`display_date_format`) y "Plugins", una fila plegada por plugin declarado con sus claves
propias: un formulario si tiene un
[esquema de ajustes](plugins/README.es.md#esquema-de-ajustes), como los incluidos, con las
claves que el formulario deja fuera, si las hay, como TOML en "Otras claves"; si no, un cuadro de texto
TOML. Un campo vacío quita su clave. El interruptor de cada fila apaga o enciende su plugin
al momento, aparte del resto del formulario: apagarlo escribe `enabled = false` en la tabla
del plugin y el núcleo deja de ejecutarlo, con sus ajustes conservados y aún editables;
encenderlo quita la clave. Como al guardar, se reinician el listener y todos los plugins. En cuanto cambia un campo, una barra sobre las
pestañas cuenta los cambios sin guardar, con "Descartar" y "Guardar y reiniciar". Al guardar se comprueba el
resultado con el mismo lector que carga el archivo al arrancar, se reescribe `config.toml`
conservando sus comentarios y se reinician el listener y los plugins con él; después la página se recarga. Un TOML
inválido, o una clave que no es editable, se rechaza y no cambia nada. Una clave fijada por
una variable `PYBALL_*` aparece de solo lectura con un candado y el nombre de la variable:
cámbiala allí. No se editan desde `/manage`,
así que van en `config.toml`: `base_url`, `api_port`, `listen_address`, `data_dir`, `icons_dir`, todos los
tokens, los ajustes de alertas y el `command`, los `scopes` y los tokens de cada plugin,
porque `command` permitiría ejecutar programas en el servidor a quien tenga el token. El servidor se reinicia justo después de responder; si ese reinicio falla, el archivo vuelve
al estado anterior y el log dice por qué. Si no
se puede escribir `config.toml` (un montaje de solo lectura, un archivo de otro usuario), la
página dice por qué.

La tarjeta "Página de apuntarse" enciende y apaga [`/signup`](#signup), aparte y al momento:
como al guardar, se reinician el listener y todos los plugins.

- **El interruptor** necesita `manage_token` en `config.toml`: sin él, quien tuviera el enlace
  podría abrir también `/manage`. Una variable `PYBALL_CORE_SIGNUP_*` lo bloquea.
- **El enlace** aparece con la página encendida, con "Copiar enlace", para publicarlo en el chat
  del grupo. Apagar y volver a encender la página lo conserva. **Enlace nuevo** lo reemplaza:
  el anterior deja de funcionar, y quien ya reclamó su nombre sigue entrando, incluso desde el
  enlace anterior. La tarjeta avisa si `base_url` apunta a esta máquina, porque ningún otro
  dispositivo abriría el enlace.
- **Nombres reclamados** lista quién ha reclamado el suyo y cuándo. **Liberar** deja un nombre
  libre para que lo reclame el jugador de verdad. Si alguien cogió un nombre que no es suyo,
  usa también **Enlace nuevo** y envíalo solo al club, o podrá reclamarlo otra vez.

La app de Android no tiene esta tarjeta, porque otros dispositivos no llegan a su servidor.

La tarjeta "Copia de seguridad" reúne exportar e importar.
**Exportar** descarga un
`.zip` con `data/` (con el estado de los plugins, sin `data/backups/` ni los nombres reclamados en la página de apuntarse) y las claves del club
de `config.toml`: nunca un token, `base_url`, un puerto, una alerta, ni el `command` o los
`scopes` de un plugin. Un comentario al principio lo avisa, y cada clave omitida queda como
una línea comentada y en blanco (`# manage_token = ""`) en su tabla, para que nada arranque
con ella. **Exportar con secretos**, plegado debajo en "Avanzado", descarga `data/` y todo `config.toml`; pide
confirmación antes, porque el archivo contiene tokens y comandos: trátalo como una
contraseña. Sirve para restaurar un servidor entero a mano, no por importación.

**Importar** toma un `.zip` y, tras una confirmación, reemplaza `data/` por completo, sin
mezclar, salvo los nombres reclamados en la página de apuntarse, que se quedan: antes guarda el `data/` actual como `.zip` en `data/backups/`, vuelve a leer los
eventos y reinicia los plugins. El zip se comprueba antes de reemplazar nada: una ruta fuera
de `data/`, un archivo inesperado o un JSON que PyBall no sabe leer lo rechazan y dejan
`data/` intacto.

Si el zip trae un `config.toml`, una pantalla de revisión muestra antes lo que cambiaría
importar sus ajustes, como un diff con cada valor actual en rojo (`-`) y el nuevo en verde
(`+`), y lo que se **ignora**: el `command` y los `scopes` de cada plugin,
los tokens, las claves de infraestructura, las alertas, los plugins que este servidor no
declara y las claves que fija una variable `PYBALL_*`. **Importar los datos y los ajustes**
aplica solo los ajustes editables, con las mismas comprobaciones que un guardado;
**Importar solo los datos** deja `config.toml` como está.

## `/match`

La página de marcador, abierta en el dispositivo que lleva el partido en directo.

La pantalla sigue encendida mientras se muestra un partido, hasta guardar su última ronda.

Tras 20 segundos sin tocarla, la página pasa a una pantalla de reposo, negra para ahorrar
batería: la hora con los minutos en grande (las horas se ven atenuadas), la cuenta atrás
del "Cambio de portero" si su cronómetro está en marcha, y el marcador sobre el color de
cada equipo. Con el móvil en horizontal, el reloj queda entre los dos resultados. Todo se
mueve unos píxeles cada minuto, para que nada se quede marcado en la pantalla. Toca en
cualquier sitio para volver. Nunca aparece al corregir un resultado pasado.

Bajo la fecha del partido, tres pestañas:

### Tiempo

Dos tarjetas:

- **Cambio de portero**: una cuenta atrás para las peñas que rotan porteros por tiempo.
  Elige la duración del turno (1–15 minutos, 6 por defecto) y toca "Iniciar cronómetro":
  cuenta atrás, suena y la pantalla parpadea al llegar a cero, y vuelve a empezar sola para
  el siguiente turno — sin tener que tocar nada entre rotaciones.
- **Aviso de fin de partido**: un interruptor para un sonido unos minutos (1–15, 5 por
  defecto) antes de cada hora en punto, con la hora a la que sonará ("Próximo: 20:55"). Si
  se activa cuando a la hora ya le queda menos que eso, espera a la siguiente. Desactívalo
  para cambiar sus minutos.

El botón de altavoz de cada tarjeta reproduce su sonido para comprobar el volumen; el del
cambio de portero se oculta mientras corre. El primer toque es además lo que habilita el
sonido en el móvil. Los dos
son locales del dispositivo (no se comparten con otros `/match`) y sobreviven a recargar la
página. La pestaña se oculta al corregir un resultado pasado, y muestra el marcador arriba a
la derecha. Mientras el cronómetro
corre, una pequeña pastilla con la cuenta atrás aparece arriba a la derecha en
las otras pestañas — tócala para volver aquí. Al recargar la página el navegador
vuelve a bloquear el sonido; la pastilla muestra entonces un altavoz tachado hasta que cualquier toque
lo reactiva.

### Jugadores

El marcador, cada resultado sobre el color de su equipo, y la cuadrícula para marcar: toca
a un jugador para registrar un gol y luego a quien le asistió — ver
[paso 4](workflow.es.md#4-seguir-el-partido). El botón del goleador pasa a ser "Sin
asistente", así que un doble toque en el goleador registra un gol sin asistencia. El lado
del otro equipo ofrece "En propia de" el goleador, que cuenta para ese equipo, y
"Cancelar".

Entre el marcador y la cuadrícula, una franja muestra el último gol con un botón
"Deshacer" que lo quita; la franja muestra entonces el gol anterior. Se oculta al corregir
un resultado pasado.

Todos los jugadores caben en la pantalla sin desplazarla: los botones y sus nombres se
reparten la altura que hay, y desde 8 jugadores en un equipo el marcador ocupa una sola
fila.

### Resultados

El marcador y, debajo, los goles del partido, el más reciente primero: la hora de cada uno,
el color de su equipo, el goleador y el asistente, o "En propia" y el equipo para el que
cuenta. El botón ⋮ de un gol abre sus acciones: corregir el goleador o el asistente, o
borrarlo. "Terminar y guardar el partido" cierra el partido con su marcador; pide un segundo
toque.

## `/signup`

La página de apuntarse, donde los jugadores se apuntan o se borran ellos mismos de la
convocatoria activa, sin Telegram. Todo el club la abre con un mismo enlace. Está apagada por
defecto y, mientras lo esté, el enlace lo dice.

- **¿Quién eres?** La primera vez, el jugador elige su nombre entre los jugadores del club, y
  una cookie lo recuerda durante un año desde la última visita. Un nombre reclamado en un
  navegador sale en gris como "Ya reclamado" en los demás, que no pueden cogerlo ni cambiarlo.
  Quien no está en la lista pide al gestor que lo añada.
- **La convocatoria:** un solo botón, "Apuntarme" o "Borrarme", sobre cuántos jugadores hay
  apuntados respecto a la capacidad y la convocatoria tal como la muestra `/manage` para
  copiarla, con el nombre propio destacado. Un titular ve los nombres de todos los apuntados;
  un suplente, solo los de los suplentes. Si el jugador no puede apuntarse, la página dice por
  qué.
- **¿No eres tú?** libera el nombre, para que el navegador elija otro y cualquiera con el
  enlace pueda reclamarlo.

Las reglas son las de la convocatoria: los jugadores se apuntan o se borran hasta que se hacen
los equipos, un titular puede apuntarse aunque se supere la capacidad y un suplente solo se
apunta durante una [búsqueda de suplentes](workflow.es.md#2-gestionar-la-convocatoria).

Un nombre reclamado pertenece a un navegador: el que llevan dentro las apps de mensajería y el
del propio móvil guardan cookies distintas, así que conviene abrir el enlace siempre igual.

## Documentación relacionada

- [docs/workflow.es.md](workflow.es.md) — el comportamiento paso a paso detrás de estas
  páginas.
- [docs/setup.es.md](setup.es.md) — tokens de acceso y cómo se protege cada página.
