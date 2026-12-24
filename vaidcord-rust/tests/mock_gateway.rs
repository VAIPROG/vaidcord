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
