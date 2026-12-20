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
    finally:
        await api.close()


asyncio.run(main())
