//! Replay a moderation shift on a running MockCord server.
mod desk;
use vaidcord::{MessagePayload, MockCord};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mock = MockCord::new();
    let cases: Vec<[String; 3]> =
        serde_json::from_str(&std::fs::read_to_string("../tools/mod-desk.json")?)?;
    let room = mock.create_channel("mod-desk").await?;
    let mut desk = desk::Desk::default();
    let result: Result<(), Box<dyn std::error::Error>> = async {
        for [user, command, expected] in cases {
            let msg = mock.inject_message(room, user.parse()?, &command).await?;
            let reply = desk.reply(&msg.author.id, &msg.content);
            let sent = mock
                .api()
                .send_message(room, &MessagePayload::text(reply))
                .await?;
            println!("{user} {command} → {}", sent.content);
            if sent.content != expected {
                return Err(format!("Expected {expected}").into());
            }
        }
        Ok(())
    }
    .await;
    mock.api().delete_channel(room).await?;
    result
}
