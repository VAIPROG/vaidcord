import pytest

from vaidcord.api_client import APIClient


@pytest.mark.parametrize("proxy", ["ss://secret", "socks6://localhost:123", "bad", "http://x:bad"])
def test_invalid_proxy(proxy):
    with pytest.raises(ValueError, match="unsupported REST proxy"):
        APIClient("local", proxy=proxy)


def test_socks5_credentials():
    from vaidcord.network import socks5_proxy

    assert socks5_proxy("::1", 1080, "user@", "p:/") == "socks5://user%40:p%3A%2F@[::1]:1080"
    for host, password in [("x/y", "ok"), ("localhost", ""), ("localhost", "Ю" * 128)]:
        with pytest.raises(ValueError):
            socks5_proxy(host, 1080, "name", password)


@pytest.mark.asyncio
@pytest.mark.parametrize("valid", [True, False])
async def test_network_scope(monkeypatch, valid):
    import asyncio
    import json
    from unittest.mock import AsyncMock, Mock

    from vaidcord.network import network

    child = Mock()
    endpoint = b"socks5://via:password@127.0.0.1:1080"
    child.stdout.readline = AsyncMock(return_value=endpoint if valid else b"")
    child.stdin.drain = AsyncMock()
    child.wait = AsyncMock(side_effect=[TimeoutError(), 0] if valid else [1])
    spawn = AsyncMock(return_value=child)
    monkeypatch.setattr(asyncio, "create_subprocess_exec", spawn)
    if valid:
        async with network(shadowsocks="ss://secret") as proxy:
            assert proxy == endpoint.decode()
            assert spawn.call_args.args == ("vaidcord-transport",)
            assert json.loads(child.stdin.write.call_args.args[0])["shadowsocks"] == "ss://secret"
        child.kill.assert_called_once()
    else:
        with pytest.raises(RuntimeError, match="failed to start"):
            async with network(dns="invalid"):
                pytest.fail("invalid transport accepted")
    child.stdin.close.assert_called_once()


@pytest.mark.asyncio
async def test_socks_sessions():
    from unittest.mock import AsyncMock

    from aiohttp_socks import ProxyConnector

    from vaidcord.http.config import HTTPConfig
    from vaidcord.http.transport import TransportSession

    cfg = HTTPConfig(token="local", proxy="socks4a://127.0.0.1:1080")
    with pytest.raises(ValueError):
        TransportSession(cfg, session_provider=AsyncMock())
    transport = TransportSession(cfg)
    try:
        assert transport.config is cfg
        assert isinstance((await transport.get_session()).connector, ProxyConnector)
        assert isinstance((await transport.webhook_session()).connector, ProxyConnector)
    finally:
        await transport.close()
