from __future__ import annotations

import asyncio
from abc import ABC, abstractmethod
from collections.abc import Awaitable, Callable, Hashable, MutableMapping
from typing import Any, Protocol
from weakref import WeakValueDictionary

from vaidcord.types import Event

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
