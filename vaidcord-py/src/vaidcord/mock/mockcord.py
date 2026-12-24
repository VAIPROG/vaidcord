"""Opt-in control of the standalone Rust MockCord process."""

from __future__ import annotations

import asyncio
import shutil
import unittest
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

    def __init__(self, bot_id: int = 1) -> None:
        self.bot_id = int(bot_id)
        self._local_token = "local" if bot_id == 1 else f"local-{self.bot_id}"
        super().__init__(self._local_token, base_url="http://127.0.0.1:18081/api")

        self._scenario_bot: Bot | None = None

    async def create_bot(self, username: str) -> MockCordClient:
        """Return a second local client. Close it when your scenario finishes."""
        user = await self.post("/mock/bots", json={"username": username})
        return MockCordClient(int(user["id"]))

    async def super_react(
        self, channel: int, message: int, user: int, emoji: str, *, present: bool = True
    ) -> None:
        """Set a synthetic user's burst reaction without toggling on retries."""
        await self.post("/mock/reaction", json={
            "channel_id": str(channel), "message_id": str(message), "user_id": str(user),
            "emoji": emoji, "burst": True, "present": present,
        })

    async def create_guild(self, name: str, **fields: Any) -> int:
        guild = await self.post("/mock/guilds", json={"name": name, **fields})
        return int(guild["id"])

    async def set_boosts(self, guild_id: int, count: int) -> dict[str, Any]:
        return await self.put(f"/mock/guilds/{int(guild_id)}/boosts", json={"count": count})

    async def create_voice_channel(self, guild_id: int, name: str) -> int:
        voice = await self.create_guild_channel(guild_id, {"name": name, "type": 2})
        return int(voice["id"])

    async def create_channel(self, name: str) -> int:
        channel = await self.create_guild_channel(999, {"name": name, "type": 0})
        return int(channel["id"])

    def bot(self) -> Bot:
        """Create a bot bound to this local REST and Gateway service."""
        from vaidcord.bot import Bot

        return Bot(
            token=self._local_token, base_url="http://127.0.0.1:18081/api",
            gateway_url="ws://127.0.0.1:18081/gateway", auto_sync_commands=False,
        )

    async def states(self) -> list[dict[str, Any]]:
        """Return the last observed step for each conversation, newest first."""
        return await self.get("/mock/fsm")

    def inspect_fsm(self, dispatcher: Dispatcher) -> None:
        """Report primary FSM labels for guest messages, without storage data."""
        marker = "_mockcord_fsm_observer"

        @dispatcher.outer_middleware(priority=-1, event_types=[EventType.MESSAGE_CREATE])
        async def observe(event: Event, handler: Callable[..., Awaitable[Any]]) -> Any:
            message = event.message
            fsm = event.context.get("fsm")
            if not message or message.author.bot or fsm is None or marker in event.context:
                return await handler(event)
            scope = fsm.key.scope.value
            if scope not in {"guild", "member", "channel", "user"}:
                return await handler(event)
            event.context[marker] = True
            before = event.context.get("fsm_state")
            result = await handler(event)
            await self.post("/mock/fsm", json={
                "channel_id": str(message.channel_id), "message_id": str(message.id),
                "scope": scope, "before": before, "after": await fsm.get_state(),
            })
            return result

    async def events(self) -> list[dict[str, Any]]:
        return await self.get("/mock/events")

    async def drop_connection(self, *, on_connect: bool = False) -> None:
        await self.post("/mock/fault", json={"kind": "drop_connection", "next": on_connect})

    async def http_error(self, status: int) -> None:
        await self.post("/mock/fault", json={"kind": "http_error", "status": status})

    async def index_pending(self, count: int = 1, retry_after: int = 0) -> None:
        await self.post("/mock/fault", json={
            "kind": "index_pending", "count": count, "retry_after": retry_after,
        })

    async def clear_faults(self) -> None:
        await self.post("/mock/fault", json={"kind": "clear"})

    async def set_profile(self, user_id: int, **fields: Any) -> dict[str, Any]:
        """Set username, global_name, local bio or avatar (PNG/JPEG/WebP data URI)."""
        return await self.patch(f"/mock/users/{int(user_id)}", json=fields)

    async def feed_message(
        self, dispatcher: Dispatcher, channel_id: int, user_id: int, content: str
    ) -> Event:
        """Store a guest message and dispatch it once without a Gateway connection."""
        data = await self.inject_message(channel_id, user_id, content)
        if self._scenario_bot is None:
            self._scenario_bot = self.bot()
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

    async def ask(
        self, content: str, *, channel_id: int = 123, user_id: int = 2,
        dispatcher: Dispatcher | None = None, expected: str | None = None, timeout_ms: int = 5000,
    ) -> dict[str, Any]:
        """Send a guest command and await the bot. Supply a dispatcher for offline handlers."""
        if dispatcher is None:
            prompt = await self.inject_message(channel_id, user_id, content)
        else:
            event = await self.feed_message(dispatcher, channel_id, user_id, content)
            prompt = {"id": event.data["id"], "channel_id": channel_id}
        return await self.wait_for_reply(prompt, content=expected, timeout_ms=timeout_ms)

    def local_webhook(self):
        """Incoming webhook for channel 123 on the local server."""
        return self.webhook(7, "mock-hook")

    async def wait_for_reply(
        self, prompt: dict[str, Any], *, content: str | None = None, timeout_ms: int = 5000,
    ) -> dict[str, Any]:
        """Find the first bot message after the prompt, including an already delivered reply."""
        return await self.post("/mock/wait", json={
            "channel_id": str(prompt["channel_id"]), "after": str(prompt["id"]),
            "author_id": str(self.bot_id), "content": content, "timeout_ms": timeout_ms,
        })

    async def inject_message(self, channel_id: int, user_id: int, content: str) -> dict[str, Any]:
        return await self.post("/mock/messages", json={
            "channel_id": str(channel_id), "user_id": str(user_id), "content": content,
        })

    async def click_button(
        self, channel_id: int, message_id: int, custom_id: str, *, user_id: int = 2,
    ) -> dict[str, Any]:
        """Click a stored button and dispatch INTERACTION_CREATE to connected bots."""
        return await self.post("/mock/click", json={
            "channel_id": str(channel_id), "message_id": str(message_id),
            "custom_id": custom_id, "user_id": str(user_id),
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


class ScenarioEvents:
    """Each decorator runs its own isolated scenario, like dispatch."""

    def __init__(self, mock: MockCord) -> None:
        self.mock = mock

    def drop_connection(self, test):
        @self.mock.dispatch
        async def run(api, *args, **kwargs):
            await api.drop_connection(on_connect=True)
            return await test(api, *args, **kwargs)

        return run

    def http_error(self, status: int):
        def decorate(test):
            @self.mock.dispatch
            async def run(api, *args, **kwargs):
                await api.http_error(status)
                return await test(api, *args, **kwargs)

            return run
        return decorate


class MockCord:
    @staticmethod
    def ignore(test=None, *, reason: str = "Ignored MockCord scenario"):
        """Mark a scenario skipped in pytest/unittest without starting a process."""
        skip = unittest.skip(reason)
        return skip(test) if test is not None else skip

    def __init__(self, binary: str = "mockcord") -> None:
        self.event = ScenarioEvents(self)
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
