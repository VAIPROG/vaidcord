//! Run with --features voice-test. Both peers stay local.
//! Run both ends of a DAVE call on loopback, without credentials.
#[path = "support/chime.rs"]
mod chime;
#[path = "support/peer.rs"]
mod peer;

use std::time::Duration;
use tokio::{net::TcpListener, time::timeout};
use vaidcord::{Client, Config, GatewayClient, GatewayEvent, Intents, voice::ReceiveStats};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    timeout(Duration::from_secs(15), check_call())
        .await
        .expect("local voice test timed out");
}

async fn check_call() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut config = Config::new("local");
    config.base_url = format!("http://{}/api", listener.local_addr().unwrap());
    let server = tokio::spawn(peer::serve(listener));
    let mut gateway = GatewayClient::new(Client::new(config))
        .connect(Intents::GUILD_VOICE_STATES)
        .await
        .unwrap();
    while let Some(event) = gateway.next_event().await {
        if matches!(event, GatewayEvent::Connected { .. }) {
            break;
        }
    }
    let mut call = gateway.join_listener(10, 20, 30).await.unwrap();
    assert!(
        matches!(gateway.next_event().await,Some(GatewayEvent::Dispatch(d)) if d.t.as_deref()==Some("READY"))
    );
    call.set_muted(false).await.unwrap();
    let mut input = call.take_input().unwrap();
    assert!(call.take_input().is_none());
    let mut second = gateway.join_voice(11, 21, 30, false).await.unwrap();
    assert!(second.take_input().is_none());
    let mut calls = [call, second];
    let mut track = chime::chime().unwrap();
    {
        let playback = vaidcord::voice::broadcast(&mut calls, &mut track);
        tokio::pin!(playback);
        let reply = tokio::select! {
            r = input.recv_from(40) => r.unwrap().unwrap(),
            _ = &mut playback => panic!("expected a reply during playback"),
        };
        assert_eq!(reply.user_id, Some(40));
        assert!(reply.samples.iter().any(|s| s.unsigned_abs() > 100));
        assert_eq!(
            input.stats(),
            ReceiveStats {
                invalid_transport: 1,
                ..Default::default()
            }
        );
        drop(input);
        assert_eq!(playback.await.unwrap(), 40);
    }
    for call in calls {
        call.disconnect().await.unwrap();
    }
    server.await.unwrap();
    gateway.handle().shutdown().await;
    println!(
        "DAVE v1 in two guilds. Each received 40 audio packets and five silence packets. Both left cleanly."
    );
}
