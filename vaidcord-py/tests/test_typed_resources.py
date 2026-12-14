from unittest.mock import AsyncMock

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
        assert set(RESOURCE_FIXTURES) == {
            name for name in dir(typed) if not name.startswith("_")
        }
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


@pytest.mark.asyncio
async def test_typed_filters_and_collection_ids() -> None:
    server = MockDiscordServer(port=0)
    await server.start()
    api = APIClient("mock", base_url=server.base_url)
    try:
        typed = api.typed
        assert (await typed.list_guild_emojis(42))[0].roles == []
        assert (await typed.get_guild_emoji(42, 73)).id == 73
        assert (await typed.get_application_emoji(42, 74)).id == 74
        assert (await typed.list_scheduled_events(42))[0].user_count is None
        event = await typed.fetch_scheduled_event(42, 67, with_user_count=True)
        assert (event.guild_id, event.id, event.user_count) == (42, 67, 0)
        assert (await typed.list_scheduled_events(42, with_user_count=False))[
            0
        ].user_count is None
        assert server.requests[-1]["path"].endswith("?with_user_count=false")
        sku = 123456789012345681
        subscription = await typed.get_sku_subscription(sku, 45)
        assert subscription.sku_ids == [sku]
        assert subscription.renewal_sku_ids is None
        assert (await typed.list_sku_subscriptions(sku, user_id=77, limit=1))[
            0
        ].user_id == 77
        assert (
            await typed.list_sku_subscriptions(sku, after=subscription.id, user_id=88)
            == []
        )
        assert (await typed.get_entitlement(42, 72)).application_id == 42
        rows = [
            {"id": str(i), "sku_id": "22", "user_id": "77", "deleted": i == 11}
            for i in (10, 11, 12, 13)
        ]
        with server.override_resource("list_entitlements", *rows):
            page = await typed.list_entitlements(
                42,
                user_id=77,
                sku_ids="21,22",
                after=10,
                limit=1,
                exclude_deleted=False,
            )
            assert [e.id for e in page] == [11]
            assert (await typed.list_entitlements(42, after=10, before=13))[0].id == 12
            assert await typed.list_entitlements(42, sku_ids="23") == []
            assert await typed.list_entitlements(42, guild_id=4) == []
    finally:
        await api.close()
        await server.stop()


@pytest.mark.asyncio
async def test_lazy_entitlement_pages(monkeypatch: pytest.MonkeyPatch) -> None:
    server = MockDiscordServer(port=0)
    await server.start()
    api = APIClient("mock", base_url=server.base_url)
    try:
        rows = [{"id": str(i), "sku_id": "22"} for i in (105, 103, 104, 101, 102)]
        with server.override_resource("list_entitlements", *rows):
            stream = api.iter_entitlements(42, page_size=2, sku_ids=[21, 22])
            assert not server.requests
            assert (await anext(stream)).id == 105
            assert len(server.requests) == 1
            assert [item.id async for item in stream] == [104, 103, 102, 101]
            assert len(server.requests) == 3
            assert "before=102" in server.requests[-1]["path"]
            assert [item async for item in api.iter_entitlements(42, sku_ids=[])] == []
            with pytest.raises(ValueError):
                await anext(api.iter_entitlements(42, page_size=101))

            page = await api.typed.list_entitlements(42, limit=1)
            monkeypatch.setattr(
                api.typed, "list_entitlements", AsyncMock(return_value=page)
            )
            stream = api.iter_entitlements(42, page_size=1)
            assert (await anext(stream)).id == 105
            with pytest.raises(RuntimeError, match="cursor"):
                await anext(stream)
    finally:
        await api.close()
        await server.stop()
