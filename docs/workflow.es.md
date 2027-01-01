# Flujo de la aplicación

🇬🇧 [English](workflow.md) | 🇪🇸 Español

Este documento recorre la vida completa de un partido en PyBall: crearlo, generar
equipos, jugarlo, y cerrarlo — cubriendo los dos formatos de partido que soporta PyBall.
Todos los pasos se pueden hacer desde las páginas web `/manage` y `/match`; donde
también existe un comando de Telegram (solo con el plugin
[telegram](plugins/telegram/README.es.md) activado), se indica junto al paso.

La pestaña Actual de `/manage` muestra una convocatoria en tres pasos: **1. Crear
convocatoria**, **2. Apuntarse** y **3. Equipos y partido**. El paso actual está abierto,
los anteriores se pliegan en una sola línea ✓ con su resumen y los siguientes quedan
en gris. Los pasos 2 y 3 de abajo son esos pasos; la convocatoria los deja por el
Historial al cerrarse. Mientras el club no tiene jugadores, el paso 1 empieza con una
lista de tareas: revisar los ajustes, añadir a los jugadores y crear la primera
convocatoria.

## Los dos formatos de partido

Cada partido usa uno de dos formatos, decidido al generar los equipos:

- **Clásico (2 equipos):** un equipo juega contra otro en un único partido de ~1 hora.
  Es el formato tradicional — equipo A contra equipo B, un marcador final.
