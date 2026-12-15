use vaidcord::{Client, Config, MessagePayload};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api = Client::new(Config::for_mode("MOCK", "")?);
    let sent = api
        .send_message(123, &MessagePayload::text("**Rust** online"))
        .await?;
    assert_eq!(sent.content, "**Rust** online");
    Ok(())
}
