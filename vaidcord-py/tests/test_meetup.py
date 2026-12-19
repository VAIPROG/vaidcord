from dataclasses import replace
from pathlib import Path
from unittest.mock import AsyncMock

import pytest

from vaidcord import Bot, Dispatcher, Router
from vaidcord.types import EventType


def test_atomic_module_registration():
    root = Dispatcher()
    first = Router()
    with pytest.raises(ValueError, match="Dispatcher"):
        root.include_modules(lambda: first, Dispatcher)
    with pytest.raises(ValueError, match="Duplicate"):
        root.include_routers(first, first)
    root.include_router(first)
    child = Router()
    first.include_router(child)
    with pytest.raises(ValueError, match="ancestor"):
        child.include_router(first)


@pytest.mark.asyncio
async def test_meetup(monkeypatch):
    monkeypatch.syspath_prepend(str(Path(__file__).parents[1] / "examples"))
    from meetup_rsvp import build_app

    async def send(app, text, channel=1, user=1, is_bot=False):
        event = await Bot(token="local")._parse_event(EventType.MESSAGE_CREATE, {
            "id": "8", "channel_id": "1", "content": text, "author": {"id":"1", "username":"Guest"},
        })
        bot = AsyncMock(spec=Bot)
        event.user = replace(event.user, id=user, bot=is_bot)
        event.channel = replace(event.channel, id=channel)
        event.message = replace(event.message, author=event.user, channel=event.channel, bot=bot)
        await app.feed_event(event)
        if bot.reply.await_count:
            bot.reply.assert_awaited_once()
            return bot.reply.await_args.args[2]
        return None

    app = build_app()
    assert await send(app, "!join", is_bot=True) is None
    assert await send(app, "!join") == "You're in!"
    assert await send(app, "!rsvp") == "Already on the list."
    assert await send(app, "!join", user=2) == "You're in!"
    assert await send(app, "!count") == "Attending: 2"
    assert await send(app, "!count", channel=2) == "Attending: 0"
    assert await send(build_app(), "!count") == "Attending: 0"
    assert await send(app, "!leave") == "See you next time!"
    assert await send(app, "!guests") == "Attending: 1"
