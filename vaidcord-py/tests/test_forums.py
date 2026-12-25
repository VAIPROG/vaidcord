from unittest.mock import AsyncMock

import pytest

from vaidcord.api_client import APIClient


@pytest.mark.asyncio
async def test_forum_defaults_and_limits(monkeypatch):
    api = APIClient("local")
    request = AsyncMock(return_value={"id": "2"})
    monkeypatch.setattr(api, "request", request)
    try:
        await api.create_forum(1, "ideas")
        assert request.call_args.kwargs["json"] == {
            "name": "ideas", "type": 15, "default_forum_layout": 1, "available_tags": [],
        }
        await api.forum_post(2, "Proposal", "Hello")
        assert request.call_args.kwargs["json"]["applied_tags"] == []
        for tags in [(" ",), ("x" * 21,), tuple(map(str, range(21)))]:
            with pytest.raises(ValueError):
                await api.create_forum(1, "ideas", *tags)
        for ids in [(0,), tuple(range(1, 7))]:
            with pytest.raises(ValueError):
                await api.forum_post(2, "Proposal", "Hello", *ids)
        assert request.await_count == 2
    finally:
        await api.close()
