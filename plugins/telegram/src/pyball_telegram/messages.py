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

"""The plugin's messages, from ``lang/<locale>.json`` following the club's locale.

The locale's file over its language's over English's, key by key.
"""

from __future__ import annotations

import json
import logging
import re
from pathlib import Path

logger = logging.getLogger("telegram_plugin")

DEFAULT_LANGUAGE = "en"
_LANG_DIR = Path(__file__).parent / "lang"
_HOLE = re.compile(r"\{(\w+)\}")

_messages: dict[str, str] = {}


def load(locale_name: str) -> None:
    """Load the messages of the club's ``locale_name``, warning when it has no file of its own."""
    global _messages  # pylint: disable=global-statement
    available = sorted(path.stem for path in _LANG_DIR.glob("*.json"))
    exact = re.split(r"[.@]", locale_name)[0]
    language = exact.split("_")[0]
    chain = [
        name for name in dict.fromkeys([DEFAULT_LANGUAGE, language, exact]) if name in available
    ]
    if exact not in available and exact not in ("C", "POSIX"):
        logger.warning(
            "no messages for %s, using %s; available: %s. Open a PR to add lang/%s.json",
            exact,
            chain[-1],
            ", ".join(available),
            exact,
        )
    _messages = {}
    for name in chain:
        _messages.update(json.loads((_LANG_DIR / f"{name}.json").read_text(encoding="utf-8")))


def t(key: str, **params: object) -> str:
    """Return the message ``key`` with each ``{name}`` replaced by ``params['name']``."""
    return _HOLE.sub(lambda hole: str(params.get(hole[1], hole[0])), _messages.get(key, key))


load(DEFAULT_LANGUAGE)
