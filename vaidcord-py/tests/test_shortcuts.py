import asyncio

import pytest

from vaidcord import ConcurrencyLimit, Intents
from vaidcord.mock import MockCordClient


def test_intent_presets():
    assert Intents.text_commands() == Intents.select(
        Intents.GUILDS, Intents.GUILD_MESSAGES, Intents.MESSAGE_CONTENT, Intents.GUILDS
    ) == 33281
    assert Intents.select() == 0


@pytest.mark.asyncio
async def test_keyed_handlers():
    with pytest.raises(ValueError):
        ConcurrencyLimit(0)
    limit = ConcurrencyLimit(key=lambda e: e)
    ready = asyncio.Event()
    entered = []

    async def handle(event, data):
        entered.append(event)
        if data.get("hold"):
            ready.set()
            await asyncio.Event().wait()
        return event

    first = asyncio.create_task(limit(handle, "a", {"hold": True}))
    await ready.wait()
    queued = asyncio.create_task(limit(handle, "a", {}))
    await asyncio.sleep(0)
    assert await asyncio.wait_for(limit(handle, "b", {}), 1) == "b"
    assert entered == ["a", "b"]
    first.cancel()
    with pytest.raises(asyncio.CancelledError):
        await first
    assert await asyncio.wait_for(queued, 1) == "a"


@pytest.mark.asyncio
async def test_webhook_validation():
    api = MockCordClient()
    try:
        hook = api.webhook(7, "secret")
        assert "secret" not in repr(hook)
        assert hook.thread(8).thread_id == 8 and hook.thread_id is None
        with pytest.raises(ValueError):
            api.webhook(7, "..")
        with pytest.raises(ValueError):
            await hook.get_message("../")
        with pytest.raises(ValueError):
            await api.update_invite_target_users("team", ["12\n34"])
    finally:
        await api.close()
