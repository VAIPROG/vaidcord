import asyncio

import pytest

from vaidcord import Router, provide
from vaidcord.types import Event, EventType


@pytest.mark.asyncio
async def test_provider_injects_distinct_values():
    router = Router()
    seen = []

    async def label(event):
        await asyncio.sleep(0)
        return event.data["id"]

    router.add_middleware(provide("label", label))

    @router.on_message_create()
    async def receive(event, label):
        seen.append((event.data["id"], label))

    events = [Event(EventType.MESSAGE_CREATE, {"id": i}) for i in range(2)]
    await asyncio.gather(*(router.propagate_event(event) for event in events))
    assert sorted(seen) == [(0, 0), (1, 1)]
    assert all("label" not in event.context for event in events)


@pytest.mark.asyncio
async def test_provider_restores_data_on_error():
    event = Event(EventType.MESSAGE_CREATE, {})
    event.context["team"] = "old"

    async def fail(current):
        assert current.context["team"] == "new"
        raise RuntimeError("oops")

    with pytest.raises(RuntimeError, match="oops"):
        await provide("team", lambda _: "new")(event, fail)
    assert event.context["team"] == "old"
    with pytest.raises(ValueError):
        provide("bot", lambda _: None)
