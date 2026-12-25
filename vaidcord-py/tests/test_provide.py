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


@pytest.mark.asyncio
async def test_class_middleware_replaces_data_and_restores_after_failure():
    from vaidcord import BaseMiddleware

    trace = []

    class Access(BaseMiddleware):
        async def __call__(self, handler, event, data):
            if not event.data["allow"]:
                return
            trace.append("enter")
            try:
                return await handler(event, {**data, "role": "moderator"})
            finally:
                trace.append("exit")

    router = Router()
    router.add_middleware(Access())

    @router.on_message_create()
    async def handle(event, role):
        trace.append(role)
        raise RuntimeError("handler failed")

    await router.propagate_event(Event(EventType.MESSAGE_CREATE, {"allow": False}))
    event = Event(EventType.MESSAGE_CREATE, {"allow": True})
    with pytest.raises(RuntimeError, match="handler failed"):
        await router.propagate_event(event)
    assert trace == ["enter", "moderator", "exit"]
    assert "role" not in event.context
