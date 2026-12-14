from unittest.mock import AsyncMock, call

import pytest

from vaidcord import Bot
from vaidcord import components as ui

USER = {"id": "9", "username": "member"}
MESSAGE = {"id": "42", "author": USER, "channel_id": "11", "content": "Hi"}


@pytest.mark.asyncio
async def test_channel_reactions_and_voters():
    bot = Bot(token="test")
    request = bot.api_client._http.request = AsyncMock(return_value={})
    await bot.add_reaction(11, 42, "cat:12")
    await bot.delete_own_reaction(11, 42, "cat:12")
    await bot.delete_user_reaction(11, 42, "cat:12", 9)
    await bot.clear_reaction(11, 42, "cat:12")
    await bot.clear_reactions(11, 42)
    path = "/channels/11/messages/42/reactions"
    assert request.await_args_list == [
        call("PUT", path + "/cat%3A12/@me"),
        call("DELETE", path + "/cat%3A12/@me"),
        call("DELETE", path + "/cat%3A12/9"),
        call("DELETE", path + "/cat%3A12"),
        call("DELETE", path),
    ]
    request.return_value = [USER]
    users = await bot.list_reactions(11, 42, "🐈", limit=25)
    assert users[0].id == 9
    request.assert_awaited_with("GET", path + "/%F0%9F%90%88", params={"limit": 25})
    request.return_value = {"users": [USER]}
    assert (await bot.get_poll_answer_voters(11, 42, 3, after=8))[0].id == 9
    request.assert_awaited_with(
        "GET", "/channels/11/polls/42/answers/3", params={"after": 8}
    )


@pytest.mark.asyncio
async def test_pins_and_bulk_delete():
    bot = Bot(token="test")
    request = bot.api_client._http.request = AsyncMock(return_value=[MESSAGE])
    assert (await bot.list_pins(11))[0].id == 42
    await bot.pin_message(11, 42)
    await bot.unpin_message(11, 42)
    assert request.await_args_list[-2:] == [
        call("PUT", "/channels/11/pins/42"),
        call("DELETE", "/channels/11/pins/42"),
    ]
    stamp = "2026-01-01T01:23:45Z"
    request.return_value = {
        "items": [{"message": MESSAGE, "pinned_at": stamp}],
        "has_more": True,
    }
    page = await bot.get_channel_pins(11, before=stamp, limit=2)
    assert page["items"][0].message.content == "Hi" and page["has_more"]
    request.assert_awaited_with(
        "GET", "/channels/11/messages/pins", params={"before": stamp, "limit": 2}
    )
    await bot.bulk_delete_messages(11, [42, 43])
    request.assert_awaited_with(
        "POST", "/channels/11/messages/bulk-delete", json={"messages": ["42", "43"]}
    )


@pytest.mark.asyncio
async def test_channel_threads_and_guild_cache():
    bot = Bot(token="test")
    request = bot.api_client._http.request = AsyncMock(
        return_value={"id": "11", "type": 0, "name": "demo"}
    )
    assert (await bot.fetch_channel(11)).id == 11
    await bot.delete_channel(11)
    assert 11 not in bot._channels
    assert (await bot.start_thread_from_message(11, 42, name="demo")).name == "demo"
    assert (await bot.start_thread_without_message(11, name="demo")).id == 11
    await bot.join_thread(11)
    await bot.leave_thread(11)
    assert request.await_args_list[-2:] == [
        call("PUT", "/channels/11/thread-members/@me"),
        call("DELETE", "/channels/11/thread-members/@me"),
    ]
    await bot.follow_news_channel(11, 25)
    request.assert_awaited_with(
        "POST", "/channels/11/followers", json={"webhook_channel_id": "25"}
    )
    for method, path in [
        ("public", "threads/archived/public"),
        ("private", "threads/archived/private"),
        ("joined_private", "users/@me/threads/archived/private"),
    ]:
        await getattr(bot, f"list_{method}_archived_threads")(11, limit=5)
        request.assert_awaited_with("GET", f"/channels/11/{path}", params={"limit": 5})
    guild = {"id": "7", "name": "test"}
    request.return_value = guild
    assert (await bot.fetch_guild(7)).name == "test"
    request.return_value = [guild]
    assert await bot.get_current_user_guilds(limit=4) == bot.guilds
    await bot.leave_guild(7)
    assert bot.guilds == []


@pytest.mark.asyncio
async def test_roles_and_members():
    bot = Bot(token="test")
    request = bot.api_client._http.request = AsyncMock(return_value={})
    await bot.create_guild_role(8, name="blue")
    await bot.modify_guild_role(8, 6, name="green")
    await bot.modify_guild_role_positions(8, [{"id": "6", "position": 3}])
    await bot.delete_guild_role(8, 6)
    assert request.await_args_list == [
        call("POST", "/guilds/8/roles", json={"name": "blue"}),
        call("PATCH", "/guilds/8/roles/6", json={"name": "green"}),
        call("PATCH", "/guilds/8/roles", json=[{"id": "6", "position": 3}]),
        call("DELETE", "/guilds/8/roles/6"),
    ]
    await bot.add_guild_member(8, 9, nick="x")
    await bot.get_guild_member(8, 9)
    await bot.remove_guild_member(8, 9)
    await bot.ban_guild_member(8, 9, delete_message_seconds=0)
    await bot.unban_guild_member(8, 9)
    assert request.await_args_list[-5:] == [
        call("PUT", "/guilds/8/members/9", json={"nick": "x"}),
        call("GET", "/guilds/8/members/9"),
        call("DELETE", "/guilds/8/members/9"),
        call("PUT", "/guilds/8/bans/9", json={"delete_message_seconds": 0}),
        call("DELETE", "/guilds/8/bans/9"),
    ]
    request.return_value = [USER]
    assert await bot.list_guild_members(8, after=7) == [USER]
    assert await bot.list_guild_bans(8, limit=1) == [USER]
    request.assert_awaited_with("GET", "/guilds/8/bans", params={"limit": 1})


def test_media_components_and_boundaries():
    thumb = ui.thumbnail("attachment://cover.png", description="cover", spoiler=False)
    section = ui.section([ui.text_display("Track")], thumb)
    item = ui.media_item("attachment://cover.png", description="track", spoiler=True)
    gallery = ui.media_gallery([item], id=5)
    file = ui.file_component("attachment://a.wav", spoiler=False)
    separator = ui.separator(divider=False, spacing=2)
    card = ui.container([section, separator, gallery, file])
    payload = ui.components_v2_message([card], allowed_mentions={"parse": []})
    assert payload["allowed_mentions"] == {"parse": []}
    assert section["accessory"]["media"] == {"url": "attachment://cover.png"}
    assert (
        gallery["items"][0]["spoiler"]
        and not file["spoiler"]
        and not separator["divider"]
    )
    assert ui.button(style=6, sku_id=99)["sku_id"] == "99"
    checkbox = ui.checkbox("notify", default=False)
    modal = ui.modal_payload("settings", "Settings", [ui.label("Notify", checkbox)])
    assert modal["data"]["components"][0]["component"]["default"] is False
    for invalid in [
        lambda: ui.button(style=6),
        lambda: ui.button(style=5),
        lambda: ui.action_row([{}] * 6),
        lambda: ui.section([], thumb),
        lambda: ui.media_gallery([item] * 11),
        lambda: ui.media_gallery([]),
        lambda: ui.components_v2_message([card] * 6),
    ]:
        with pytest.raises(ValueError):
            invalid()
