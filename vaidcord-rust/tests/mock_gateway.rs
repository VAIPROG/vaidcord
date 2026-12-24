use std::time::Duration;
use tokio::time::timeout;
use vaidcord::{
    Bot, Config, Router,
    gateway::{GuildMembersRequest, PresenceUpdate},
};

#[tokio::test]
async fn mock_gateway_lifecycle() {
    if std::env::var("MOCKCORD_TEST").as_deref() != Ok("1") {
        return;
    }
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let mut router = Router::new();
    router.on_ready(move |_| {
        tx.send(()).unwrap();
        Ok(())
    });
    let bot = Bot::builder()
        .config(Config::for_mode("MOCK", "").unwrap())
        .router(router)
        .on_error(|e| panic!("{e}"))
        .build()
        .unwrap();
    let (handle, task) = bot.spawn().await.unwrap();
    timeout(Duration::from_secs(5), rx.recv())
        .await
        .unwrap()
        .unwrap();
    handle
        .update_presence(&PresenceUpdate::status("idle"))
        .await
        .unwrap();
    handle
        .request_guild_members(&GuildMembersRequest {
            guild_id: "999".into(),
            query: String::new(),
            limit: 0,
            presences: false,
            user_ids: None,
            nonce: Some("test".into()),
        })
        .await
        .unwrap();
    handle.shutdown().await;
    timeout(Duration::from_secs(5), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(
        handle
            .update_presence(&PresenceUpdate::status("online"))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn guild_role_and_presence_lifecycle() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var("MOCKCORD_TEST").as_deref() != Ok("1") {
        return Ok(());
    }
    use serde_json::json;
    let mock = vaidcord::MockCord::new();
    let api = mock.api();
    let a = mock.create_guild("Team A").await?;
    let b = mock.create_guild("Team B").await?;
    api.modify_guild(a, &json!({"owner_id":"42"})).await?;
    assert_eq!(api.get_guild(a).await?.owner_id.as_deref(), Some("42"));
    let role = api
        .create_guild_role(a, &json!({"name":"Staff","color":42}))
        .await?;
    let id = &role.id;
    assert_eq!(
        api.modify_guild_role(a, id, &json!({"name":"Host"}))
            .await?
            .name,
        "Host"
    );
    assert!(api.add_guild_member_role(b, 42, id).await.is_err());
    for _ in 0..2 {
        api.add_guild_member_role(a, 42, id).await?;
    }
    assert_eq!(api.get_guild_member(a, 42).await?.roles, vec![id.clone()]);
    assert!(api.get_guild_member(b, 42).await?.roles.is_empty());
    assert!(
        api.list_guild_members(a, 100)
            .await?
            .iter()
            .any(|m| m.roles.contains(id))
    );
    api.remove_guild_member_role(a, 42, id).await?;
    assert!(api.get_guild_member(a, 42).await?.roles.is_empty());
    api.add_guild_member_role(a, 42, id).await?;
    api.delete_guild_role(a, id).await?;
    assert!(api.get_guild_member(a, 42).await?.roles.is_empty());
    assert_eq!(api.get_guild_roles(a).await?.len(), 1);
    mock.set_profile(42, &json!({"guild_id":a.to_string(),"status":"invisible"}))
        .await?;
    assert!(
        mock.events()
            .await?
            .iter()
            .any(|e| e["type"] == "PRESENCE_UPDATE" && e["data"]["status"] == "offline")
    );
    assert!(
        mock.set_profile(42, &json!({"status":"bad"}))
            .await
            .is_err()
    );
    Ok(())
}

#[tokio::test]
async fn mock_fault_controls() -> Result<(), vaidcord::Error> {
    if std::env::var("MOCKCORD_TEST").as_deref() != Ok("1") {
        return Ok(());
    }
    let m = vaidcord::MockCord::new();
    assert!(m.http_error(200).await.is_err());
    m.index_pending(1, 1).await?;
    m.clear_faults().await?;
    let ch = m.create_channel("purge-fixture").await?;
    m.inject_message(ch, 2, "remove me").await?;
    assert_eq!(m.reset_channel(ch).await?, 1);
    assert_eq!(m.reset_channel(ch).await?, 0);
    Ok(())
}

#[tokio::test]
async fn gateway_stream_and_foreground_bot() {
    if std::env::var("MOCKCORD_TEST").as_deref() != Ok("1") {
        return;
    }
    let config = Config::for_mode("MOCK", "").unwrap();
    let gateway = vaidcord::gateway::GatewayClient::new(vaidcord::Client::new(config.clone()));
    let (mut events, mut errors) = gateway.stream_updates(1).await.unwrap();
    let event = timeout(Duration::from_secs(4), events.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(event.t.as_deref(), Some("READY"));
    assert!(errors.try_recv().is_err());
    drop(events);
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let mut router = Router::new();
    router.on_ready(|_| Err(vaidcord::Error::Other("handler test".into())));
    let run = Bot::builder()
        .config(config)
        .router(router)
        .on_error(move |e| {
            tx.send(e.to_string()).unwrap();
        })
        .run();
    tokio::select! {
       result=run=>panic!("{result:?}"),
       err=rx.recv()=>assert!(err.unwrap().contains("handler test")),
       _=tokio::time::sleep(Duration::from_secs(5))=>panic!("missing callback")
    }
}
