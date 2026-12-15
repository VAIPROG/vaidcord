"""Opt-in control of the standalone Rust MockCord process."""

from __future__ import annotations

import asyncio
import shutil
from collections.abc import Awaitable, Callable
from pathlib import Path
from typing import TYPE_CHECKING, Any

from vaidcord.api_client import APIClient
from vaidcord.types import EventType

if TYPE_CHECKING:
    from vaidcord.bot import Bot
    from vaidcord.dispatcher import Dispatcher
    from vaidcord.types import Event


class MockCordClient(APIClient):
    """Connect to an already running local server."""

    def __init__(self) -> None:
        super().__init__("local", base_url="http://127.0.0.1:18081/api")

        self._scenario_bot: Bot | None = None

    async def feed_message(
        self, dispatcher: Dispatcher, channel_id: int, user_id: int, content: str
    ) -> Event:
        """Store a guest message and dispatch it once without a Gateway connection."""
        from vaidcord.bot import Bot

        data = await self.inject_message(channel_id, user_id, content)
        if self._scenario_bot is None:
            self._scenario_bot = Bot(
                token="local", base_url="http://127.0.0.1:18081/api",
                gateway_url="ws://127.0.0.1:18081/gateway", auto_sync_commands=False,
            )
        event = await self._scenario_bot._parse_event(EventType.MESSAGE_CREATE, data)
        await dispatcher.feed_event(event)
        return event

    async def close(self) -> None:
        try:
            if self._scenario_bot is not None:
                await self._scenario_bot.stop()
                self._scenario_bot = None
        finally:
            await super().close()

    async def inject_message(self, channel_id: int, user_id: int, content: str) -> dict[str, Any]:
        return await self.post("/mock/messages", json={
            "channel_id": str(channel_id), "user_id": str(user_id), "content": content,
        })

    async def reset_channel(self, channel_id: int) -> int:
        result = await self.post("/mock/reset", json={"channel_id": str(channel_id)})
        return int(result["removed"])


def client_for_mode(mode: str, token: str = "") -> APIClient:
    if mode == "MOCK":
        return MockCordClient()
    if mode == "PROD" and token.strip():
        return APIClient(token)
    raise ValueError("Expected MOCK or PROD with a token")


class MockCord:
    def __init__(self, binary: str = "mockcord") -> None:
        self.binary = binary
        self._process: asyncio.subprocess.Process | None = None

    @staticmethod
    async def install(source: Path) -> None:
        """Install from an explicitly selected local checkout with Cargo."""
        cargo = shutil.which("cargo")
        if not cargo:
            raise RuntimeError("Cargo is required to install MockCord from source")
        proc = await asyncio.create_subprocess_exec(
            cargo, "install", "--locked", "--path", str(source)
        )
        if await proc.wait():
            raise RuntimeError("MockCord installation failed")

    async def __aenter__(self) -> MockCordClient:
        if self._process is not None:
            raise RuntimeError("MockCord is already running")
        proc = await asyncio.create_subprocess_exec(
            self.binary, stdout=asyncio.subprocess.PIPE
        )
        self._process = proc
        try:
            assert proc.stdout is not None
            line = await asyncio.wait_for(proc.stdout.readline(), timeout=10)
            if line.strip() != b"MockCord http://127.0.0.1:18081":
                raise RuntimeError("MockCord failed to start. Check port 18081")
            self.client = MockCordClient()
            return self.client
        except BaseException:
            await self._stop()
            raise

    async def _stop(self) -> None:
        proc = self._process
        if proc is not None:
            if proc.returncode is None:
                try:
                    proc.terminate()
                except ProcessLookupError:
                    pass
            await proc.wait()
            self._process = None

    async def __aexit__(self, *exc: object) -> None:
        try:
            await self.client.close()
        finally:
            await self._stop()

    def dispatch(self, test: Callable[..., Awaitable[Any]]) -> Callable[..., Awaitable[Any]]:
        """Run an async scenario with a fresh local server as its first argument."""
        async def run(*args: Any, **kwargs: Any) -> Any:
            async with self as client:
                return await test(client, *args, **kwargs)

        return run
