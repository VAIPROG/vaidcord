"""Exercise OAuth client sessions against a local HTTP service with synthetic tokens."""

import asyncio
from datetime import datetime, timedelta

import pytest
from aiohttp import web
from aiohttp.test_utils import TestServer

from vaidcord.oauth2 import OAuth2Config, OAuth2Error, OAuth2Scope, UserAuthClient


@pytest.fixture
async def oauth():
    calls = []
    failures = set()

    async def serve(request):
        path = request.path.removeprefix("/v10")
        data = (
            dict(await request.post())
            if request.method == "POST"
            else dict(request.query)
        )
        calls.append((path, data, request.headers.get("Authorization")))
        if path in failures:
            return web.json_response({"code": 123, "message": "denied"}, status=403)
        if path == "/oauth2/token":
            return web.json_response(
                {
                    "access_token": "local",
                    "token_type": "Bearer",
                    "refresh_token": "rotate",
                    "expires_in": 3600,
                    "scope": data.get("scope", "identify"),
                }
            )
        if path == "/oauth2/token/revoke":
            return web.Response(status=204)
        if path in {"/users/@me/guilds", "/users/@me/connections"}:
            return web.json_response([{"id": "12"}])
        return web.json_response({"id": "42"})

    app = web.Application()
    app.router.add_route("*", "/{path:.*}", serve)
    async with TestServer(app) as server:
        client = UserAuthClient(
            OAuth2Config(
                "id",
                "secret",
                "https://example.org/callback",
                base_url=str(server.make_url("/")).rstrip("/"),
            )
        )
        try:
            yield client, calls, failures
        finally:
            await client.close()


@pytest.mark.asyncio
async def test_refresh_is_serialized_and_revocation_clears_cache(oauth):
    client, calls, failures = oauth
    assert await client.ensure_valid_token() is None
    token = await client.exchange_code("example")
    assert calls[0][1] == {
        "grant_type": "authorization_code",
        "code": "example",
        "redirect_uri": client.config.redirect_uri,
    }
    assert calls[0][2].startswith("Basic ")
    token.expires_at = datetime.now() - timedelta(minutes=1)
    tokens = await asyncio.gather(*(client.ensure_valid_token() for _ in range(5)))
    assert all(t is client.current_token and t is not token for t in tokens)
    assert len(calls) == 2 and calls[-1][1]["grant_type"] == "refresh_token"
    await client.revoke_token("unrelated")
    assert client.current_token is not None
    await client.revoke_token("rotate", "refresh_token")
    assert client.current_token is None
    assert calls[-1][1]["token_type_hint"] == "refresh_token"
    token = await client.get_client_credentials_token([OAuth2Scope.IDENTIFY])
    assert token.scope == ["identify"]
    token.expires_at = datetime.now() - timedelta(minutes=1)
    failures.add("/oauth2/token")
    assert await client.ensure_valid_token() is None
    assert client.current_token is None


@pytest.mark.asyncio
@pytest.mark.parametrize(
    ("method", "path"),
    [
        ("get_current_authorization", "/oauth2/@me"),
        ("get_user_info", "/oauth2/userinfo"),
        ("get_bot_application_info", "/oauth2/applications/@me"),
        ("get_user_connections", "/users/@me/connections"),
        ("get_user_guilds", "/users/@me/guilds"),
        ("get_current_user", "/users/@me"),
    ],
)
async def test_oauth_reads(oauth, method, path):
    client, calls, failures = oauth
    fetch = getattr(client, method)
    result = await fetch("local")
    assert result == (
        [{"id": "12"}] if path.endswith(("guilds", "connections")) else {"id": "42"}
    )
    assert calls[-1][0] == path
    assert calls[-1][2] == ("Bot local" if method == "get_bot_application_info" else "Bearer local")
    if method == "get_user_guilds":
        await fetch("local", limit=10, before="1")
        assert calls[-1][1] == {"limit": "10", "before": "1"}
        await fetch("local", after="3")
        assert calls[-1][1]["after"] == "3"
    failures.add(path)
    with pytest.raises(OAuth2Error) as exc:
        await fetch("local")
    assert exc.value.status == 403 and exc.value.code == 123


@pytest.mark.asyncio
@pytest.mark.parametrize(
    "method",
    [
        "exchange_code",
        "refresh_access_token",
        "get_client_credentials_token",
        "revoke_token",
    ],
)
async def test_oauth_post_errors(oauth, method):
    client, _, failures = oauth
    failures.update({"/oauth2/token", "/oauth2/token/revoke"})
    with pytest.raises(OAuth2Error, match="denied"):
        await getattr(client, method)(
            *(() if method == "get_client_credentials_token" else ("example",))
        )


@pytest.mark.asyncio
async def test_expired_non_refreshable_token(oauth):
    from vaidcord.oauth2 import OAuth2Token

    client, calls, _ = oauth
    token = await client.exchange_code("test")
    restored = OAuth2Token.from_dict(token.to_dict())
    assert restored.scope == ["identify"]
    token.refresh_token = None
    token.expires_at = datetime.now() - timedelta(seconds=1)
    assert await client.ensure_valid_token() is None
    assert client.current_token is None and len(calls) == 1

@pytest.mark.asyncio
async def test_public_oauth_keys_need_no_authorization(oauth):
    client, calls, _ = oauth
    await client.get_public_keys()
    assert calls[-1] == ("/oauth2/keys", {}, None)
