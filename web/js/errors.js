// The Spanish text of each error code the core answers with (`ErrorOut` in
// openapi.json); `params` are the values the core sends along.

const TEXTS = {
    algorithm_unknown: (p) => `Algoritmo desconocido: '${p.name}'. Los disponibles son balanceado y random.`,
    callup_date_unreadable: () => 'No se puede leer la fecha de la convocatoria.',
    date_invalid: () => 'Fecha no válida. Usa el formato AAAA-MM-DDTHH:MM.',
    forbidden: () => 'No tienes permiso para hacer esto.',
    goal_time_invalid: (p) => `Hora del gol no válida: '${p.time}'.`,
    goalkeeper_not_in_team: () => 'El portero debe ser un jugador de su equipo.',
    internal_error: () => 'Error interno del servidor.',
    invalid_token: () => 'Token no válido.',
    meetup_capacity_too_low: () => 'La capacidad debe ser de al menos 2.',
    meetup_closed: () => 'El partido ya ha terminado.',
    meetup_date_taken: () => 'Ya existe una convocatoria en esa fecha.',
    meetup_full: (p) => `La convocatoria ya tiene ${p.players} de ${p.capacity} jugadores.`,
    meetup_has_no_match: () => 'La convocatoria no tiene ningún partido.',
    meetup_has_no_result: () => 'El partido no tiene resultado.',
    meetup_has_no_teams: () => 'La convocatoria no tiene equipos.',
    meetup_has_result: () => 'La convocatoria ya tiene un resultado registrado.',
    meetup_location_empty: () => 'El lugar no puede estar vacío.',
    meetup_not_active: () => 'Solo se puede cancelar la convocatoria activa.',
    meetup_not_closed: () => 'El partido aún no ha terminado.',
    meetup_not_found: () => 'No se ha encontrado la convocatoria.',
    missing_scope: (p) => `Falta el permiso ${p.scope}.`,
    no_active_match: () => 'No hay ningún partido en juego.',
    no_active_meetup: () => 'No hay ninguna convocatoria activa.',
    no_pending_match: () => 'No hay ningún partido pendiente de resultado.',
    network: () => 'Error de red. Revisa la conexión e inténtalo de nuevo.',
    not_found: () => 'No encontrado.',
    own_goal_with_assistant: () => 'Un gol en propia puerta no puede tener asistente.',
    player_ambiguous: (p) => `Varios jugadores coinciden con '${p.query}': ${p.names.join(', ')}.`,
    player_group_invalid: () => "El grupo debe ser 'regular' o 'substitute'.",
    player_id_invalid: (p) => `Identificador de jugador no válido: '${p.id}'.`,
    player_name_empty: () => 'El nombre no puede estar vacío.',
    player_name_taken: (p) => `Ya existe un jugador llamado "${p.name}".`,
    player_no_match: (p) => `No se ha encontrado al jugador '${p.query}'.`,
    player_not_found: (p) => `No se ha encontrado al jugador '${p.id}'.`,
    player_not_in_meetup: () => 'El jugador no está en esta convocatoria.',
    player_position_invalid: (p) => `Posición no válida: "${p.position}".`,
    players_missing: (p) => `Hacen falta al menos ${p.needed} jugadores para crear equipos.`,
    players_repeated: () => 'Hay jugadores asignados a más de un equipo.',
    query_empty: () => 'El nombre del jugador no puede estar vacío.',
    signup_closed: () => 'La convocatoria ya tiene equipos: no se puede cambiar su lista.',
    team_count_invalid: () => 'El número de equipos debe ser 2 o 3.',
    team_sizes_unbalanced: (p) => `Los equipos pueden diferir como mucho en 1 jugador (${p.sizes.join(' contra ')}).`,
    unauthorized: () => 'Acceso no autorizado.',
};

// The text of `code`, or the bare code when this table lacks it.
export function errorText(code, params = {}) {
    if (code === 'invalid_field') return invalidField(params);
    const text = TEXTS[code];
    return text ? text(params) : `Error inesperado (${code})`;
}

function invalidField({ loc = [], type }) {
    const field = loc.slice(1).join('.') || 'petición';
    return type === 'missing'
        ? `Falta el campo obligatorio: ${field}.`
        : `Valor no válido en ${field}.`;
}
