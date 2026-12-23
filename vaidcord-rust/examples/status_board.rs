//! Start MockCord before running this example.
use vaidcord::MockCord;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mock = MockCord::new();
    let api = mock.api();
    let chat = api.chat(123);
    chat.typing().await?;
    let id = chat.say("Checking voice…").await?.id.parse()?;
    chat.pin(id).await?;
    chat.edit(id, "Ready").await?;
    assert_eq!(chat.get(id).await?.content, "Ready");
    chat.react(id, "🎧").await?;
    let answer = chat.reply(id, "Room open").await?;
    chat.unreact(id, "🎧").await?;
    chat.unpin(id).await?;
    chat.delete(answer.id.parse()?).await?;
    chat.delete(id).await?;
    Ok(())
}
