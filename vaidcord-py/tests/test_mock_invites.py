import aiohttp
import pytest

from vaidcord.api_client import APIClient
from vaidcord.errors import NotFoundError
from vaidcord.mock import MockDiscordServer


@pytest.mark.asyncio
async def test_invites_and_template_roundtrip():
    server = MockDiscordServer(port=0)
    await server.start()
    api = APIClient("local", base_url=server.base_url)
    try:
        for invalid in ("", ".", ".."):
            with pytest.raises(ValueError):
                await api.fetch_invite(invalid)
        invite = await api.create_channel_invite(123, {"max_age": 0})
        code = invite["code"]
        assert await api.list_channel_invites(123) == [invite]
        assert await api.list_guild_invites(999) == [invite]
        assert (await api.fetch_invite(code, with_counts=True))["approximate_member_count"] == 2
        assert await api.fetch_invite(code) == invite
        template = await api.create_guild_template(999, {"name": "Community"})
        key = template["code"]
        assert await api.list_guild_templates(999) == [template]
        server.guilds["999"]["name"] = "Renamed"
        edited = await api.update_guild_template(999, key, {"description": "Public"})
        assert edited["serialized_source_guild"]["name"] == "Mock Guild"
        synced = await api.sync_guild_template(999, key)
        assert synced["serialized_source_guild"]["name"] == "Renamed"
        assert synced["description"] == "Public"
        async with aiohttp.ClientSession() as session:
            base = server.base_url + "/mock/state"
            async with session.get(base + "/export") as response:
                state = await response.json()
            assert await api.delete_guild_template(999, key) == synced
            assert (await api.delete_invite(code))["code"] == code
            with pytest.raises(NotFoundError):
                await api.fetch_invite(code)
            with pytest.raises(NotFoundError):
                await api.get_guild_template(key)
            async with session.post(base + "/import", json=state) as response:
                assert response.status == 200
            assert await api.get_guild_template(key) == synced
            assert (await api.fetch_invite(code))["code"] == code
            state["templates"] = {key: {}}
            async with session.post(base + "/import", json=state) as response:
                assert response.status == 400
            assert await api.get_guild_template(key) == synced
    finally:
        await api.close()
        await server.stop()
