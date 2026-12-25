//! Create a temporary room, post as a second bot and clean up.
use vaidcord::{MessagePayload, MockCord};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), vaidcord::Error> {
    let mock = MockCord::new();
    let host = mock.create_bot("Orbit").await?;
    let room = mock.create_channel("party-room").await?;
    let message = host
        .api()
        .send_message(room, &MessagePayload::text("Who's in?"))
        .await;
    mock.api().delete_channel(room).await?;
    let message = message?;
    println!("{}: {}", message.author.username, message.content);
    Ok(())
}
