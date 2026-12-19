import os
from unittest.mock import AsyncMock

import pytest

from vaidcord.api_client import APIClient
from vaidcord.mock import MockCord


@pytest.mark.asyncio
async def test_pending_index_budget(monkeypatch):
    client = APIClient("offline")
    delay = AsyncMock()
    monkeypatch.setattr("vaidcord.api_client.asyncio.sleep", delay)
    pending = {"documents_indexed": 5, "retry_after": 6}
    fetch = AsyncMock(return_value=pending)
    monkeypatch.setattr(client, "search_threads", fetch)
    with pytest.raises(TimeoutError):
        await client.search_threads_ready(42, name="help")
    delay.assert_awaited_once_with(6)
    assert fetch.await_count == 2
    fetch.assert_awaited_with(42, name="help")
    pending["retry_after"] = -1
    with pytest.raises(ValueError):
        await client.search_threads_ready(42)


@pytest.mark.asyncio
async def test_search_hits_skip_context_and_duplicates(monkeypatch):
    client = APIClient("offline")
    first = {"id": "1", "hit": True}
    second = {"id": "2", "hit": True}
    fetch = AsyncMock(side_effect=[
        {"messages": [[{"id": "9", "hit": False}, first]], "total_results": 3},
        {"messages": [[first], [second]], "total_results": 3},
    ])
    monkeypatch.setattr(client, "search_guild_messages", fetch)
    assert [hit async for hit in client.iter_search_hits(999, limit=3)] == [first, second]
    assert [call.kwargs["offset"] for call in fetch.await_args_list] == [0, 1]
    assert [hit async for hit in client.iter_search_hits(999, limit=0)] == []


@pytest.mark.asyncio
@pytest.mark.skipif(not os.getenv("MOCKCORD_BIN"), reason="requires Rust MockCord binary")
async def test_pending_then_paginate():
    async with MockCord(os.environ["MOCKCORD_BIN"]) as api:
        for i in range(28):
            await api.inject_message(124, 42, f"result {i}")
        await api.index_pending(count=2)
        hits = [row async for row in api.iter_search_hits(999, limit=27, author_id=[42])]
        assert [row["content"] for row in hits] == [f"result {i}" for i in range(27, 0, -1)]
        statuses = [e["data"]["status"] for e in await api.events() if e["type"] == "REST"]
        assert statuses[::-1] == [202, 202, 200, 200]
        await api.index_pending(count=4)
        with pytest.raises(TimeoutError):
            await api.search_guild_messages_ready(999)
        assert (await api.search_guild_messages(999))["total_results"] == 28
