from __future__ import annotations

import asyncio
from abc import ABC, abstractmethod
from collections.abc import Awaitable, Callable, Hashable, MutableMapping
from typing import Any, Protocol
from weakref import WeakValueDictionary

from vaidcord.types import Event, EventType

MiddlewareData = MutableMapping[str, Any]
MiddlewareHandler = Callable[[Event, MiddlewareData], Awaitable[Any]]


class SupportsMiddleware(Protocol):
    async def __call__(self, event: Event, next_handler: Callable[[Event], Awaitable[Any]]) -> Any: ...


class BaseMiddleware(ABC):
    """Base class for class-based middleware objects."""

    @abstractmethod
    async def __call__(
        self,
        handler: MiddlewareHandler,
        event: Event,
        data: MiddlewareData,
    ) -> Any:
        """Unified class-based middleware contract."""
        raise NotImplementedError


class ConcurrencyLimit(BaseMiddleware):
    """Limit simultaneous handlers globally or per key within one event loop."""

    def __init__(self, limit: int = 1, *, key: Callable[[Event], Hashable] | None = None) -> None:
        if not isinstance(limit, int) or limit < 1:
            raise ValueError("limit must be a positive integer")
        self.limit = limit
        self.key = key
        self._slots: WeakValueDictionary[Hashable, asyncio.Semaphore] = WeakValueDictionary()

    async def __call__(self, handler: MiddlewareHandler, event: Event, data: MiddlewareData) -> Any:
        group = self.key(event) if self.key else None
        # Active and queued calls hold strong references until they finish.
        slot = self._slots.get(group)
        if slot is None:
            slot = self._slots[group] = asyncio.Semaphore(self.limit)
        async with slot:
            return await handler(event, data)


class MessageGuard(BaseMiddleware):
    """Filter new messages before handlers. Other event types pass through."""

    def __init__(self, *, channels: tuple[int, ...] = (), prefix: str = "", allow_bots: bool = False) -> None:
        self.channels = frozenset(map(str, channels))
        self.prefix = prefix
        self.allow_bots = allow_bots

    async def __call__(self, handler: MiddlewareHandler, event: Event, data: MiddlewareData) -> Any:
        if event.type == EventType.MESSAGE_CREATE:
            message = event.message
            bot = message.author.bot if message else (event.data.get("author") or {}).get("bot")
            channel = message.channel_id if message else event.data.get("channel_id")
            content = message.content if message else event.data.get("content")
            if not self.allow_bots and bot:
                return None
            if self.channels and str(channel) not in self.channels:
                return None
            if self.prefix and not (content or "").startswith(self.prefix):
                return None
        return await handler(event, data)


def provide(name: str, resolve: Callable[[Event], Any]) -> SupportsMiddleware:
    """Inject one sync or async dependency for the duration of next_handler."""
    import inspect

    if not name.isidentifier() or name in {"event", "bot", "filter_data"}:
        raise ValueError("Expected a dependency name")
    missing = object()

    async def layer(event: Event, next_handler: Callable[[Event], Awaitable[Any]]) -> Any:
        value = resolve(event)
        if inspect.isawaitable(value):
            value = await value
        previous = event.context.get(name, missing)
        event.context[name] = value
        try:
            return await next_handler(event)
        finally:
            if previous is missing:
                event.context.pop(name, None)
            else:
                event.context[name] = previous

    return layer
