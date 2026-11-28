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

"""The Rust core's round-trip fixtures match what the Python core writes today."""

import importlib.util
import shutil
from pathlib import Path

FIXTURES = Path(__file__).parents[2] / "core" / "tests" / "fixtures"


def test_expected_is_the_python_core_resave_of_data(tmp_path):
    """Re-saving core/tests/fixtures/data/ gives the committed expected/, byte for byte."""
    spec = importlib.util.spec_from_file_location("regenerate", FIXTURES / "regenerate.py")
    assert spec and spec.loader
    regenerate = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(regenerate)
    shutil.copytree(FIXTURES / "data", tmp_path / "data")

    regenerate.regenerate(tmp_path)

    written = sorted(
        p.relative_to(tmp_path / "expected") for p in tmp_path.glob("expected/**/*.*")
    )
    committed = sorted(
        p.relative_to(FIXTURES / "expected") for p in FIXTURES.glob("expected/**/*.*")
    )
    assert written == committed
    for relative in written:
        assert (tmp_path / "expected" / relative).read_bytes() == (
            FIXTURES / "expected" / relative
        ).read_bytes(), relative
