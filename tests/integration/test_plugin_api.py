# Copyright (c) 2026 Luis Liñán
#
# Permission is hereby granted, free of charge, to any person obtaining a copy
# of this software and associated documentation files (the "Software"), to deal
# in the Software without restriction, including without limitation the rights
# to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
# copies of the Software, and to permit persons to whom the Software is
# furnished to do so, subject to the following conditions:
#
# The above copyright notice and this permission notice shall be included in all
# copies or substantial portions of the Software.
#
# THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
# IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
# FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
# AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
# LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
# OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
# SOFTWARE.

"""Integration tests for the /api/v1 plugin API over JSON persistence."""

# pylint: disable=redefined-outer-name

from datetime import datetime

import pytest
import pytest_asyncio
from httpx import ASGITransport, AsyncClient

from pyball.application.container import Container
from pyball.infrastructure.http.app import create_app
from pyball.infrastructure.plugins.api import event_stream
from pyball.infrastructure.plugins.auth import PluginCredentials
from pyball.infrastructure.plugins.event_log import EventLogNotifier
from pyball.settings import AppSettings, Paths, PluginConfig, PyballConfig

DATE = "2026-11-25T20:00"
_SIESTA = PluginConfig(
    "siesta", ("./siesta",), frozenset({"players:read", "meetups:read", "meetups:write"})
)
_READER = PluginConfig("reader", ("./reader",), frozenset({"meetups:read"}))


@pytest.fixture
def container(tmp_path):
    """A real container over a temp data directory, with 12 regulars."""
    settings = AppSettings(
        pyball=PyballConfig(location="Campo", name="Test", manage_token="manage-tok"),
        paths=Paths(workspace=tmp_path),
    )
    real = Container(settings)
    for i in range(12):
        real.create_player().execute(f"Regular_{i:02d}", "regular")
    return real


@pytest.fixture
def credentials():
    """Credentials for a siesta-like plugin and a read-only one."""
    return PluginCredentials([_SIESTA, _READER], manage_token="manage-tok")


@pytest_asyncio.fixture
async def siesta(container, credentials):
    """An HTTP client authenticated as the siesta plugin."""
    app = create_app(
        container,
        EventLogNotifier(container.event_log),
        manage_token="manage-tok",
        plugin_credentials=credentials,
    )
    headers = {"Authorization": f"Bearer {credentials.token_for('siesta')}"}
    async with AsyncClient(
        transport=ASGITransport(app=app), base_url="http://test/api/v1", headers=headers
    ) as client:
        yield client


async def _meetup_with(siesta, count: int) -> dict:
    meetup = (await siesta.post("/meetups", json={"date": DATE})).json()
    players = (await siesta.get("/players")).json()
    for player in players[:count]:
        meetup = (await siesta.put(f"/meetups/{meetup['id']}/players/{player['id']}")).json()
    return meetup


@pytest.mark.asyncio
async def test_siesta_draw_trims_to_capacity_and_builds_teams(siesta, container):
    """12 signed up for 10: one lineup call keeps 10 and builds two teams, as one event."""
    meetup = await _meetup_with(siesta, 12)
    before = container.event_log.last_id

    resp = await siesta.put(
        f"/meetups/{meetup['id']}/lineup",
        json={"players": meetup["players"][:10], "team_algorithm": "balanceado"},
    )

    body = resp.json()
    assert resp.status_code == 200
    assert len(body["players"]) == 10
    assert sorted(len(t["players"]) for t in body["teams"]) == [5, 5]
    assert [e["type"] for e in container.event_log.after(before)] == ["meetup.updated"]


@pytest.mark.asyncio
async def test_short_roster_opens_a_search_that_the_tenth_join_closes(siesta, container):
    """9 of 10: open a search; the 10th player closes it and the log says so."""
    meetup = await _meetup_with(siesta, 9)
    opened = await siesta.post(f"/meetups/{meetup['id']}/substitute-search")
    assert opened.json()["substitute_search"] is True

    tenth = (await siesta.get("/players")).json()[9]
    joined = (await siesta.put(f"/meetups/{meetup['id']}/players/{tenth['id']}")).json()

    assert joined["substitute_search"] is False
    types = [e["type"] for e in container.event_log.after(0)]
    assert types[-2:] == ["player.joined", "substitute_search.closed"]


