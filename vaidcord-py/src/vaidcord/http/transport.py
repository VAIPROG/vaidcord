"""Aiohttp transport session ownership.

:class:`TransportSession` is the only place in the HTTP layer that knows
about ``aiohttp``. It owns the ``ClientSession`` and ``TCPConnector`` and
exposes a small, mockable surface that the rest of the HTTP layer can
depend on.

Splitting it out means alternative transports (mock servers, in-process
fakes, eventually a non-aiohttp implementation) can be plugged in without
touching the rate-limit, retry, or request-routing code.
"""

from __future__ import annotations

from collections.abc import Awaitable, Callable
from urllib.parse import unquote, urlsplit

import aiohttp
from aiohttp import ClientSession, TCPConnector

from vaidcord.metadata import __version__, build_user_agent

from .config import HTTPConfig


class TransportSession:
    """Owns the aiohttp session lifecycle for an :class:`HTTPClient`."""

    def __init__(
        self,
        config: HTTPConfig,
        *,
        session_provider: Callable[[], Awaitable[ClientSession]] | None = None,
        session_closer: Callable[[], Awaitable[None]] | None = None,
    ) -> None:
        self._config = config
        self.socks = urlsplit(config.proxy or "").scheme in {"socks4", "socks4a", "socks5", "socks5h"}
        if self.socks and (session_provider or session_closer or config.proxy_auth):
            raise ValueError("SOCKS requires an SDK-owned session and URL credentials")
        self._session: ClientSession | None = None
        self._webhooks: ClientSession | None = None
        self._session_provider = session_provider
        self._session_closer = session_closer

    @property
    def config(self) -> HTTPConfig:
        return self._config

    @property
    def headers(self) -> dict[str, str]:
        user_agent = self._config.user_agent or build_user_agent()
        return {
            "Authorization": f"Bot {self._config.token}",
            "User-Agent": user_agent,
            "X-VaidCord-Version": __version__,
        }

    def _connector(self) -> TCPConnector:
        if not self.socks:
            return TCPConnector(limit=self._config.connector_limit)
        url = urlsplit(self._config.proxy or "")
        v4 = url.scheme in {"socks4", "socks4a"}
        if not url.hostname or not url.port or (v4 and url.username is not None):
            raise ValueError("Invalid SOCKS proxy")
        try:
            from aiohttp_socks import ProxyConnector, ProxyType
        except ImportError as exc:
            raise RuntimeError("Install vaidcord[proxy] for SOCKS") from exc
        return ProxyConnector(
            proxy_type=ProxyType.SOCKS4 if v4 else ProxyType.SOCKS5,
            host=url.hostname, port=url.port, rdns=url.scheme != "socks4",
            username=unquote(url.username) if url.username else None,
            password=unquote(url.password) if url.password else None,
            limit=self._config.connector_limit,
        )

    async def get_session(self) -> ClientSession:
        if self._session_provider is not None:
            return await self._session_provider()
        if self._session is None or self._session.closed:
            connector = self._connector()
            self._session = ClientSession(
                connector=connector,
                headers=self.headers,
                timeout=aiohttp.ClientTimeout(total=self._config.timeout),
            )
        return self._session

    async def webhook_session(self) -> ClientSession:
        # aiohttp merges session headers into each request, including Authorization.
        if self._webhooks is None or self._webhooks.closed:
            self._webhooks = ClientSession(
                headers={k: v for k, v in self.headers.items() if k != "Authorization"},
                timeout=aiohttp.ClientTimeout(total=self._config.timeout),
                connector=self._connector(),
            )
        return self._webhooks

    async def close(self) -> None:
        if self._webhooks is not None:
            await self._webhooks.close()
            self._webhooks = None
        if self._session_closer is not None:
            await self._session_closer()
            return
        if self._session and not self._session.closed:
            await self._session.close()
            self._session = None


__all__ = ["TransportSession"]
