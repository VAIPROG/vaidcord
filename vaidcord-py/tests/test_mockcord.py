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
        api.inspect_fsm(app)
        await api.inject_message(123, 2, "keep")
        for user, text in [(42, "!join"), (43, "!join"), (43, "Bee"), (42, "Luna"),
                           (42, "yes"), (43, "yes")]:
            await api.ask(text, dispatcher=app, channel_id=124, user_id=user, timeout_ms=0)
        rows = await api.list_messages(124)
        replies = [row["content"] for row in reversed(rows) if row["author"]["bot"]]
        assert replies == ["Your name?", "Your name?", "Confirm?", "Confirm?",
                           "Welcome Luna", "Welcome Bee"]
        steps = [e["data"] for e in reversed(await api.events()) if e["type"] == "FSM_STEP"]
        assert [s["after"] for s in steps] == ["Signup:name"] * 2 + ["Signup:confirm"] * 2 + [None] * 2
        assert steps[-1]["before"] == "Signup:confirm"
        assert [s["user_id"] for s in await api.states()] == ["43", "42"]
        assert "Luna" not in str(steps)
        assert await api.reset_channel(124) == 12
        assert await api.list_messages(124) == []
        assert (await api.list_messages(123))[0]["content"] == "keep"


@pytest.mark.asyncio
async def test_ignore_without_starting():
    from unittest import SkipTest

    mock = MockCord("missing")

    @mock.ignore(reason="offline")
    @mock.dispatch
    async def skipped(api):
        pytest.fail("ignored scenario executed")

    with pytest.raises(SkipTest, match="offline"):
        await skipped()


@pytest.mark.asyncio
@pytest.mark.skipif(not os.getenv("MOCKCORD_BIN"), reason="requires Rust MockCord binary")
async def test_injected_errors():
    from vaidcord.errors import ForbiddenError

    mock = MockCord(os.environ["MOCKCORD_BIN"])

    @mock.event.http_error(403)
    async def scenario(api):
        await api.inject_message(123, 42, "guest")
        with pytest.raises(ForbiddenError):
            await api.send_message(123, {"content": "lost"})
        assert len(await api.list_messages(123)) == 1
        assert any(e["data"].get("injected") for e in await api.events())

    await scenario()


@pytest.mark.asyncio
@pytest.mark.skipif(not os.getenv("MOCKCORD_BIN"), reason="requires Rust MockCord binary")
async def test_gateway_resume():
    import asyncio

    mock = MockCord(os.environ["MOCKCORD_BIN"])

    @mock.event.drop_connection
    async def scenario(api):
        bot = api.bot()
        received = asyncio.Event()

        @bot.on_message()
        async def handler(message):
            if message.content == "recovered":
                received.set()

        task = asyncio.create_task(bot.start())
        try:
            async with asyncio.timeout(8):
                while not any(e["type"] == "RESUMED" for e in await api.events()):
                    if task.done():
                        await task
                        pytest.fail("bot exited before resuming")
                    await asyncio.sleep(0.05)
                await api.inject_message(123, 42, "recovered")
                await received.wait()
        finally:
            task.cancel()
            await task

    await scenario()


