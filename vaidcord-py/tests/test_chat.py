from unittest.mock import AsyncMock

import pytest

from vaidcord import MockCordClient


@pytest.mark.parametrize("invalid", [True, 0, -1, 2**64, "../messages"])
@pytest.mark.asyncio
async def test_chat_validates_paths_before_requests(invalid):
    bot = MockCordClient().bot()
    with pytest.raises(ValueError):
        bot.chat(invalid)
    with pytest.raises(ValueError):
        await bot.chat(123).get(invalid)


@pytest.mark.asyncio
async def test_chat_keeps_mentions_disabled(monkeypatch):
    bot = MockCordClient().bot()
    chat = bot.chat(123)
    message = {
        "id": "99",
        "channel_id": "123",
        "author": {"id": "7", "username": "local"},
    }
    for method in ("send_message", "reply", "edit_message"):
        monkeypatch.setattr(bot, method, AsyncMock(return_value=message))
    assert (await chat.say("@everyone")).id == 99
    assert (await chat.reply(99, "<@7>")).id == 99
    await chat.edit(99, "@here")
    for method in (bot.send_message, bot.reply, bot.edit_message):
        assert method.await_args.kwargs["allowed_mentions"] == {"parse": []}
    assert bot.reply.await_args.kwargs["mention_author"] is False
