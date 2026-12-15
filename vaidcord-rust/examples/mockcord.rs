use vaidcord::{MessagePayload, MockCord};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mock = MockCord::new();
    let api = mock.api();
    let guest = mock.inject_message(124, 42, "!join").await?;
    assert_eq!(api.get_message(124, &guest.id).await?.author.id, "42");
    api.delete_message(124, &guest.id).await?;
    let sent = api
        .send_message(123, &MessagePayload::text("**Rust** online"))
        .await?;
    assert_eq!(sent.content, "**Rust** online");
    Ok(())
}
