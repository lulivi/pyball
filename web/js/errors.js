// The text of each error code the core answers with (`ErrorOut` in openapi.json), in
// English for every club; `params` are the values the core sends along.

const TEXTS = {
    algorithm_unknown: (p) => `Unknown algorithm '${p.name}'. Available: balanceado, random.`,
    callup_date_unreadable: () => 'Cannot read the callup date.',
    date_invalid: () => 'Invalid date. Use the format YYYY-MM-DDTHH:MM.',
    forbidden: () => 'You are not allowed to do this.',
    goal_time_invalid: (p) => `Invalid goal time: '${p.time}'.`,
    goalkeeper_not_in_team: () => 'A goalkeeper must be a player of their team.',
    internal_error: () => 'Internal server error.',
    invalid_token: () => 'Invalid token.',
    meetup_capacity_too_low: () => 'Capacity must be at least 2.',
    meetup_closed: () => 'The match is already finished.',
    meetup_date_taken: () => 'A meetup already exists at that date.',
    meetup_full: (p) => `The roster already has ${p.players} of ${p.capacity} players.`,
    meetup_has_no_match: () => 'The meetup has no match.',
    meetup_has_no_result: () => 'The match has no result.',
    meetup_has_no_teams: () => 'The meetup has no teams.',
    meetup_has_result: () => 'The meetup already has a recorded result.',
    meetup_location_empty: () => 'Location cannot be empty.',
    meetup_not_active: () => 'Only the active meetup can be cancelled.',
    meetup_not_closed: () => 'The match is not finished yet.',
    meetup_not_found: () => 'Meetup not found.',
    missing_scope: (p) => `Missing scope ${p.scope}.`,
    network: () => 'Network error. Check your connection and try again.',
    no_active_match: () => 'No match is being played.',
    no_active_meetup: () => 'There is no active meetup.',
    no_pending_match: () => 'No pending match to record a result for.',
    not_found: () => 'Not found.',
    own_goal_with_assistant: () => 'An own goal cannot have an assistant.',
    player_ambiguous: (p) => `Several players match '${p.query}': ${p.names.join(', ')}.`,
    player_group_invalid: () => "Group must be 'regular' or 'substitute'.",
    player_id_invalid: (p) => `Invalid player ID: '${p.id}'.`,
    player_name_empty: () => 'Name cannot be empty.',
    player_name_taken: (p) => `A player named "${p.name}" already exists.`,
    player_no_match: (p) => `Player '${p.query}' not found.`,
    player_not_found: (p) => `Player '${p.id}' not found.`,
    player_not_in_meetup: () => 'The player is not in this meetup.',
    player_position_invalid: (p) => `Invalid position: "${p.position}".`,
    players_missing: (p) => `At least ${p.needed} players are needed to create teams.`,
    players_repeated: () => 'Some players are assigned to more than one team.',
    query_empty: () => 'The player name cannot be empty.',
    signup_closed: () => 'The meetup already has teams: its roster cannot change.',
    team_count_invalid: () => 'The number of teams must be 2 or 3.',
    team_sizes_unbalanced: (p) => `Team sizes may differ by at most 1 player (${p.sizes.join(' vs ')}).`,
    unauthorized: () => 'Unauthorized.',
};

// The text of `code`, or the bare code when this table lacks it.
export function errorText(code, params = {}) {
    if (code === 'invalid_field') return invalidField(params);
    const text = TEXTS[code];
    return text ? text(params) : `Unexpected error (${code})`;
}

function invalidField({ loc = [], type }) {
    const field = loc.slice(1).join('.') || 'request';
    return type === 'missing'
        ? `Missing required field: ${field}.`
        : `Invalid value in ${field}.`;
}