@pytest.mark.asyncio
async def test_full_roster_cannot_search_until_capacity_rises(siesta):
    """10 of 10 refuses a search; raising the capacity to 12 allows it."""
    meetup = await _meetup_with(siesta, 10)
    assert (await siesta.post(f"/meetups/{meetup['id']}/substitute-search")).status_code == 409

    resized = await siesta.put(f"/meetups/{meetup['id']}/capacity", json={"capacity": 12})
    assert resized.json()["capacity"] == 12
    assert (await siesta.post(f"/meetups/{meetup['id']}/substitute-search")).status_code == 200


@pytest.mark.asyncio
async def test_reopening_an_open_search_announces_nothing(siesta, container):
    """A plugin that repeats the call after a restart doesn't post a second callup."""
    meetup = await _meetup_with(siesta, 9)
    await siesta.post(f"/meetups/{meetup['id']}/substitute-search")
    before = container.event_log.last_id

    again = await siesta.post(f"/meetups/{meetup['id']}/substitute-search")

    assert again.status_code == 200
    assert container.event_log.last_id == before


@pytest.mark.asyncio
async def test_create_meetup_with_its_own_capacity(siesta):
    """A plugin can create a 7 vs 8 meetup directly."""
    resp = await siesta.post("/meetups", json={"date": DATE, "capacity": 15})
    assert (resp.status_code, resp.json()["capacity"]) == (201, 15)


@pytest.mark.asyncio
async def test_unknown_player_in_lineup_is_422(siesta):
    """A lineup naming a player PyBall doesn't know is refused."""
    meetup = await _meetup_with(siesta, 2)
    resp = await siesta.put(
        f"/meetups/{meetup['id']}/lineup",
        json={"players": ["11111111-1111-4111-8111-111111111111"]},
    )
    assert resp.status_code == 422


@pytest.mark.asyncio
async def test_read_only_plugin_cannot_write(siesta, credentials):
    """A plugin without meetups:write gets 403 on a write."""
    meetup = await _meetup_with(siesta, 1)
    resp = await siesta.post(
        f"/meetups/{meetup['id']}/substitute-search",
        headers={"Authorization": f"Bearer {credentials.token_for('reader')}"},
    )
    assert resp.status_code == 403


@pytest.mark.asyncio
async def test_openapi_documents_only_the_plugin_api(siesta):
    """The v1 schema lists v1 routes and none of the /manage ones."""
    schema = (await siesta.get("/openapi.json")).json()
    assert "/meetups/{meetup_id}/lineup" in schema["paths"]
    assert not any(path.startswith("/api/meetup") for path in schema["paths"])


@pytest.mark.asyncio
async def test_stream_resumes_after_the_last_seen_event_in_order(container):
    """Reconnecting with the last id seen yields every later event once, then live ones."""
    log = container.event_log
    meetup = container.create_meetup().execute(datetime(2026, 11, 25, 20, 0))
    for _ in range(3):
        log.append("meetup.updated", meetup)

    stream = event_stream(log, log.subscribe(), after=1)
    frames = [await anext(stream) for _ in range(2)]
    log.append("meetup.updated", meetup)  # a live event after the replay
    frames.append(await anext(stream))
    log.close_subscribers()
    with pytest.raises(StopAsyncIteration):
        await anext(stream)

    assert [f["id"] for f in frames] == [2, 3, 4]


@pytest.mark.asyncio
async def test_openapi_describes_each_event_as_an_event_out(siesta):
    """Every event on the stream is an SSE item whose data is an EventOut."""
    schema = (await siesta.get("/openapi.json")).json()
    content = schema["paths"]["/events"]["get"]["responses"]["200"]["content"]
    data = content["text/event-stream"]["itemSchema"]["properties"]["data"]
    assert data["contentSchema"] == {"$ref": "#/components/schemas/EventOut"}
    assert "EventOut" in schema["components"]["schemas"]


