//! Start offline. Only pass --live with a test channel and a consenting listener.
//! Explicit live playback only. No recording.
#[path = "support/chime.rs"]
mod chime;
use std::{env, time::Duration};
use tokio::time::timeout;
use vaidcord::{
    Client, Config, GatewayClient, GatewayEvent, Intents,
    voice::{AudioSource, opus::Decoder},
};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut track = chime::chime()?;
    let mut decoder = Decoder::new()?;
    let mut frames = 0;
    while let Some(packet) = track.next_frame().await? {
        assert_eq!(decoder.decode(Some(&packet), false)?.len(), 1920);
        frames += 1;
    }
    assert_eq!(frames, 40);
    println!("Offline: 40 Opus frames decoded.");
    if !env::args().any(|a| a == "--live") {
        return Ok(());
    }
    let guild = env::var("VAIDCORD_VOICE_GUILD_ID")?.parse()?;
    let channel = env::var("VAIDCORD_VOICE_CHANNEL_ID")?.parse()?;
    let client = Client::new(Config::new(env::var("DISCORD_BOT_TOKEN")?));
    let mut gateway = GatewayClient::new(client)
        .connect(Intents::GUILDS | Intents::GUILD_VOICE_STATES)
        .await?;
    let user = timeout(Duration::from_secs(15), async {
        loop {
            match gateway.next_event().await {
                Some(GatewayEvent::Dispatch(d)) if d.t.as_deref() == Some("READY") => {
                    break Ok(d.d["user"]["id"].as_str().unwrap_or_default().to_owned());
                }
                Some(GatewayEvent::Error(e)) => break Err(e),
                None => break Err(vaidcord::Error::Voice("gateway closed".into())),
                _ => {}
            }
        }
    })
    .await??
    .parse()?;
    println!("Gateway ready. Joining self-deafened.");
    let mut call = match gateway.join_voice(guild, channel, user, false).await {
        Ok(call) => call,
        Err(err) => {
            gateway.handle().shutdown().await;
            return Err(err.into());
        }
    };
    println!("Transport {}, DAVE v1 negotiated.", call.mode());
    if env::args().any(|arg| arg == "--probe-only") {
        call.disconnect().await?;
        gateway.handle().shutdown().await;
        println!("Voice probe complete. No audio sent.");
        return Ok(());
    }
    let sent = call.play(&mut chime::chime()?).await;
    call.disconnect().await?;
    gateway.handle().shutdown().await;
    println!("Sent {} frames. Check both notes with a listener.", sent?);
    Ok(())
}
