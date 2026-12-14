import pytest

from vaidcord.api_client import APIClient
from vaidcord.mock.server import MockDiscordServer
from vaidcord.resources_gen import RESOURCE_FIXTURES


@pytest.mark.asyncio
async def test_typed_resources() -> None:
    server = MockDiscordServer(port=0)
    await server.start()
    api = APIClient("mock", base_url=server.base_url)
    try:
        typed = api.typed
        assert set(RESOURCE_FIXTURES) == {name for name in dir(typed) if not name.startswith("_")}
        stage = await typed.get_stage_instance(1234567890123456789)
        assert stage.channel_id == 1234567890123456789
        assert stage.guild_scheduled_event_id is None
        assert stage.discoverable_disabled is False
        assert (await api.get_stage_instance(42))["channel_id"] == "42"
        assert (await typed.list_voice_regions())[0].optimal
        assert (await typed.list_guild_voice_regions(9))[0].id == "us-west"
        assert (await typed.list_guild_stickers(11))[0].guild_id == 11
        assert (await typed.get_sticker(12)).id == 12
        sticker = await typed.get_guild_sticker(13, 14)
        assert (sticker.guild_id, sticker.id, sticker.type) == (13, 14, 2)
        assert (await typed.list_skus(15))[0].application_id == 15
        sound = await typed.get_guild_soundboard_sound(16, 17)
        assert (sound.guild_id, sound.sound_id, sound.volume) == (16, 17, 0.75)
        assert (await typed.list_default_soundboard_sounds())[0].guild_id is None
    finally:
        await api.close()
        await server.stop()


@pytest.mark.asyncio
async def test_nested_fixtures_restore_after_failure() -> None:
    server = MockDiscordServer(port=0)
    await server.start()
    api = APIClient("mock", base_url=server.base_url)
    try:
        op = "list_guild_stickers"
        first = {"name": "A", "id": "42", "guild_id": "0"}
        with server.override_resource(op, first, {"name": "B", "id": "43"}):
            first["name"] = "changed"
            with pytest.raises(RuntimeError), server.override_resource(op):
                assert await api.typed.list_guild_stickers(88) == []
                raise RuntimeError("test cleanup")
            stickers = await api.typed.list_guild_stickers(88)
            assert [(s.name, s.guild_id) for s in stickers] == [("A", 88), ("B", 88)]
        assert (await api.typed.list_guild_stickers(99))[0].name == "Wave"
        with pytest.raises(ValueError), server.override_resource("missing"):
            pass
        with pytest.raises(ValueError), server.override_resource("get_stage_instance"):
            pass
    finally:
        await api.close()
        await server.stop()
