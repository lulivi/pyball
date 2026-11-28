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
"""Workspace initialisation for first-time deployment setup."""

from __future__ import annotations

import os
import sys
from importlib.resources import files
from pathlib import Path


def init_workspace(config_path: Path) -> None:
    """Generate a deployment workspace and exit without starting the app.

    Args:
        config_path: Path where config.toml will be written; all other files go in
            the same directory.
    """
    workspace = config_path.parent.resolve()
    compose_path = workspace / "compose.yaml"
    env_path = workspace / ".env"
    readme_path = workspace / "README.md"

    errors = []
    if config_path.exists():
        errors.append(f"config.toml already exists in {workspace}")
    if compose_path.exists():
        errors.append(f"compose.yaml already exists in {workspace}")
    if env_path.exists():
        errors.append(f".env already exists in {workspace}")
    if errors:
        for msg in errors:
            print(f"Error: {msg}", file=sys.stderr)
        sys.exit(1)

    print(f"Bootstrapping pyball workspace in {workspace} ...")

    for rel in ("data", "data/meetups", "logs", "plugins"):
        (workspace / rel).mkdir(parents=True, exist_ok=True)
        print(f"  Created  {rel}/")

    config_path.write_text(_template("config.toml"), encoding="utf-8")
    print("  Written  config.toml")

    compose_path.write_text(_template("compose.yaml"), encoding="utf-8")
    print("  Written  compose.yaml")

    env_path.write_text(_env_template(), encoding="utf-8")
    print("  Written  .env")

    if readme_path.exists():
        print("  Skipped  README.md (already exists)")
    else:
        readme_path.write_text(_template("README.md"), encoding="utf-8")
        print("  Written  README.md")

    print()
    print("Next steps:")
    print("  1. Edit config.toml with your settings")
    print("  2. Edit .env -- set PORT to the local port you want to expose")
    print("  3. docker compose up -d")


def _template(name: str) -> str:
    """Return the workspace file ``name`` from pyball/templates/, shared with the Rust core."""
    return files("pyball").joinpath("templates", name).read_text(encoding="utf-8")


def _env_template() -> str:
    """Return the .env content with auto-detected UID and GID."""
    return f"UID={os.getuid()}\n" f"GID={os.getgid()}\n" "PORT=8000\n" "TAG=latest\n"