@pytest.mark.asyncio
async def test_openapi_declares_bearer_auth(siesta):
    """The schema declares bearer authentication, so /api/v1/docs can send a token."""
    schema = (await siesta.get("/openapi.json")).json()
    assert schema["components"]["securitySchemes"]["HTTPBearer"]["scheme"] == "bearer"
    docs = await siesta.get("/docs")
    assert docs.status_code == 200


async def _closed_meetup(siesta, container) -> dict:
    """A 10-player classic meetup with teams, closed 1-0."""
    meetup = await _meetup_with(siesta, 10)
    await siesta.put(
        f"/meetups/{meetup['id']}/lineup",
        json={"players": meetup["players"], "team_algorithm": "random"},
    )
    container.finish_match().execute(DATE, [], {"A": 1, "B": 0})
    return meetup


@pytest.mark.asyncio
async def test_teams_wear_the_club_colors(siesta):
    """Each team carries the color and emoji of its position, in responses and events."""
    meetup = await _meetup_with(siesta, 10)
    resp = await siesta.put(
        f"/meetups/{meetup['id']}/lineup",
        json={"players": meetup["players"], "team_algorithm": "random"},
    )
    teams = resp.json()["teams"]
    assert [(t["color"], t["emoji"]) for t in teams] == [("blanco", "⚪"), ("negro", "⚫")]


@pytest.mark.asyncio
async def test_finds_a_meetup_by_its_date(siesta):
    """GET /meetups?date= lists the meetup at that date, or nothing."""
    meetup = await _meetup_with(siesta, 0)
    found = (await siesta.get("/meetups", params={"date": DATE})).json()
    missing = (await siesta.get("/meetups", params={"date": "2026-11-26T20:00"})).json()
    assert [m["id"] for m in found] == [meetup["id"]]
    assert missing == []


@pytest.mark.asyncio
async def test_summary_only_for_a_closed_meetup(siesta, container):
    """The summary of an open meetup is a 409; once closed, it holds the score."""
    meetup = await _meetup_with(siesta, 0)
    assert (await siesta.get(f"/meetups/{meetup['id']}/summary")).status_code == 409

    await siesta.delete(f"/meetups/{meetup['id']}")
    closed = await _closed_meetup(siesta, container)
    text = (await siesta.get(f"/meetups/{closed['id']}/summary")).json()["text"]
    assert "Blanco" in text and "1" in text


@pytest.mark.asyncio
async def test_stats_image_is_a_png(siesta, container):
    """GET /stats.png renders the season stats."""
    await _closed_meetup(siesta, container)
    resp = await siesta.get("/stats.png", params={"scope": "alltime"})
    assert resp.status_code == 200
    assert resp.headers["content-type"] == "image/png"
    assert resp.content.startswith(b"\x89PNG")


@pytest.mark.asyncio
async def test_stats_as_of_a_finished_meetup(siesta, container):
    """GET /stats ranks the players; ``until`` names a finished meetup, else 404 or 409."""
    assert (await siesta.get("/stats", params={"until": "nope"})).status_code == 404
    open_meetup = await _meetup_with(siesta, 0)
    assert (await siesta.get("/stats", params={"until": open_meetup["id"]})).status_code == 409
    await siesta.delete(f"/meetups/{open_meetup['id']}")

    closed = await _closed_meetup(siesta, container)
    resp = await siesta.get("/stats", params={"scope": "alltime", "until": closed["id"]})
    body = resp.json()
    assert resp.status_code == 200
    assert body["scope"] == "alltime"
    assert sum(p["matches_played"] for p in body["players"]) == 10


@pytest.mark.asyncio
async def test_settings_need_only_a_valid_token(siesta, credentials):
    """Any plugin reads the settings; no token is a 401."""
    reader = {"Authorization": f"Bearer {credentials.token_for('reader')}"}
    resp = await siesta.get("/settings", headers=reader)
    assert resp.json() == {"display_date_format": "%Y-%m-%d %H:%M", "locale": "en_US.UTF-8"}
    assert (await siesta.get("/settings", headers={"Authorization": ""})).status_code == 401
