//! Create a temporary room, post as a second bot and clean up.
use vaidcord::{MessagePayload, MockCord};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), vaidcord::Error> {
    let mock = MockCord::new();
    let room = mock.create_channel("party-room").await?;
    let host = mock.create_bot("Orbit").await?;
    let message = host
        .api()
        .send_message(room, &MessagePayload::text("Who's in?"))
        .await?;
    println!("{}: {}", message.author.username, message.content);
    mock.api().delete_channel(room).await
}
