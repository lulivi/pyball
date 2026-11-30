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
"""Parse callup use case: fuzzy-match players and extract the meetup date."""

import re
import unicodedata
from dataclasses import dataclass
from datetime import datetime, timedelta

from pyball.application.meetup.parse_callup_text import MatchedPlayer, ParseCallupText
from pyball.domain.meetup.errors import UnreadableCallupDateError
from pyball.domain.player.repository import PlayerRepository


@dataclass
class CallupParseOutcome:
    """Result of parsing a callup: matched players plus the extracted date."""

    titulars: list[MatchedPlayer]
    reserves: list[MatchedPlayer]
    date: datetime


class ParseCallup:
    """Use case orchestrating callup text parsing and date extraction."""

    def __init__(
        self,
        player_repository: PlayerRepository,
        default_hour: str,
        date_format: str,
        locale: str,
    ):
        """Initialize with the players and the club's default hour, date format and locale.

        Day and month names are read in Spanish for an ``es`` locale, else in English.
        """
        self.player_repository = player_repository
        self.default_hour = default_hour
        self.date_format = date_format
        self.names = _SPANISH if locale.lower().startswith("es") else _ENGLISH

    def execute(self, text: str) -> CallupParseOutcome:
        """Parse a callup text into matched players and a meetup datetime.

        Raises:
            UnreadableCallupDateError: If no line holds a date in the club's date format.
        """
        players = self.player_repository.find_all()
        result = ParseCallupText().execute(text, players)
        return CallupParseOutcome(
            titulars=result.titulars,
            reserves=result.reserves,
            date=self._extract_date(text),
        )

    def _extract_date(self, text: str) -> datetime:
        """Return the date of the first line that holds one in the club's date format.

        A line is read once cleaned of emoji, markdown and a leading ``Label:``. A format
        without a time takes the default hour; one without a year takes this year, or the
        next one when the date is more than 7 days past.
        """
        pattern = _pattern(self.date_format)
        if pattern is None:
            raise UnreadableCallupDateError(self.date_format)
        for line in text.splitlines():
            cleaned = re.sub(r"^\W+", "", re.sub(r"[*`]", "", line).strip())
            for candidate in (cleaned, re.sub(r"^[^\W\d_][^:]*:\s+", "", cleaned)):
                match = pattern.fullmatch(candidate)
                date = match and self._date(match.groupdict())
                if date:
                    return date
        raise UnreadableCallupDateError(text)

    def _date(self, fields: dict[str, str]) -> datetime | None:
        """Return the date ``fields`` name, or None when they name no valid date."""
        month = fields.get("m") or self._name(fields.get("B") or fields.get("b"), months=True)
        weekday = fields.get("A") or fields.get("a")
        if "d" not in fields or not month:
            return None
        if weekday and not self._name(weekday, months=False):
            return None
        hour, minute = _hour(self.default_hour)
        if "H" in fields:
            hour, minute = int(fields["H"]), int(fields.get("M", 0))
        today = datetime.now()
        year = int(fields["Y"]) if "Y" in fields else None
        if "y" in fields:
            year = 2000 + int(fields["y"])
        try:
            date = datetime(year or today.year, int(month), int(fields["d"]), hour, minute)
            if year is None and date < today - timedelta(days=7):
                date = date.replace(year=today.year + 1)
        except ValueError:
            return None
        return date

    def _name(self, word: str | None, months: bool) -> int | None:
        """Return the 1-based number of month (or weekday) ``word``, full or abbreviated."""
        if not word:
            return None
        names = self.names[0 if months else 1]
        folded = _fold(word)
        for number, name in enumerate(names, start=1):
            if folded in (name, name[:3]):
                return number
        return None


_SPANISH = (
    (
        "enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre "
        "diciembre"
    ).split(),
    "lunes martes miercoles jueves viernes sabado domingo".split(),
)
_ENGLISH = (
    (
        "january february march april may june july august september october november " "december"
    ).split(),
    "monday tuesday wednesday thursday friday saturday sunday".split(),
)

_DIRECTIVES = {
    "d": r"(?P<d>\d{1,2})",
    "m": r"(?P<m>\d{1,2})",
    "Y": r"(?P<Y>\d{4})",
    "y": r"(?P<y>\d{2})",
    "H": r"(?P<H>\d{1,2})",
    "M": r"(?P<M>\d{2})",
    "A": r"(?P<A>[^\W\d_]+)",
    "a": r"(?P<a>[^\W\d_]+)\.?",
    "B": r"(?P<B>[^\W\d_]+)",
    "b": r"(?P<b>[^\W\d_]+)\.?",
}


def _pattern(date_format: str) -> re.Pattern[str] | None:
    """Return the regex of what strftime ``date_format`` writes, or None for another directive.

    It reads %d %m %Y %y %H %M %A %a %B %b, each also with a ``-`` flag, and %%.
    """
    parts = []
    for literal, flag, directive in re.findall(r"([^%]+)|%(-?)(.)", date_format):
        if literal:
            parts.append(r"\s+".join(re.escape(word) for word in literal.split(" ")))
        elif directive == "%" and not flag:
            parts.append("%")
        elif directive in _DIRECTIVES:
            parts.append(_DIRECTIVES[directive])
        else:
            return None
    try:
        return re.compile("".join(parts), re.IGNORECASE)
    except re.error:  # a directive used twice
        return None


def _hour(default_hour: str) -> tuple[int, int]:
    """Return the hour and minute of ``default_hour`` (``HH:MM``), or 20:00 if it holds none."""
    try:
        hour, minute = (int(p) for p in default_hour.split(":", 1))
    except ValueError:
        return 20, 0
    return hour, minute


def _fold(word: str) -> str:
    """Return ``word`` lowercased with its accents removed."""
    decomposed = unicodedata.normalize("NFD", word)
    return "".join(c for c in decomposed if not unicodedata.combining(c)).lower()
