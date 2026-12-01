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
"""Runs every declared plugin as a child process: starts, restarts and stops them."""

from __future__ import annotations

import asyncio
import logging
import os
import signal
from collections import deque
from pathlib import Path

from pyball.infrastructure.plugins.auth import PluginCredentials
from pyball.settings import PluginConfig

logger = logging.getLogger(__name__)

LAST_LINES = 10
"""Lines of a plugin's output its crash alert repeats."""

LAST_OUTPUT_CHARS = 2000
"""The most characters of output a crash alert repeats, so it fits one Telegram message."""


class PluginSupervisor:  # pylint: disable=too-many-instance-attributes
    """Keeps each plugin running; a crash is logged and restarted, never fatal to the core.

    A plugin gets PYBALL_API_URL, PYBALL_API_TOKEN and PYBALL_PLUGIN_NAME in its
    environment and runs in its own process group from ``cwd``. Its output goes to the
    log, one record per line. Each restart is a warning that says how the plugin ended and,
    when it failed, its last lines of output. Restarts wait ``min_backoff``, doubling up to
    ``max_backoff``; a run that lasted ``stable_after`` seconds resets the wait.
    """

    def __init__(  # pylint: disable=too-many-arguments
        self,
        plugins: list[PluginConfig],
        credentials: PluginCredentials,
        api_url: str,
        cwd: Path,
        *,
        min_backoff: float = 1.0,
        max_backoff: float = 60.0,
        stable_after: float = 60.0,
        stop_timeout: float = 10.0,
    ) -> None:
        """Prepare to run ``plugins``; nothing starts until start()."""
        self._plugins = plugins
        self._credentials = credentials
        self._api_url = api_url
        self._cwd = cwd
        self._min_backoff = min_backoff
        self._max_backoff = max_backoff
        self._stable_after = stable_after
        self._stop_timeout = stop_timeout
        self._stopping = asyncio.Event()
        self._processes: dict[str, asyncio.subprocess.Process] = {}
        self._tasks: list[asyncio.Task[None]] = []

    def start(self) -> None:
        """Start every plugin."""
        self._tasks = [asyncio.create_task(self._keep_running(p)) for p in self._plugins]

    async def stop(self) -> None:
        """Stop restarting, send SIGTERM to every plugin, and SIGKILL what outlives the wait."""
        self._stopping.set()
        running = [p for p in self._processes.values() if p.returncode is None]
        for process in running:
            _signal_group(process, signal.SIGTERM)
        if running:
            _, late = await asyncio.wait(
                [asyncio.create_task(p.wait()) for p in running], timeout=self._stop_timeout
            )
            if late:
                for process in running:
                    if process.returncode is None:
                        _signal_group(process, signal.SIGKILL)
        await asyncio.gather(*self._tasks, return_exceptions=True)

    async def _keep_running(self, plugin: PluginConfig) -> None:
        backoff = self._min_backoff
        loop = asyncio.get_running_loop()
        while not self._stopping.is_set():
            started = loop.time()
            ending, output = "stopped", ""
            try:
                ending, output = await self._run_once(plugin)
            except Exception:  # pylint: disable=broad-except
                logger.exception("Plugin %s failed", plugin.name, extra={"plugin": plugin.name})
            if self._stopping.is_set():
                return
            if loop.time() - started >= self._stable_after:
                backoff = self._min_backoff
            logger.warning(
                "Plugin %s %s; restarting in %.0fs%s",
                plugin.name,
                ending,
                backoff,
                f"\nLast output:\n{output}" if output else "",
                extra={"plugin": plugin.name},
            )
            try:
                await asyncio.wait_for(self._stopping.wait(), timeout=backoff)
            except asyncio.TimeoutError:
                pass
            backoff = min(backoff * 2, self._max_backoff)

    async def _run_once(self, plugin: PluginConfig) -> tuple[str, str]:
        """Run ``plugin`` until it exits; return how it ended and, after a failure, its output.

        The output is its last ``LAST_LINES`` lines, cut to the last ``LAST_OUTPUT_CHARS``.
        """
        env = {
            **os.environ,
            "PYBALL_API_URL": self._api_url,
            "PYBALL_API_TOKEN": self._credentials.token_for(plugin.name),
            "PYBALL_PLUGIN_NAME": plugin.name,
        }
        try:
            process = await asyncio.create_subprocess_exec(
                *plugin.command,
                cwd=self._cwd,
                env=env,
                stdin=asyncio.subprocess.DEVNULL,
                stdout=asyncio.subprocess.PIPE,
                stderr=asyncio.subprocess.STDOUT,
                start_new_session=True,
            )
        except OSError as exc:
            return f"could not start: {exc}", ""
        self._processes[plugin.name] = process
        if self._stopping.is_set():  # stop() began while it was spawning
            _signal_group(process, signal.SIGKILL)
        logger.info("Plugin %s started (pid %d)", plugin.name, process.pid)
        plugin_logger = logging.getLogger(f"pyball.plugins.{plugin.name}")
        last: deque[str] = deque(maxlen=LAST_LINES)
        assert process.stdout is not None
        try:
            async for raw in process.stdout:
                line = raw.decode(errors="replace").rstrip()
                plugin_logger.info("%s", line)
                last.append(line)
        finally:
            if process.returncode is None and not self._stopping.is_set():
                _signal_group(process, signal.SIGKILL)  # its output stopped being readable
        code = await process.wait()
        if code < 0:
            return f"was killed by signal {-code}", "\n".join(last)[-LAST_OUTPUT_CHARS:]
        if code > 0:
            return f"exited with code {code}", "\n".join(last)[-LAST_OUTPUT_CHARS:]
        return "exited with code 0", ""


def _signal_group(process: asyncio.subprocess.Process, sig: signal.Signals) -> None:
    """Signal the plugin's whole process group, so its own children stop with it."""
    try:
        os.killpg(process.pid, sig)
    except ProcessLookupError:
        pass
