//! Start MockCord before running this example.
use vaidcord::{MessagePayload, MockCord, bold};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), vaidcord::Error> {
    let mock = MockCord::new();
    let api = mock.api();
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
