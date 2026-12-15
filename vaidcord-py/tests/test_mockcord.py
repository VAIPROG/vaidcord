import os

import aiohttp
import pytest

from vaidcord.mock import MockCord, client_for_mode


def test_mode_validation():
    with pytest.raises(ValueError):
        client_for_mode("PROD")
    with pytest.raises(ValueError):
        client_for_mode("MOK", "test")


@pytest.mark.asyncio
@pytest.mark.skipif(not os.getenv("MOCKCORD_BIN"), reason="requires Rust MockCord binary")
async def test_managed_mockcord():
    mock = MockCord(os.environ["MOCKCORD_BIN"])

    @mock.dispatch
    async def scenario(api):
        assert await api.list_messages(123) == []
        sent = await api.send_message(123, {"content": "Python online"})
        assert sent["author"]["bot"]
        assert await api.list_messages(123) == [sent]
        async with aiohttp.ClientSession() as session:
            async with session.get("http://127.0.0.1:18081/health", headers={"Origin": "https://example.org"}) as response:
                assert response.status == 403

    await scenario()
    await scenario()
