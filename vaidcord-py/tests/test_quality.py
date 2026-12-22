import json
from pathlib import Path

import aiohttp
import pytest
from aiohttp import web
from aiohttp.test_utils import TestServer
from hypothesis import given
from hypothesis import strategies as st

from vaidcord.errors import VaidCordError
from vaidcord.formatting import Formatter
from vaidcord.http import HTTPClient, HTTPConfig

FIXTURE = Path(__file__).resolve().parents[2] / "vaidcord-rust/tests/fixtures/rest-redirects.json"


@given(st.integers(min_value=0, max_value=2**64 - 1))
def test_snowflake(snowflake):
    assert Formatter.snowflake_time_ms(snowflake) == 1420070400000 + snowflake // 4194304


def test_hide_http_credentials():
    config = HTTPConfig(
        token="bot-secret",
        proxy="http://name:proxy-secret@localhost:8080",
        proxy_auth=aiohttp.BasicAuth("name", "password-secret"),
    )
    assert "secret" not in repr(config)


@pytest.mark.asyncio
@pytest.mark.parametrize("status", json.loads(FIXTURE.read_text()))
async def test_rest_redirect(status):
    paths = []

    async def redirect(request):
        paths.append(request.path)
        if len(paths) > 1:
            return web.json_response({})
        return web.Response(status=status, headers={"Location": "/unexpected"})

    app = web.Application()
    app.router.add_route("*", "/{tail:.*}", redirect)
    async with TestServer(app) as server:
        client = HTTPClient(HTTPConfig(token="fixture", base_url=str(server.make_url("/api"))))
        try:
            with pytest.raises(VaidCordError) as error:
                await client.post("/channels/1/messages", json={"content": "fixture"})
            assert error.value.status == status
            assert paths == ["/api/v10/channels/1/messages"]
        finally:
            await client.close()


@given(st.binary(max_size=2048))
def test_rtp_partition(data):
    from vaidcord.voice.rtp import parse_rtp_packet

    try:
        packet = parse_rtp_packet(data)
    except ValueError:
        return
    assert len(packet.header) >= 12
    assert packet.header + packet.payload == data
