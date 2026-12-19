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
