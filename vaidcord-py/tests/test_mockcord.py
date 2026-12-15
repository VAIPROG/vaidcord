import os

import aiohttp
import pytest

from vaidcord.mock import MockCord, client_for_mode


def test_mode_validation():
    with pytest.raises(ValueError):
        client_for_mode("PROD")
    with pytest.raises(ValueError):
        client_for_mode("MOK", "test")


@pytest.mark.asyncio
@pytest.mark.skipif(not os.getenv("MOCKCORD_BIN"), reason="requires Rust MockCord binary")
async def test_managed_mockcord():
    mock = MockCord(os.environ["MOCKCORD_BIN"])

    @mock.dispatch
    async def scenario(api):
        assert await api.list_messages(123) == []
        sent = await api.send_message(123, {"content": "Python online"})
        assert sent["author"]["bot"]
        assert await api.list_messages(123) == [sent]
        async with aiohttp.ClientSession() as session:
            async with session.get("http://127.0.0.1:18081/health", headers={"Origin": "https://example.org"}) as response:
                assert response.status == 403

    await scenario()
    await scenario()


@pytest.mark.asyncio
@pytest.mark.skipif(not os.getenv("MOCKCORD_BIN"), reason="requires Rust MockCord binary")
async def test_mockcord_dialogue():
    from vaidcord import Dispatcher, StatesGroup

    app = Dispatcher()
    form = StatesGroup.create("Signup", "name", "confirm")

    @app.command("join")
    async def join(message, fsm):
        await fsm.advance(form)
        await message.reply("Your name?")

    @app.on_message_state(form.name)
    async def name(message, fsm):
        await fsm.update_data(name=message.content)
        await fsm.advance(form)
        await message.answer("Confirm?")

    @app.on_message_state(form.confirm)
    async def confirm(message, fsm):
        data = await fsm.get_data()
        await message.answer(f"Welcome {data['name']}")
        await fsm.clear()

    async with MockCord(os.environ["MOCKCORD_BIN"]) as api:
        await api.inject_message(123, 2, "keep")
        for user, text in [(42, "!join"), (43, "!join"), (43, "Bee"), (42, "Luna"),
                           (42, "yes"), (43, "yes")]:
            await api.feed_message(app, 124, user, text)
        rows = await api.list_messages(124)
        replies = [row["content"] for row in reversed(rows) if row["author"]["bot"]]
        assert replies == ["Your name?", "Your name?", "Confirm?", "Confirm?",
                           "Welcome Luna", "Welcome Bee"]
        assert await api.reset_channel(124) == 12
        assert await api.list_messages(124) == []
        assert (await api.list_messages(123))[0]["content"] == "keep"
