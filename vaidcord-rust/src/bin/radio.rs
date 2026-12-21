//! Duplex-capable DAVE worker. No Discord connection unless --live is explicit.
#[path = "chime.inc"]
mod chime;
use std::{collections::HashSet, env, time::Duration};
use tokio::time::timeout;
use vaidcord::{
    Client, Config, Error, GatewayClient, GatewayEvent, Intents,
    voice::{self, AudioSource, PcmSource, opus::Decoder},
};

fn targets(value: &str) -> Result<Vec<(u64, u64)>, Error> {
    let mut guilds = HashSet::new();
    let invalid = || Error::Voice("expected guild:channel pairs, one channel per guild".into());
    value
        .split(',')
        .map(|pair| {
            let (g, c) = pair.split_once(':').ok_or_else(invalid)?;
            let g = g.parse().map_err(|_| invalid())?;
            let c = c.parse().map_err(|_| invalid())?;
            if g == 0 || c == 0 || !guilds.insert(g) {
                return Err(invalid());
            }
            Ok((g, c))
        })
        .collect()
}

async fn write_pcm(samples: &[i16]) -> Result<(), Error> {
    use tokio::io::AsyncWriteExt;
    let bytes: Vec<_> = samples.iter().flat_map(|x| x.to_le_bytes()).collect();
    let mut out = tokio::io::stdout();
    out.write_all(&bytes)
        .await
        .map_err(|e| Error::Voice(e.to_string()))?;
    out.flush().await.map_err(|e| Error::Voice(e.to_string()))
}
async fn run(
    mut source: impl AudioSource,
    live: bool,
    listen: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if !live {
        let mut decoder = Decoder::new()?;
        let mut frames = 0;
        while let Some(opus) = source.next_frame().await? {
            let samples = decoder.decode(Some(&opus), false)?;
            if listen {
                write_pcm(&samples).await?;
            }
            if samples.len() != 1920 {
                return Err("invalid Opus frame".into());
            }
            frames += 1;
        }
        if frames == 0 {
            return Err("empty source".into());
        }
        if !listen {
            println!("Offline: {frames} Opus frames verified.");
        }
        return Ok(());
    }
    let rooms = targets(&env::var("VAIDCORD_VOICE_TARGETS")?)?;
    let speaker = if listen {
        if rooms.len() != 1 {
            return Err("listen needs exactly one guild".into());
        }
        let id = env::var("VAIDCORD_LISTEN_USER_ID")?.parse::<u64>()?;
        if id == 0 {
            return Err("invalid speaker".into());
        }
        Some(id)
    } else {
        None
    };
    let config = Config::for_mode("PROD", &env::var("DISCORD_BOT_TOKEN")?)?;
    let mut gateway = GatewayClient::new(Client::new(config))
        .connect(Intents::GUILDS | Intents::GUILD_VOICE_STATES)
        .await?;
    let handle = gateway.handle();
    let mut calls = Vec::new();
    let result = async {
        let user = timeout(Duration::from_secs(20), async {
            loop {
                match gateway.next_event().await {
                    Some(GatewayEvent::Dispatch(d)) if d.t.as_deref() == Some("READY") => {
                        return d.d["user"]["id"]
                            .as_str()
                            .and_then(|s| s.parse::<u64>().ok());
                    }
                    None | Some(GatewayEvent::Error(_)) => return None,
                    _ => {}
                }
            }
        })
        .await
        .ok()
        .flatten()
        .ok_or_else(|| Error::Voice("Gateway READY failed".into()))?;
        for (guild, channel) in rooms {
            if listen {
                calls.push(gateway.join_listener(guild, channel, user).await?);
                eprintln!("Listening self-muted for five seconds. Speak now.");
                continue;
            }
            let call = gateway.join_voice(guild, channel, user, false).await?;
            println!(
                "Joined {guild}:{channel} self-deafened, {}, DAVE v1",
                call.mode()
            );
            calls.push(call);
        }
        let watch = async {
            while let Some(event) = gateway.next_event().await {
                if matches!(
                    event,
                    GatewayEvent::Disconnected { .. } | GatewayEvent::Error(_)
                ) {
                    break;
                }
            }
            Err(Error::Voice(
                "Gateway disconnected during voice session".into(),
            ))
        };
        if let Some(id) = speaker {
            let mut input = calls[0]
                .take_input()
                .ok_or_else(|| Error::Voice("missing input".into()))?;
            let deadline = tokio::time::sleep(Duration::from_secs(5));
            tokio::pin!(deadline, watch);
            let mut count = 0;
            loop {
                tokio::select! {
                    biased;
                    _=&mut deadline=>return Ok(count),
                    closed=&mut watch=>return closed,
                    frame=input.recv_from(id)=>{
                        let frame=frame?.ok_or_else(||Error::Voice("voice input closed".into()))?;
                        write_pcm(&frame.samples).await?;
                        count+=1;
                    }
                }
            }
        }
        tokio::select! {
            sent=voice::broadcast(&mut calls,&mut source)=>sent,
            closed=watch=>closed,
        }
    }
    .await;
    let count = calls.len();
    let mut cleanup = Ok(());
    for call in calls {
        if let Err(err) = call.disconnect().await {
            cleanup = Err(err)
        }
    }
    handle.shutdown().await;
    let sent = result?;
    cleanup?;
    if listen {
        eprintln!("Received {sent} frames.");
        return Ok(());
    }
    if sent == 0 {
        return Err("empty source".into());
    }
    println!("Sent {sent} frames per guild to {count} guild(s).");
    Ok(())
}
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut live = false;
    let mut listen = false;
    let mut pcm = false;
    for arg in env::args().skip(1) {
        match arg.as_str() {
            "--listen" => listen = true,
            "--live" => live = true,
            "--pcm" => pcm = true,
            _ => return Err("usage: vaidcord-radio [--live] [--pcm | --listen]".into()),
        }
    }
    use std::io::IsTerminal;
    if listen && (pcm || std::io::stdout().is_terminal()) {
        return Err("pipe --listen to a PCM consumer, without --pcm".into());
    }
    if pcm {
        run(PcmSource::new(tokio::io::stdin())?, live, listen).await
    } else {
        run(chime::chime()?, live, listen).await
    }
}
#[test]
fn reject_two_channels_in_one_guild() {
    assert!(targets("1:2,1:3").is_err());
    assert!(targets("1:2,3:4").is_ok());
    assert!(targets("1:0").is_err());
}
