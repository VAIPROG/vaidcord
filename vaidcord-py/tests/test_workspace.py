import os
from dataclasses import replace
from unittest.mock import AsyncMock

import aiohttp
import pytest

from vaidcord import MockCord
from vaidcord.errors import ForbiddenError, NotFoundError

pytestmark = [
    pytest.mark.asyncio,
    pytest.mark.skipif(not os.getenv("MOCKCORD_BIN"), reason="requires MockCord"),
]


async def test_independent_bot_identities_and_channels():
    async with MockCord(os.environ["MOCKCORD_BIN"]) as api:
        channel = await api.create_channel("space")
        client = await api.create_bot("Orbit")
        bot = client.bot()
        try:
            assert (await bot.get_current_user()).id == client.bot_id
            assert (await api.get_current_user())["id"] == "1"
            async with (
                aiohttp.ClientSession() as session,
                session.ws_connect("ws://127.0.0.1:18081/gateway") as ws,
            ):
                assert (await ws.receive_json())["op"] == 10
                await ws.send_json({"op": 2, "d": {"token": f"local-{client.bot_id}"}})
                assert (await ws.receive_json())["d"]["user"]["username"] == "Orbit"
                assert (
                    await bot.modify_channel(channel, name="launch")
                ).name == "launch"
                assert (await ws.receive_json())["t"] == "CHANNEL_UPDATE"
                sent = bot.parser.parse_message(await bot.send_message(channel, "go"))
                assert (await ws.receive_json())["d"]["author"]["id"] == str(
                    client.bot_id
                )
            assert any(c.id == channel for c in await bot.list_guild_channels(999))
            assert (
                await bot.fetch_message(channel, sent.id)
            ).author.id == client.bot_id
            assert (await sent.edit(content="changed")).content == "changed"
            with pytest.raises(ForbiddenError):
                await api.edit_message(channel, sent.id, {"content": "forged"})
            await sent.add_reaction("💜")
            await api.add_reaction(channel, sent.id, "💜")
            assert len(await api.list_reactions(channel, sent.id, "💜")) == 2
            assert not await bot.list_super_reactions(channel, sent.id, "💜", after=1)
            await sent.delete()
            with pytest.raises(NotFoundError):
                await bot.fetch_message(channel, sent.id)
            await bot.delete_channel(channel)
            with pytest.raises(NotFoundError):
                await api.list_messages(channel)
            with pytest.raises(ForbiddenError):
                await api.delete_channel(123)
            events = {row["type"] for row in await api.events()}
            assert {
                "BOT_CREATE",
                "CHANNEL_CREATE",
                "CHANNEL_DELETE",
                "MESSAGE_REACTION_ADD",
            } <= events
        finally:
            await bot.stop()
            await client.close()


async def test_history_checkpoints_and_bound_messages():
    async with MockCord(os.environ["MOCKCORD_BIN"]) as api:
        bot = api.bot()
        try:
            rows = [
                bot.parser.parse_message(await bot.send_message(123, text))
                for text in ("first", "second", "third")
            ]
            first, second, third = rows
            assert [m.id async for m in bot.iter_messages(123, limit=2)] == [
                third.id,
                second.id,
            ]
            assert [m.id async for m in bot.iter_messages(123, after=first.id)] == [
                second.id,
                third.id,
            ]
            assert [
                m.id async for m in bot.iter_messages(123, before=second.id, limit=None)
            ] == [first.id]
            assert not [m async for m in bot.iter_messages(123, after=third.id)]
            assert (await bot.list_messages(123, around=second.id, limit=1))[
                0
            ].id == second.id
            for opts in ({"limit": -1}, {"before": 8, "after": 1}):
                with pytest.raises(ValueError):
                    await anext(bot.iter_messages(123, **opts))
            detached = replace(first, bot=None)
            for method, args in [
                ("reply", ("a",)),
                ("answer", ("b",)),
                ("delete", ()),
                ("edit", ()),
                ("pin", ()),
                ("unpin", ()),
                ("add_reaction", ("x",)),
            ]:
                with pytest.raises(RuntimeError, match="bound"):
                    await getattr(detached, method)(*args)
            service = AsyncMock()
            bound = replace(second, bot=service)
            await bound.pin()
            await bound.unpin()
            service.pin_message.assert_awaited_once_with(123, second.id)
            service.unpin_message.assert_awaited_once_with(123, second.id)
            bot.list_messages = AsyncMock(return_value=rows[::-1])
            for opts in ({"before": second.id}, {"after": third.id}):
                with pytest.raises(RuntimeError, match="advance"):
                    await anext(bot.iter_messages(123, **opts))
        finally:
            await bot.stop()


async def test_gateway_rejects_unknown_local_identity():
    async with MockCord(os.environ["MOCKCORD_BIN"]), aiohttp.ClientSession() as session:
        async with session.ws_connect("ws://127.0.0.1:18081/gateway") as ws:
            await ws.receive_json()
            await ws.send_json({"op": 2, "d": {"token": "local-987654321"}})
            assert (await ws.receive()).data == 4004


async def test_button_response_uses_the_secondary_application():
    from vaidcord import confirm

    async with MockCord(os.environ["MOCKCORD_BIN"]) as api:
        bot = await api.create_bot("Quiz")
        try:
            sent = await bot.send_message(123, confirm("Continue?", "next"))
            click = await api.click_button(123, int(sent["id"]), "next:yes")
            assert click["application_id"] == str(bot.bot_id)
            await bot.create_interaction_response(
                int(click["id"]),
                click["token"],
                {
                    "type": 4,
                    "data": {"content": "Continuing"},
                },
            )
            assert (await bot.wait_for_reply(sent))["author"]["id"] == str(bot.bot_id)
        finally:
            await bot.close()
