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

"""The plugin's message tables and their lookup."""

import json
import logging
from pathlib import Path

from pyball_telegram import messages


def test_tables_hold_the_same_keys():
    """Every language's table has the keys of English's."""
    lang = Path(messages.__file__).parent / "lang"
    english = set(json.loads((lang / "en.json").read_text(encoding="utf-8")))
    for path in lang.glob("*.json"):
        if "_" not in path.stem:
            assert set(json.loads(path.read_text(encoding="utf-8"))) == english, path.stem


def test_a_locale_layers_over_its_language_over_english():
    """A regional locale reads its own file, then its language's, then English's."""
    messages.load("es_ES.UTF-8")
    assert messages.t("cb_not_in") == "No estás en este meetup."
    messages.load("en_US.UTF-8")
    assert messages.t("cb_not_in") == "You are not in this meetup."


def test_a_locale_without_a_file_warns_naming_what_it_used(caplog):
    """A locale with no file warns once and names the file used and those that exist."""
    with caplog.at_level(logging.WARNING, logger="telegram_plugin"):
        messages.load("es_AR.UTF-8")
    assert messages.t("cb_not_in") == "No estás en este meetup."
    assert [r.getMessage() for r in caplog.records] == [
        "no messages for es_AR, using es; available: en, es, es_ES. "
        "Open a PR to add lang/es_AR.json or put it in the club's data/plugins/telegram/lang/"
    ]


def test_the_c_locale_means_english_without_a_warning(caplog):
    """The C locale states no preference: English, silently."""
    with caplog.at_level(logging.WARNING, logger="telegram_plugin"):
        messages.load("C.UTF-8")
    assert not caplog.records
    assert messages.t("cb_not_in") == "You are not in this meetup."


def test_holes_take_their_params_and_a_missing_key_is_its_name():
    """Holes take their params and a key without a message reads as itself."""
    assert messages.t("players", count=3, capacity=10).startswith("*Jugadores")
    assert messages.t("nope") == "nope"


def test_a_club_file_layers_over_the_built_in_one_and_a_bad_one_is_left_out(tmp_path, caplog):
    """A club file adds a locale and its keys win; a malformed one is warned about and skipped."""
    (tmp_path / "es.json").write_text("{oops", encoding="utf-8")
    (tmp_path / "es_AR.json").write_text('{"cb_not_in": "No estás", "color.red": "colorado"}')
    with caplog.at_level(logging.WARNING, logger="telegram_plugin"):
        messages.load("es_AR.UTF-8", tmp_path)
    assert messages.t("cb_not_in") == "No estás"
    assert messages.t("teams") == "*Equipos:*"
    assert messages.color("red") == "Colorado"
    assert messages.color("blue") == "Azul"
    assert [r.getMessage() for r in caplog.records] == [
        f"ignoring {tmp_path / 'es.json'}: Expecting property name enclosed in double quotes: "
        "line 1 column 2 (char 1)"
    ]
