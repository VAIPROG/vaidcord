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
    chat.super_react(id, "🎧").await?;
    mock.super_react(123, id, 42, "dance:123456789012345678", true)
        .await?;
    let query = vaidcord::ReactionQuery {
        super_only: true,
        ..Default::default()
    };
    let voters = api
        .list_reactions(123, id, "dance:123456789012345678", query)
        .await?;
    assert_eq!(voters.len(), 1);
    assert_eq!(voters[0].id, "42");
    mock.super_react(123, id, 42, "dance:123456789012345678", false)
        .await?;
    let answer = chat.reply(id, "Room open").await?;
    chat.unreact(id, "🎧").await?;
    chat.unpin(id).await?;
    chat.delete(answer.id.parse()?).await?;
    chat.delete(id).await?;
    Ok(())
}
