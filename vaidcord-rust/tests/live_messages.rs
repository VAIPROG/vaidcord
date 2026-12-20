use std::env;
use vaidcord::{Client, Config, MessagePayload};
#[tokio::test]
#[ignore = "requires tools/live/run.py and a dedicated test guild"]
async fn live_messages() -> Result<(), Box<dyn std::error::Error>> {
    let room = env::var("VAIDCORD_LIVE_ROOM")?.parse::<u64>()?;
    let name = env::var("VAIDCORD_LIVE_NAME")?;
    let guild = env::var("VAIDCORD_LIVE_GUILD")?;
    let api = Client::new(Config::new(env::var("DISCORD_BOT_TOKEN")?));
    let ch = api.fetch_channel(room).await?;
    assert!(name.starts_with("vc-check-") && ch.name == Some(name) && ch.guild_id == Some(guild));
    let msg = api
        .send_message(room, &MessagePayload::text("Rust"))
        .await?;
    api.edit_message(room, &msg.id, &MessagePayload::text("Rust OK"))
        .await?;
    assert_eq!(api.get_message(room, &msg.id).await?.content, "Rust OK");
    api.create_reaction(room, &msg.id, "✅").await?;
    api.delete_own_reaction(room, &msg.id, "✅").await?;
    api.delete_message(room, &msg.id).await?;
    Ok(())
}
