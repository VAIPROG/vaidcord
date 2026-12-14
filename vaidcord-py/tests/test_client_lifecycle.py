import asyncio
from types import SimpleNamespace
from unittest.mock import AsyncMock, call

import pytest

from vaidcord import Bot
from vaidcord.commands import CommandContext
from vaidcord.errors import RateLimitError


def test_command_context_conversions():
    empty = CommandContext({})
    assert empty.guild_id is None and empty.name is None and empty.options == {}
    for key in ["int", "float", "bool", "str"]:
        assert getattr(empty, "option_" + key)("x") is None
        with pytest.raises(KeyError):
            getattr(empty, "require_" + key)("x")
    opts = {
        "count": "2",
        "flag": True,
        "zero": 0,
        "y": "on",
        "n": "off",
        "bad": "maybe",
    }
    ctx = CommandContext(
        {
            "guild_id": "42",
            "data": {
                "name": "test",
                "options": [
                    None,
                    {},
                    *[{"name": k, "value": v} for k, v in opts.items()],
                ],
            },
        }
    )
    assert ctx.options == opts
    assert (
        ctx.guild_id == 42
        and ctx.name == "test"
        and ctx["guild_id"] == ctx.get("guild_id")
    )
    assert ctx.option_bool("zero") is False
    assert ctx.option_bool("n") is False
    assert ctx.require_bool("y") and ctx.require_bool("flag")
    assert ctx.require_str("count") == ctx.option_str("count") == "2"
    assert ctx.require_int("count") == ctx.option_int("count") == 2
    assert ctx.require_float("count") == ctx.option_float("count") == 2.0
    assert ctx.require_int("flag") == ctx.option_int("flag") == 1
    assert ctx.require_float("flag") == ctx.option_float("flag") == 1.0
    with pytest.raises(ValueError):
        ctx.require_bool("bad")


@pytest.mark.asyncio
async def test_gateway_reconnect_and_state():
    bot = Bot(
        token="test",
        compress=True,
        shard_count=2,
        shard_id=1,
        presence={"status": "online"},
    )
    bot.api_client.request = AsyncMock(return_value={"url": "wss://initial"})
    first, second = AsyncMock(), AsyncMock()
    first.closed = second.closed = False
    session = SimpleNamespace(ws_connect=AsyncMock(side_effect=[first, second]))
    bot._create_session = AsyncMock(return_value=session)
    runtime = bot.runtime
    await bot._connect_gateway()
    assert runtime.ws is first
    hello = {"op": 10, "d": {"heartbeat_interval": 50000}}
    await runtime._handle_gateway_payload(hello)
    assert first.send_json.call_args.args[0]["d"]["shard"] == [1, 2]
    await bot.update_presence(status="idle")
    assert first.send_json.call_args.args[0]["d"]["status"] == "idle"
    await bot.request_guild_members(10, user_ids=[3, 4], nonce="n")
    assert first.send_json.call_args.args[0]["d"]["user_ids"] == ["3", "4"]
    await bot.request_guild_members(10, query="test")
    assert first.send_json.call_args.args[0]["d"]["query"] == "test"
    await bot._handle_dispatch({"s": 17, "t": "UNKNOWN", "d": {}})
    await runtime._handle_gateway_payload({"op": 1})
    first.send_json.assert_awaited_with({"op": 1, "d": 17})
    await runtime._handle_gateway_payload({"op": 11})
    assert runtime._heartbeat_ack_received and bot.latency >= 0
    bot._session_id = "s"
    bot._resume_gateway_url = "wss://resume"
    assert await runtime._handle_gateway_payload({"op": 7})
    await runtime._handle_gateway_payload(hello)
    second.send_json.assert_awaited_once_with(
        {"op": 6, "d": {"token": "test", "session_id": "s", "seq": 17}}
    )
    first.close.assert_awaited_once()
    assert (
        "wss://resume?v=10&encoding=json&compress=zlib-stream"
        == session.ws_connect.call_args.args[0]
    )
    await bot.stop()
    second.close.assert_awaited_once()


@pytest.mark.asyncio
async def test_command_sync_backoff_and_dispatch(monkeypatch):
    bot = Bot(token="test")
    await bot.sync_application_commands()
    hits = []

    @bot.slash_command(
        "echo",
        guild_id=8,
        dm_permission=False,
        default_member_permissions="0",
        options=[{"name": "group", "options": [{"name": "x"}]}],
    )
    async def echo(ctx):
        hits.append(ctx.name)

    bot._user = bot._parse_user({"id": "10"})
    bot.api_client.list_global_commands = AsyncMock(
        side_effect=[
            RateLimitError("slow", retry_after=2),
            RateLimitError("wait", retry_after=3),
            [],
        ]
    )
    bot.api_client.list_guild_commands = AsyncMock(return_value=[])
    bot.api_client.bulk_overwrite_guild_commands = AsyncMock()
    sleep = AsyncMock()
    monkeypatch.setattr(asyncio, "sleep", sleep)
    await bot.sync_application_commands()
    task = bot._command_sync_retry_task
    bot._schedule_command_sync_retry(20)
    assert task is bot._command_sync_retry_task
    await task
    assert sleep.await_args_list == [call(2), call(3)]
    assert bot._command_sync_retry_task is None
    payload = bot.api_client.bulk_overwrite_guild_commands.call_args.args[2][0]
    assert payload["name"] == "echo" and not payload["dm_permission"]
    assert payload["default_member_permissions"] == "0"
    for data in [None, {}, {"name": "other"}, {"name": "echo"}]:
        for guild in ["8", "9"]:
            await bot._handle_interaction_create(
                {"type": 2, "guild_id": guild, "data": data}
            )
    assert hits == ["echo"]


@pytest.mark.asyncio
async def test_before_ready_guards():
    with pytest.raises(ValueError):
        Bot()
    bot = Bot(token="test")
    assert await bot.delete_webhook() == {}
    bot.enable_drop_pending_updates()
    await bot._handle_dispatch({"t": "MESSAGE_CREATE", "d": {}})
    assert not await bot.wait_until_ready(wait_timeout=0.001)
    with pytest.raises(RuntimeError, match="READY"):
        await bot.join_voice_channel(1, 2)
    bot._running = True
    with pytest.raises(RuntimeError):
        await bot.start()
    await bot.stop()