- **Triangular (3 equipos):** tres equipos comparten una sesión de partidos cortos
  repetidos con una regla automática de "el ganador se queda" (detalles en
  [Las reglas del triangular](#las-reglas-del-triangular) más abajo). PyBall calcula
  quién juega a continuación después de cada resultado — nadie tiene que aplicar las
  reglas a mano.

Nada más del flujo cambia según el formato — crear el partido, gestionar la
convocatoria, y ver estadísticas funciona igual en ambos casos.

## 1. Crear un partido

Un partido (meetup) es una sesión programada: una fecha, una hora, una ubicación, y una
convocatoria de jugadores.

- **`/manage`:** pega el texto de la convocatoria (una línea con su fecha y luego una
  lista de titulares y suplentes, uno por línea) en la primera caja y pulsa
  "Reconocer jugadores". PyBall lee la fecha de la primera línea escrita en
  `display_date_format`, con los nombres de días y meses en el idioma del `locale`, y
  rechaza una convocatoria que no la tenga; `/manage` escribe igual las fechas de las
  convocatorias que copia, para que se puedan volver a pegar. Empareja cada nombre con tu
  base de datos de jugadores mediante coincidencia difusa, marca cualquier cosa ambigua o no reconocida
  para que la resuelvas, y te deja excluir suplentes. Los paréntesis forman parte
  del nombre, como en "Diego (José G)"; escribe las notas entre corchetes, como en
  "Bruno [portero]", y PyBall las ignora. Un jugador que aparece dos veces se
  marca como repetido, y no puedes confirmar hasta que cada uno aparezca una sola vez. Confirmar crea el partido con esa convocatoria — si hay un chat de
  Telegram de titulares configurado, el mensaje de convocatoria con botones
  "✔ Unirse" / "✖ Salir" se publica ahí automáticamente, para que los jugadores se
  apunten o se bajen ellos mismos tocando un botón. El chat de suplentes **no** se
  avisa en este momento — mira el [paso 2](#2-gestionar-la-convocatoria) para abrirlo a
  los suplentes cuando estés listo.
- **[siesta](plugins/siesta/README.es.md#el-siguiente-partido):** con `open_next_meetup = true`,
  el siguiente partido se crea en cuanto termina uno, como lo haría "Siguiente
  convocatoria" en `/manage`.

## 2. Gestionar la convocatoria

Antes de generar los equipos todavía puedes ajustar quién juega. En Telegram, los
titulares normalmente lo hacen ellos mismos con los botones "✔ Unirse" / "✖ Salir" del
paso 1.

- **[`/signup`](pages.es.md#signup):** con la página de apuntarse encendida, los jugadores se
  apuntan o se borran ellos mismos desde un enlace que comparte todo el club.
- **`/manage`:** "Editar" abre el mismo modo de edición que los equipos:
  quitar, reemplazar o buscar y añadir jugadores, y luego "Guardar convocatoria".
- **Capacidad:** cada partido se juega con un número de jugadores, su capacidad, que
  empieza en `meetup_capacity` de `config.toml`. Cámbiala para un partido desde
  "Capacidad" en `/manage` (p. ej. 12 para un 6 contra 6, o 15 para un 7 contra 8 con
  un suplente que rota); el siguiente partido vuelve a empezar en el valor por defecto.
- **Búsqueda de suplentes:** "Buscar suplentes" en `/manage` (o un plugin, a través
  de la API de plugins) abre una búsqueda mientras los apuntados no llegan a la
  capacidad. Si hay un chat de suplentes configurado, Telegram publica ahí un mensaje
  aparte con sus propios botones "✔ Unirse" / "✖ Salir". Abrirla es un paso manual y
  deliberado, para que los titulares tengan prioridad unos días antes de buscar
  suplentes.

  La búsqueda se cierra sola en cuanto los apuntados llegan a la capacidad, lo complete
  un titular o un suplente, y el mensaje de suplentes se edita a "✅ Completo" sin
  botones, así ningún suplente se cuela antes de que generes los equipos. También puedes
  cerrarla a mano con "Cerrar búsqueda", o bajando la capacidad a los apuntados que
  tienes. Con la convocatoria llena no se puede abrir una búsqueda: sube antes la
  capacidad (10 → 12) y luego busca. Si la subiste y se desapunta gente hasta volver al
  valor por defecto, la capacidad vuelve al valor por defecto: con 11 apuntados buscando
  12, una baja os deja en 10 y la búsqueda queda completa. Los titulares pueden seguir
  apuntándose.

## 3. Generar equipos

Aquí es donde eliges el formato del partido:

- **`/manage`:** pulsa "Crear 2 equipos" para un partido clásico, o "Crear 3
  equipos" para un triangular ("Rehacer con 2" y "Rehacer con 3" cuando ya hay equipos). Los equipos se generan con un algoritmo equilibrado
  (ponderado por resultados recientes y estadísticas heredadas, si están configuradas) o
  de forma aleatoria. También puedes abrir "Editar" después para mover,
  reemplazar, añadir o quitar jugadores de cualquier equipo manualmente (el mismo panel
  funciona con 2 o 3 equipos), intercambiar las plantillas de dos equipos con los botones
  "A ↔ B", o cambiar la fecha y la ubicación del partido.

Los equipos se ven como una tarjeta cada uno, en su color, con el portero marcado "POR";
las tres de un triangular van una debajo de otra, y el equipo que descansa en la ronda en
juego lleva "Espera". "Copiar" da los mismos equipos como texto para el chat.

En cuanto se asignan los equipos, el primer partido ya está listo para seguir — no hace
falta ningún paso extra de "arrancar".

Los porteros y las posiciones de campo (ver
[docs/data-directory.es.md](data-directory.es.md#dataplayersjson)) se gestionan
automáticamente en el algoritmo equilibrado: un jugador marcado como `portero` es
candidato a convertirse en el portero designado de su equipo para la sesión —
ponderado por un dato histórico de goles encajados, así que ningún equipo tiene uno
garantizado, pero los mejores porteros disponibles tienden a acabar en equipos
distintos. El resto de posiciones (`defensa`/`centrocampista`/`delantero`) se usan como
una señal más suave para evitar amontonar en un mismo equipo a todos los jugadores de
una misma posición. El algoritmo puntúa a cada jugador con sus goles, asistencias y victorias,
mezclando esta temporada con todo el historial, y mantiene a los más fuertes en equipos
distintos. El nivel de un jugador (de 1 a 5, se fija en `/manage`) cuenta tanto como esas
estadísticas, así que dáselo a quienes su juego no refleja. Siempre puedes ver o cambiar quién es el portero de un equipo desde
"Editar".

Nada más existir los equipos, la convocatoria se cierra automáticamente: los
botones "✔ Unirse" / "✖ Salir" de Telegram desaparecen de los mensajes de titulares y
suplentes, y cualquier búsqueda de suplentes abierta se cierra — ya nadie puede
apuntarse ni bajarse una vez que hay equipos.

En cuanto hay equipos, "Abrir partido" es el botón principal del paso, y "Mostrar QR
partido" (la URL de `/match` como código QR y como texto para copiar, con `match_token`
incluido; ver [páginas](pages.es.md#actual)) queda debajo. "Destruir equipos", "Cancelar partido" y, en un triangular,
"Cerrar triangular" están en la "Zona de peligro" plegada al final del paso, y cada uno
pide confirmación, igual que regenerar equipos. En cuanto se registra el primer
resultado, regenerar, cancelar y destruir desaparecen del todo. "Editar"
(reasignar jugadores entre los equipos ya generados, o cambiar la fecha y la ubicación)
sigue funcionando en todo momento.

¿Te lo has pensado mejor? "Destruir equipos" descarta los equipos actuales
y vuelve a la vista de convocatoria, para que puedas
editarla y volver a buscar suplentes. Está disponible hasta que se
registre el primer resultado — a partir de ahí, la única forma de deshacer la sesión
es corregir el resultado después (ver [paso 6](#6-ver-estadísticas)).

## 4. Seguir el partido

Abre `/match` en el dispositivo que vaya a llevar el marcador (móvil, tablet). Muestra
automáticamente el partido pendiente actual — sin configuración manual, sin código QR
que escanear.

- Toca a un jugador para registrar un gol, opcionalmente eligiendo una asistencia.
- Cuando termine, toca "Terminar y guardar el partido" en la pestaña **Resultados** y
  vuelve a tocar para confirmar.
- Si rotáis porteros por tiempo, la pestaña **Tiempo** lleva una cuenta atrás que se
  repite (6 minutos por defecto) y en cada intervalo suena un pitido largo y plano y
  parpadea — ponla en marcha al empezar el partido y cambia de portero en la siguiente
  parada cuando la oigas.
- Para que te avise antes de que se acabe la hora de pista reservada, activa el aviso
  en la misma pestaña **Tiempo** — suena N minutos antes de cada hora en punto (5 por
  defecto, ajustable entre 1 y 15) con un silbato de árbitro ("pi · pi · piiiii"), bien
  distinto del pitido de rotación; los dos pueden estar activos a la vez.

**En un partido clásico**, finalizar el único partido cierra el meetup
automáticamente — se publica un resumen (en Telegram, si está configurado) y el partido
pasa a la pestaña "Historial" de `/manage`.

**En un triangular**, finalizar un partido no cierra el meetup — PyBall calcula el
siguiente emparejamiento según [las reglas](#las-reglas-del-triangular) y `/match`
muestra inmediatamente la siguiente ronda, lista para seguir marcando. Repite el paso 4
tantas rondas como dure la sesión.

## 5. Cerrar una sesión triangular

Como un triangular no tiene un número fijo de rondas, un admin lo cierra explícitamente
cuando se acaba el tiempo de la sesión:

- **`/manage`:** el botón "Cerrar triangular" aparece en la Zona de peligro de la
  pestaña Actual siempre que el partido activo sea un triangular (está oculto en los partidos
  clásicos, que no lo necesitan).

Cerrar publica un resumen que cubre todas las rondas jugadas en la sesión. Un partido
clásico nunca necesita esto — se cierra solo en cuanto termina su único partido.

## 6. Ver estadísticas

- **`/manage` → pestaña "Historial":** una lista de todos los partidos cerrados, del
  más reciente al más antiguo, cada fila con su ubicación, cuántos jugaron y su marcador
  (en un triangular, los puntos de cada equipo). Toca uno para desplegarlo: el marcador en
  casillas del color de cada equipo y los goles en orden (minuto, color del equipo,
  goleador · asistente). Un triangular añade arriba su clasificación y muestra cada ronda.
  "Compartir imagen y texto" comparte la imagen de estadísticas de la temporada a fecha
  de ese partido con su resumen para el chat; debajo quedan "Copiar texto", "Imagen" y
  "Corregir", para arreglar un resultado mal introducido.
  En el resumen para el chat de un partido clásico, la convocatoria de cada equipo muestra los
  goles/asistencias/goles en propia de cada jugador, seguida de una lista cronológica
  de eventos bajo `*GOLES:*`. En un triangular, el resumen empieza con la convocatoria
  de cada equipo (con estadísticas de cada jugador en toda la sesión) y su récord de
  victorias/empates/derrotas (ej. `⚪ White (1V 1E 0D)`), y luego cada ronda muestra
  solo su marcador y su propia lista de eventos. El mensaje de Telegram al terminar un
  partido usa este mismo formato.
- **`/manage` → pestaña "Estadísticas":** la clasificación de la temporada, los máximos
  goleadores y asistentes, las conexiones letales y las parejas ganadoras, con botones
  para temporadas pasadas y para todo el histórico. El registro, los goles y las
  asistencias de cada jugador salen en la clasificación. Funciona sin bot de Telegram. En
  "Jugadores", "Ficha" en el menú ⋮ de un jugador abre su ficha: los mismos números de cada una de las últimas cinco temporadas y
  de todo el histórico, para ver su evolución, con "Todas" para las más antiguas.
- **Telegram:** `/meetup_stats [season|alltime]` (`temporada`, `historico`) publica las estadísticas de
  temporada o históricas como imagen. La clasificación ordena por puntos; a igualdad de
  puntos, va primero quien haya jugado menos partidos.

## Las reglas del triangular

PyBall aplica estas reglas automáticamente después de cada resultado registrado — nunca
necesitas calcular a mano quién juega a continuación:

- Cada partido se cronometra y arbitra fuera de la app (normalmente 7 minutos) — PyBall
  solo registra un marcador final, no lleva una cuenta atrás en directo.
- El equipo que llegue primero a 2 goles gana inmediatamente, sea cual sea el marcador
  del rival (2 a 0 y 2 a 1 son ambos victorias inmediatas para el equipo que llegó
  primero a 2). Si no, gana quien vaya por delante cuando se pite el final.
- Un equipo puede jugar como máximo 3 partidos consecutivos antes de tener que
  descansar, incluso si acaba de ganar.
- **En una victoria:** el ganador se queda a jugar contra el equipo que esperaba — salvo
  que el ganador ya lleve 3 victorias seguidas, en cuyo caso el ganador descansa y el
  equipo que acaba de perder se queda a jugar contra el que esperaba.
- **En un empate:** descansa el equipo con más partidos consecutivos jugados; el otro se
  queda. Un empate en el primerísimo partido de la sesión (ambos equipos empatados) se
  decide con una elección aleatoria en su lugar.
- Quién descansa en el primerísimo partido de la sesión también se elige al azar.
- La sesión no tiene duración ni número de partidos fijo — dura hasta que un admin la
  cierra (ver [paso 5](#5-cerrar-una-sesión-triangular)).

## Documentación relacionada

- [docs/pages.es.md](pages.es.md) — un recorrido estructural por las pestañas y
  pantallas de cada página.
- [docs/setup.es.md](setup.es.md) — instalar, configurar y ejecutar PyBall.
- [docs/data-directory.es.md](data-directory.es.md) — dónde se guardan los partidos,
  jugadores y resultados en disco.
