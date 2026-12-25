"""Client side of mockcord/tests/extended.py. Loopback only."""

import asyncio
from vaidcord import MockCordClient
from vaidcord.types import AttachmentFile


async def main():
    api = MockCordClient()
    file = AttachmentFile("fixture.bin", b"abc")
    try:
        assert await api.upload_application_attachment(1, file=file) == {"id": "9"}
        assert await api.edit_application_command_permissions(
            1, 2, 3, [], access_token="demo"
        ) == {"id": "9"}
        assert (
            await api.update_application_role_connection_metadata(
                1,
                [
                    {
                        "key": "wins",
                        "type": 1,
                        "name": "Wins",
                        "description": "Games won",
                    }
                ],
            )
            == []
        )
        assert await api.group_dm_add_recipient(1, 2, access_token="guest") == {
            "id": "9"
        }
        assert await api.group_dm_add_recipient(1, 2, access_token="guest") == {}
        await api.modify_guild_channel_positions(1, [{"id": "9", "position": 2}])
        assert await api.add_guild_member(1, 2, {"access_token": "guest"}) == {
            "id": "9"
        }
        assert await api.add_guild_member(1, 2, {"access_token": "guest"}) == {}
        assert await api.get_guild_new_member_welcome(1) == {"id": "9"}
        assert await api.get_guild_new_member_welcome(1) == {}
        assert (
            await api.modify_guild_role_positions(1, [{"id": "9", "position": 2}]) == []
        )
        assert await api.create_guild_sticker(
            1, name="Star", description="Blue", tags="star", file=file
        ) == {"id": "9"}
        assert await api.bulk_update_lobby_members(1, [{"id": "9"}]) == []
        await api.update_user_message_external_moderation_metadata(
            1, 2, 3, {"flag": "review"}
        )
        await api.partner_sdk_unmerge_provisional_account(
            {"client_id": "1", "external_auth_type": 1, "external_auth_token": "demo"}
        )
        await api.bot_partner_sdk_unmerge_provisional_account(
            {"external_user_id": "guest"}
        )
        assert await api.partner_sdk_token(
            {"client_id": "1", "external_auth_type": 1, "external_auth_token": "demo"}
        ) == {"id": "9"}
        assert await api.bot_partner_sdk_token({"external_user_id": "guest"}) == {
            "id": "9"
        }
        await api.delete_current_user_application_role_connection(
            1, access_token="demo"
        )
        assert await api.get_current_user_application_role_connection(
            1, access_token="demo"
        ) == {"id": "9"}
        assert await api.update_current_user_application_role_connection(
            1, {"metadata": {"wins": "2"}}, access_token="demo"
        ) == {"id": "9"}
        assert await api.get_current_user_connections(access_token="demo") == []
        assert await api.get_current_user_guild_member(1, access_token="demo") == {
            "id": "9"
        }

        await api.delete_channel(1)
        await api.delete_message(1, 2)
        await api.clear_reactions(1, 2)
        await api.clear_reaction(1, 2, "wave:77")
        await api.delete_own_reaction(1, 2, "wave:77")
        await api.delete_user_reaction(1, 2, "wave:77", 4)
        await api.leave_thread(1)
        await api.unban_guild_member(1, 2)
        await api.remove_guild_member(1, 2)
        await api.remove_guild_member_role(1, 2, 3)
        await api.delete_guild_role(1, 2)
        await api.list_global_commands(1)
        await api.list_guild_commands(1, 2)
        await api.fetch_channel(1)
        await api.list_messages(1, limit=10)
        await api.fetch_message(1, 2)
        await api.list_reactions(1, 2, "wave:77")
        await api.fetch_guild(1)
        await api.list_guild_channels(1)
        await api.list_guild_members(1, limit=10)
        await api.get_guild_member(1, 2)
        await api.list_guild_roles(1)
        await api.get_guild_widget_png(1, "shield")
        await api.get_current_authorization("demo")
        await api.get_bot_application_info()
        await api.get_user_info("demo")
        await api.get_current_user()
        await api.modify_channel(1, {"name": "test"})
        await api.edit_message(1, 2, {"content": "hello"})
        await api.modify_guild_role(1, 2, {"name": "test"})
        await api.send_message(1, {"content": "hello"})
        await api.start_thread_from_message(1, 2, {"name": "test"})
        await api.start_thread_without_message(1, {"name": "test", "type": 11})
        await api.create_guild_role(1, {"name": "test"})
        await api.create_interaction_response(
            1, "sample", {"type": 4, "data": {"content": "hello"}}
        )
        await api.bulk_overwrite_global_commands(1, [])
        await api.bulk_overwrite_guild_commands(1, 2, [])
        await api.add_reaction(1, 2, "wave:77")
        await api.join_thread(1)
        await api.ban_guild_member(1, 2, delete_message_seconds=5)
        await api.add_guild_member_role(1, 2, 3)
        await api.create_forum(1, "demos", "Rust", gallery=True)
        await api.forum_post(1, "Echo", "@everyone", 42)
    finally:
        await api.close()


asyncio.run(main())