@pytest.mark.asyncio
@pytest.mark.skipif(not os.getenv("MOCKCORD_BIN"), reason="requires Rust MockCord binary")
async def test_mockcord_profiles_and_retry():
    import base64

    from vaidcord.errors import RateLimitError

    avatar = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII="
    async with MockCord(os.environ["MOCKCORD_BIN"]) as api:
        await api.inject_message(123, 42, "hello")
        guest = await api.set_profile(42, username="Luna", avatar="data:image/png;base64," + avatar)
        assert (await api.list_messages(123))[0]["author"] == guest
        url = f"http://127.0.0.1:18081/avatars/42/{guest['avatar']}"
        async with aiohttp.ClientSession() as session:
            async with session.get(url) as response:
                assert await response.read() == base64.b64decode(avatar)
            async with session.patch("http://127.0.0.1:18081/api/v10/mock/users/42",
                                     json={"avatar": "https://example.org/photo"}) as response:
                assert response.status == 400
            await api.set_profile(42, avatar=None)
            async with session.get(url) as response:
                assert response.status == 404
        local = await api.set_profile(42, global_name="月", bio="Only in MockCord")
        assert local["bio"] == "Only in MockCord"
        public = await api.fetch_user(42)
        assert public["global_name"] == "月" and "bio" not in public
        assert (await api.list_messages(123))[0]["author"] == public
        assert "Only in MockCord" not in str(await api.events())
        assert "bio" not in await api.set_profile(42, bio=None)
        await api.modify_current_user({"username": "VIA test"})
        assert (await api.get_current_user())["username"] == "VIA test"
        await api.http_error(429)
        with pytest.raises(RateLimitError):
            await api.send_message(123, {"content": "retry"})
        await api.send_message(123, {"content": "retry"})
        rows = await api.list_messages(123)
        assert [row["content"] for row in rows] == ["retry", "hello"]
        assert rows[0]["author"]["username"] == "VIA test"
        assert any(e["data"].get("status") == 429 for e in await api.events())
        assert avatar not in str(await api.events())


@pytest.mark.asyncio
@pytest.mark.skipif(not os.getenv("MOCKCORD_BIN"), reason="requires Rust MockCord binary")
async def test_guild_search_with_repeated_ids():
    async with MockCord(os.environ["MOCKCORD_BIN"]) as api:
        await api.inject_message(123, 2, "SDK +&猫")
        match = await api.inject_message(124, 42, "SDK +&猫")
        await api.inject_message(124, 43, "SDK +&猫")
        result = await api.search_guild_messages(
            999, content="sdk +&猫", channel_id=[123, 124], author_id=[2, "42"],
            sort_order="desc", limit=1, offset=0,
        )
        assert result["total_results"] == 2
        assert result["messages"][0][0]["id"] == match["id"]


@pytest.mark.asyncio
@pytest.mark.skipif(not os.getenv("MOCKCORD_BIN"), reason="requires Rust MockCord binary")
async def test_confirmation_gateway():
    from vaidcord import confirm

    mock = MockCord(os.environ["MOCKCORD_BIN"])

    @mock.dispatch
    async def scenario(api):
        with pytest.raises(ValueError):
            confirm("Join?", "🎵" * 49)
        async with aiohttp.ClientSession() as session:
            async with session.ws_connect("http://127.0.0.1:18081/gateway") as socket:
                assert (await socket.receive_json(timeout=2))["op"] == 10
                await socket.send_json({"op": 2, "d": {"token": "local", "intents": 0}})
                assert (await socket.receive_json(timeout=2))["t"] == "READY"
                message = await api.send_message(123, confirm("Join?", "room"))
                assert (await socket.receive_json(timeout=2))["t"] == "MESSAGE_CREATE"
                click = await api.click_button(123, int(message["id"]), "room:yes", user_id=42)
                event = await socket.receive_json(timeout=2)
                assert event["t"] == "INTERACTION_CREATE"
                assert event["d"] == click
                assert click["member"]["user"]["id"] == "42"
                await api.create_interaction_response(
                    int(click["id"]), click["token"], {"type": 4, "data": {"content": "Joined!"}},
                )
                assert (await socket.receive_json(timeout=2))["d"]["content"] == "Joined!"

    await scenario()


@pytest.mark.asyncio
@pytest.mark.skipif(not os.getenv("MOCKCORD_BIN"), reason="requires Rust MockCord binary")
async def test_oauth_and_widget():
    async with MockCord(os.environ["MOCKCORD_BIN"]) as api:
        assert "openid" in (await api.get_current_authorization("mock-user"))["scopes"]
        assert (await api.get_user_info("mock-user"))["sub"] == "2"
        assert (await api.get_bot_application_info())["id"] == "1"
        assert await api.get_public_keys() == {"keys": []}
        assert (await api.get_guild_widget_png(999, "banner3")).startswith(b"\x89PNG\r\n\x1a\n")
        with pytest.raises(ValueError):
            await api.get_guild_widget_png(999, "bad")
        with pytest.raises(ValueError):
            await api.get_user_info("")


