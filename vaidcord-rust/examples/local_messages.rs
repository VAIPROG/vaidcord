//! Start examples/local_stage.py --serve in the Python SDK.
use vaidcord::{Client, Config, MessagePayload, bold};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), vaidcord::Error> {
    let mut config = Config::new("local");
    config.base_url = "http://127.0.0.1:18080/api".into();
    let api = Client::new(config);
    let sent = api
        .send_message(123, &MessagePayload::text("Waiting for audio"))
        .await?;
    let update = MessagePayload::text(bold("Ready"));
    api.edit_message(123, &sent.id, &update).await?;
    let message = api.get_message(123, &sent.id).await?;
    assert_eq!(message.content, "**Ready**");
    println!("{}: {}", message.id, message.content);
    api.delete_message(123, &sent.id).await?;
    Ok(())
}
