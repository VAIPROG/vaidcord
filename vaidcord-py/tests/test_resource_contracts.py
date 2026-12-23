"""Cross-check REST verbs and wire payloads against the shared SDK contract."""

import inspect
import re
from pathlib import Path
from unittest.mock import AsyncMock

import pytest

from vaidcord import Bot, Router
from vaidcord.types import Event, EventType

ROUTES = (
    (Path(__file__).resolve().parents[2] / "tools/routes.txt").read_text().splitlines()
)


@pytest.mark.asyncio
@pytest.mark.parametrize("row", ROUTES, ids=lambda row: row.split()[0])
async def test_resource_contract(row):
    name, method, path, body, shape, *query = row.split()
    bot = Bot(token="test")
    client = bot.api_client
    ids = {key: n for n, key in enumerate(re.findall(r"{(\w+)}", path), 101)}
    for key in ids:
        if (key.endswith("_code") or key in {"provider_type", "provider_issued_user_id"}):
            ids[key] = "a/b ?#%猫"
    payload = {"name": "test"} if body == "body" else None
    kwargs = dict(ids)
    if name == "send_soundboard_sound":
        kwargs["sound_id"] = 42
        payload = {"sound_id": "42"}
    elif name == "bulk_guild_ban":
        kwargs["user_ids"] = [41, 42]
        payload = {"user_ids": ["41", "42"], "delete_message_seconds": 0}
    elif name == "follow_news_channel":
        kwargs["webhook_channel_id"] = 42
        payload = {"webhook_channel_id": "42"}
    elif name == "bulk_delete_messages":
        kwargs["message_ids"] = [41, 42]
        payload = {"messages": ["41", "42"]}
    elif name == "create_dm":
        kwargs["recipient_id"] = 42
        payload = {"recipient_id": "42"}
    elif payload:
        kwargs["payload"] = payload
    reply = {
        "id": "42",
        "name": "test",
        "username": "test",
        "channel_id": "101",
        "author": {"id": "1"},
        "type": 0,
    }
    if name == "get_application_role_connection_metadata":
        reply = {"type": 1, "name": "rank", "key": "rank", "description": "Rank"}
    result = [reply] if shape == "list" else {} if shape == "empty" else reply
    request = AsyncMock(return_value=result)
    client._http.request = request
    expected = {} if payload is None else {"json": payload}
    if query:
        samples = {"id": "42", "str": "Я +&猫", "uint": 7, "bool": True}
        samples.update(ids=["42", "43"], strings=["a+b", "cat"])
        params = {}
        for field in query:
            key, kind = field.split(":")
            value = samples[kind.rstrip("!")]
            kwargs[key] = value
            params[key] = "true" if value is True else value
        expected["params"] = params
    assert await getattr(client, name)(**kwargs) == result
    encoded = {k: "a%2Fb%20%3F%23%25%E7%8C%AB" if (k.endswith("_code") or k in {"provider_type", "provider_issued_user_id"}) else v for k, v in ids.items()}
    request.assert_awaited_once_with(method, path.format(**encoded), **expected)
    facade = getattr(bot, name, None)
    if facade:
        request.reset_mock()
        if "payload" in kwargs and "payload" in inspect.signature(facade).parameters:
            kwargs.update(kwargs.pop("payload"))
        await facade(**kwargs)
        request.assert_awaited_once_with(method, path.format(**encoded), **expected)


@pytest.mark.asyncio
@pytest.mark.parametrize(
    "kind", [kind for kind in EventType if hasattr(Router, "on_" + kind.name.lower())]
)
async def test_event_shortcuts(kind):
    router = Router()
    seen = []
    register = getattr(router, "on_" + kind.name.lower())

    @register()
    async def receive(event):
        seen.append(event.type)

    await router.propagate_event(Event(type=kind, data={}))
    assert seen == [kind]


def test_shared_rest_floor():
    from vaidcord.api_client import APIClient

    transport = {"request", "get", "post", "patch", "put", "delete", "close"}
    endpoints = {
        name
        for name, _ in inspect.getmembers(APIClient, inspect.iscoroutinefunction)
        if name not in transport and not name.startswith("_")
    }
    shared = {row.split()[0] for row in ROUTES}
    assert len(shared) == len(ROUTES)
    assert shared <= endpoints
    assert len(shared) / len(endpoints) >= 0.30


@pytest.mark.asyncio
async def test_query_params_reach_http_without_changing_input():
    from aiohttp import web
    from aiohttp.test_utils import TestServer

    from vaidcord.api_client import APIClient

    async def echo(request):
        return web.json_response(dict(request.query))

    app = web.Application()
    app.router.add_get("/v10/guilds/10/scheduled-events", echo)
    app.router.add_get("/v10/guilds/10/members/search", echo)
    async with TestServer(app) as server:
        client = APIClient("test", base_url=str(server.make_url("/")).rstrip("/"))
        try:
            params = {"with_user_count": False}
            result = await client.get("guilds/10/scheduled-events", params=params)
            assert result == {"with_user_count": "false"}
            assert params["with_user_count"] is False
            result = await client.search_guild_members(10, "Я +&猫", limit=7)
            assert result == {"query": "Я +&猫", "limit": "7"}
        finally:
            await client.close()


@pytest.mark.asyncio
async def test_welcome_and_lobby_bulk_contracts():
    client = Bot(token="local").api_client
    request = AsyncMock(return_value={})
    client._http.request = request
    assert await client.get_guild_new_member_welcome(999) == {}
    request.assert_awaited_once_with("GET", "/guilds/999/new-member-welcome")
    members = [{"id": "42"}]
    request.return_value = members
    assert await client.bulk_update_lobby_members(7, members) == members
    request.assert_awaited_with("POST", "/lobbies/7/members/bulk", json=members)


@pytest.mark.asyncio
async def test_gateway_rate_limit_fields():
    bot = Bot(token="local")
    event = await bot._parse_event(EventType.RATE_LIMITED, {
        "opcode": 8, "retry_after": 1.25, "meta": {"guild_id": "999", "nonce": "batch"},
    })
    assert event.rate_limit.opcode == 8
    assert event.rate_limit.retry_after == 1.25
    assert event.rate_limit.meta["nonce"] == "batch"
