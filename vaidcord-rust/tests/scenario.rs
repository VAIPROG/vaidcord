//! Run with MOCKCORD_TEST=1 against the local Rust server.
use vaidcord::{MessagePayload, MockCord};

#[tokio::test]
async fn reply_after_webhook() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var_os("MOCKCORD_TEST").is_none() {
        return Ok(());
    }
    let mock = MockCord::new();
    let prompt = mock.inject_message(123, 42, "!ping").await?;
    mock.webhook().send("other").await?;
    let sent = mock
        .api()
        .send_message(123, &MessagePayload::text("pong"))
        .await?;
    assert_eq!(mock.wait_for_reply(&prompt).await?.id, sent.id);
    Ok(())
}

#[tokio::test]
async fn guild_boundaries() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var_os("MOCKCORD_TEST").is_none() {
        return Ok(());
    }
    use futures_util::TryStreamExt;
    use serde_json::json;
    use vaidcord::resources::SearchGuildMessagesQuery;
    let mock = MockCord::new();
    let a = mock.create_guild("Studio").await?;
    let b = mock.create_guild("Rehearsal").await?;
    assert_ne!(a, b);
    assert_eq!(mock.set_boosts(a, 14).await?["premium_tier"], 3);
    assert_eq!(mock.set_boosts(b, 1).await?["premium_tier"], 0);
    let first = mock.create_voice_channel(a, "Main").await?;
    assert_ne!(first, mock.create_voice_channel(a, "Lobby").await?);
    let api = mock.api();
    let room = api
        .create_guild_channel(a, &json!({"name":"news","type":0}))
        .await?;
    let id = room["id"].as_str().unwrap().parse()?;
    let guest = mock.inject_message(id, 42, "unique announcement").await?;
    let report = mock
        .report_state(&guest, "member", None, Some("reading"))
        .await?;
    assert_eq!(report.guild_id, a.to_string());
    assert!(!mock.states().await?.is_empty());
    mock.index_pending(1, 0).await?;
    for (guild, expected) in [(a, 1), (b, 0)] {
        let query = SearchGuildMessagesQuery {
            content: Some("announcement".into()),
            ..Default::default()
        };
        let hits: Vec<_> = api.iter_search_hits(guild, query).try_collect().await?;
        assert_eq!(hits.len(), expected);
    }
    assert_eq!(mock.reset_channel(id).await?, 1);
    assert!(!mock.events().await?.is_empty());
    mock.clear_faults().await?;
    Ok(())
}
