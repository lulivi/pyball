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
"""Tests for the ParseCallup use case."""

from datetime import datetime, timedelta

import pytest

from pyball.application.meetup.parse_callup import ParseCallup
from pyball.domain.meetup.errors import UnreadableCallupDateError


class FakePlayerRepository:
    """In-memory player repository returning a fixed list."""

    def __init__(self, players=None):
        self.players = players or []

    def find_all(self):
        """Return the fixed player list."""
        return self.players


def _date(text, date_format="%Y-%m-%d %H:%M", locale="en_US.UTF-8", default_hour="20:00"):
    """Return the date ParseCallup reads from ``text``."""
    use_case = ParseCallup(FakePlayerRepository(), default_hour, date_format, locale)
    return use_case.execute(text).date


def test_the_telegram_callup_header_is_read_with_the_club_format():
    """The header the Telegram plugin writes yields its date and time."""
    text = "📅 *Convocatoria:* `2026-12-02 21:30`\n📍 *Campo*\n\n1. Juande\n"
    assert _date(text) == datetime(2026, 12, 2, 21, 30)


def test_spanish_names_are_read_under_a_spanish_locale_accents_optional():
    """Day and month names follow the locale's language, with or without accents."""
    date_format = "%A %-d %B %Y"
    spanish = "es_ES.UTF-8"
    assert _date("Miércoles 2 Diciembre 2026", date_format, spanish) == datetime(
        2026, 12, 2, 20, 0
    )
    assert _date("miercoles 2 diciembre 2026", date_format, spanish) == datetime(
        2026, 12, 2, 20, 0
    )
    assert _date("mié 2 dic 2026", "%a %d %b %Y", spanish) == datetime(2026, 12, 2, 20, 0)


def test_english_names_are_read_under_any_other_locale():
    """A locale that is not Spanish reads English names, and refuses Spanish ones."""
    date_format = "%A %d %B %Y %H:%M"
    assert _date("Wednesday 02 December 2026 19:00", date_format) == datetime(2026, 12, 2, 19, 0)
    with pytest.raises(UnreadableCallupDateError):
        _date("Miércoles 02 Diciembre 2026 19:00", date_format)


def test_a_format_without_a_year_takes_the_coming_date():
    """Without a year, a date more than a week past moves to next year."""
    soon = datetime.now() + timedelta(days=3)
    past = datetime.now() - timedelta(days=30)
    assert _date(soon.strftime("%d/%m"), "%d/%m").year == soon.year
    assert _date(past.strftime("%d/%m"), "%d/%m").year == past.year + 1


def test_a_format_without_a_time_takes_the_default_hour():
    """The default hour fills a format with no time."""
    assert _date("2026-12-02", "%Y-%m-%d", default_hour="18:15") == datetime(2026, 12, 2, 18, 15)


@pytest.mark.parametrize(
    ("text", "date_format"),
    [
        ("", "%Y-%m-%d %H:%M"),
        ("1. Juande\n2. Pepe\n", "%Y-%m-%d %H:%M"),
        ("2026-02-30 20:00", "%Y-%m-%d %H:%M"),
        ("Funday 02 December 2026", "%A %d %B %Y"),
        ("2026-12-02 20:00", "%Y-%m-%d %H:%M %Z"),
    ],
)
def test_a_callup_without_a_readable_date_is_refused(text, date_format):
    """No line in the club's format, an impossible date or an unknown directive."""
    with pytest.raises(UnreadableCallupDateError):
        _date(text, date_format)
