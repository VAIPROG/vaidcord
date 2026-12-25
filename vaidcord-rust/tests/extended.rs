//! Run under mockcord/tests/extended.py.
use serde_json::json;
use vaidcord::MockCord;
#[tokio::test]
async fn extended_rest() -> Result<(), vaidcord::Error> {
    if std::env::var("VAIDCORD_RECORDER").as_deref() != Ok("1") {
        return Ok(());
    }
    let mock = MockCord::new();
    let api = mock.api();
    assert_eq!(
        api.upload_application_attachment(1, "fixture.bin", b"abc")
            .await?,
        json!({"id":"9"})
    );
    assert_eq!(
        api.edit_application_command_permissions(1, 2, 3, "demo", &json!({"permissions":[]}))
            .await?,
        json!({"id":"9"})
    );
    assert_eq!(
        api.update_application_role_connection_metadata(
            1,
            &[json!({"key":"wins","type":1,"name":"Wins","description":"Games won"})]
        )
        .await?,
        json!([])
    );
    assert_eq!(
        api.group_dm_add_recipient(1, 2, &json!({"access_token":"guest"}))
            .await?,
        json!({"id":"9"})
    );
    assert_eq!(
        api.group_dm_add_recipient(1, 2, &json!({"access_token":"guest"}))
            .await?,
        json!(null)
    );
    api.modify_guild_channel_positions(1, &[json!({"id":"9","position":2})])
        .await?;
    assert_eq!(
        api.add_guild_member(1, 2, &json!({"access_token":"guest"}))
            .await?,
        json!({"id":"9"})
    );
    assert_eq!(
        api.add_guild_member(1, 2, &json!({"access_token":"guest"}))
            .await?,
        json!(null)
    );
    assert_eq!(
        api.get_guild_new_member_welcome(1).await?,
        json!({"id":"9"})
    );
    assert_eq!(api.get_guild_new_member_welcome(1).await?, json!(null));
    assert_eq!(
        api.modify_guild_role_positions(1, &[json!({"id":"9","position":2})])
            .await?,
        json!([])
    );
    assert_eq!(
        api.create_guild_sticker(1, "Star", "Blue", "star", "fixture.bin", b"abc")
            .await?,
        json!({"id":"9"})
    );
    assert_eq!(
        api.bulk_update_lobby_members(1, &[json!({"id":"9"})])
            .await?,
        json!([])
    );
    api.update_user_message_external_moderation_metadata(1, 2, 3, &json!({"flag":"review"}))
        .await?;
    api.partner_sdk_unmerge_provisional_account(
        &json!({"client_id":"1","external_auth_type":1,"external_auth_token":"demo"}),
    )
    .await?;
    api.bot_partner_sdk_unmerge_provisional_account(&json!({"external_user_id":"guest"}))
        .await?;
    assert_eq!(
        api.partner_sdk_token(
            &json!({"client_id":"1","external_auth_type":1,"external_auth_token":"demo"})
        )
        .await?,
        json!({"id":"9"})
    );
    assert_eq!(
        api.bot_partner_sdk_token(&json!({"external_user_id":"guest"}))
            .await?,
        json!({"id":"9"})
    );
    api.delete_current_user_application_role_connection(1, "demo")
        .await?;
    assert_eq!(
        api.get_current_user_application_role_connection(1, "demo")
            .await?,
        json!({"id":"9"})
    );
    assert_eq!(
        api.update_current_user_application_role_connection(
            1,
            "demo",
            &json!({"metadata":{"wins":"2"}})
        )
        .await?,
        json!({"id":"9"})
    );
    assert_eq!(api.get_current_user_connections("demo").await?, json!([]));
    assert_eq!(
        api.get_current_user_guild_member(1, "demo").await?,
        json!({"id":"9"})
    );

    api.delete_channel(1).await?;
    api.delete_message(1, 2).await?;
    api.delete_all_reactions(1, 2).await?;
    api.clear_emoji(1, 2, "wave:77").await?;
    api.delete_own_reaction(1, 2, "wave:77").await?;
    api.delete_user_reaction(1, 2, "wave:77", 4).await?;
    api.leave_thread(1).await?;
    api.remove_guild_ban(1, 2).await?;
    api.remove_guild_member(1, 2).await?;
    api.remove_guild_member_role(1, 2, 3).await?;
    api.delete_guild_role(1, 2).await?;
    api.list_global_commands(1).await?;
    api.list_guild_commands(1, 2).await?;
    api.fetch_channel(1).await?;
    api.get_messages(1, 10).await?;
    api.get_message(1, 2).await?;
    api.list_reactions(1, 2, "wave:77", Default::default())
        .await?;
    api.get_guild(1).await?;
    api.get_guild_channels(1).await?;
    api.list_guild_members(1, 10).await?;
    api.get_guild_member(1, 2).await?;
    api.get_guild_roles(1).await?;
    api.get_guild_widget_png(1, "shield").await?;
    api.get_current_authorization("demo").await?;
    api.get_bot_application_info().await?;
    api.get_user_info("demo").await?;
    api.get_current_user().await?;
    api.modify_channel(1, &json!({"name": "test"})).await?;
    api.edit_message(1, 2, &vaidcord::MessagePayload::text("hello"))
        .await?;
    api.modify_guild_role(1, 2, &json!({"name": "test"}))
        .await?;
    api.send_message(1, &vaidcord::MessagePayload::text("hello"))
        .await?;
    api.start_thread_from_message(1, 2, "test").await?;
    api.start_thread(1, "test", 11).await?;
    api.create_guild_role(1, &json!({"name": "test"})).await?;
    api.create_interaction_response(
        1,
        "sample",
        &vaidcord::InteractionResponse::message("hello"),
    )
    .await?;
    api.bulk_overwrite_global_commands(1, &[]).await?;
    api.bulk_overwrite_guild_commands(1, 2, &[]).await?;
    api.create_reaction(1, 2, "wave:77").await?;
    api.join_thread(1).await?;
    api.create_guild_ban(1, 2, 5).await?;
    api.add_guild_member_role(1, 2, 3).await?;
    api.create_forum(1, "demos", &["Rust"], true).await?;
    api.forum_post(1, "Echo", "@everyone", &[42]).await?;
    Ok(())
}
