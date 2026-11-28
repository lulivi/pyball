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

"""Write <dir>/expected/: the Python core's re-save of every file in <dir>/data/.

Usage: uv run python core/tests/fixtures/regenerate.py [<dir>]

<dir> defaults to this folder. Every player and every meetup is saved once, so expected/
is what the Python core writes for each file it can load; the Rust core's round-trip test
compares its own re-save with it. Point <dir> at a copy of a club's backup, with data/ in
it, and run the test with PYBALL_ROUNDTRIP_DIR=<dir> to check real files.
"""

import shutil
import sys
from pathlib import Path

from pyball.infrastructure.persistence.meetup_repository import JsonMeetupRepository
from pyball.infrastructure.persistence.player_repository import JsonPlayerRepository

# config.toml's default meetup_capacity, the one a meetup without the field loads with
DEFAULT_CAPACITY = 10


def regenerate(directory: Path) -> None:
    """Replace ``directory``/expected with the Python core's re-save of its data/."""
    expected = directory / "expected"
    shutil.rmtree(expected, ignore_errors=True)
    shutil.copytree(directory / "data", expected)
    players = JsonPlayerRepository(expected / "players.json")
    for player in players.find_all():
        players.save(player)
    meetups = JsonMeetupRepository(expected / "meetups", DEFAULT_CAPACITY)
    for meetup in meetups.find_all():
        meetups.save(meetup)


if __name__ == "__main__":
    regenerate(Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent)