@pytest.mark.asyncio
@pytest.mark.skipif(not os.getenv("MOCKCORD_BIN"), reason="requires Rust MockCord binary")
async def test_webhook_lifecycle_and_reply():
    from vaidcord.errors import NotFoundError

    mock = MockCord(os.environ["MOCKCORD_BIN"])

    @mock.dispatch
    async def scenario(api):
        await api.send_message(123, {"content": "old"})
        prompt = await api.inject_message(123, 42, "!ping")
        hook = api.local_webhook()
        assert (await hook.fetch())["channel_id"] == "123"
        msg = await hook.send({"content": "ping", "username": "Build"})
        assert msg["webhook_id"] == "7" and msg["author"]["username"] == "Build"
        assert (await hook.edit(msg["id"], "done"))["content"] == "done"
        assert (await hook.get_message(msg["id"]))["content"] == "done"
        with pytest.raises(NotFoundError):
            await hook.delete_message(prompt["id"])
        await hook.delete_message(msg["id"])
        with pytest.raises(NotFoundError):
            await hook.get_message(msg["id"])
        await hook.thread(124).send("silent", wait=False)
        assert (await api.list_messages(124))[0]["content"] == "silent"
        with pytest.raises(NotFoundError):
            await api.wait_for_reply(prompt, timeout_ms=0)
        sent = await api.send_message(123, {"content": "pong"})
        assert await api.wait_for_reply(prompt, timeout_ms=0) == sent

    await scenario()


@pytest.mark.asyncio
@pytest.mark.skipif(not os.getenv("MOCKCORD_BIN"), reason="requires Rust MockCord binary")
async def test_independent_guilds_and_voice_rooms():
    import asyncio

    mock = MockCord(os.environ["MOCKCORD_BIN"])

    @mock.dispatch
    async def scenario(api):
        a = await api.create_guild("North")
        b = await api.create_guild("South")
        assert a != b
        first = await api.create_voice_channel(a, "Studio")
        second = await api.create_voice_channel(a, "Green room")
        third = await api.create_voice_channel(b, "Studio")
        assert len({first, second, third}) == 3
        for count, tier in [(14, 3), (7, 2), (2, 1), (0, 0)]:
            assert (await api.set_boosts(a, count))["premium_tier"] == tier
        icon = "data:image/png;base64,iVBORw0KGgo="
        await api.patch(f"/guilds/{a}", json={"icon": icon, "description": "live"})
        assert (await api.get(f"/guilds/{a}"))["icon"] == icon
        assert (await api.get(f"/guilds/{b}"))["icon"] is None
        assert len(await api.get(f"/guilds/{b}/channels")) == 1
        template = await api.post(f"/guilds/{a}/templates", json={"name": "North copy"})
        assert len(template["serialized_source_guild"]["channels"]) == 2
        assert not await api.get(f"/guilds/{b}/templates")
        invite = await api.post(f"/channels/{first}/invites", json={})
        assert invite["guild"]["id"] == str(a)
        assert not await api.get(f"/guilds/{b}/invites")
        async with aiohttp.ClientSession() as session:
            def join(channel):
                return session.ws_connect(f"ws://127.0.0.1:18081/voice/{channel}")

            async with join(first) as sender, join(first) as peer, join(second) as local, join(third) as remote:
                frame = bytes(1920)
                await sender.send_bytes(frame)
                assert await peer.receive_bytes(timeout=2) == frame
                for isolated in (local, remote):
                    with pytest.raises(asyncio.TimeoutError):
                        await isolated.receive_bytes(timeout=0.1)

    await scenario()
