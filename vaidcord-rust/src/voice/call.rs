//! One guild call. A background task processes key changes even between tracks.
use super::input::Counters;
use super::{dave, *};
use crate::{Error, GatewayConnection, GatewayEvent, GatewayHandle};
use davey::{DaveSession, MediaType};
use serde_json::{Value, json};
use std::{
    num::NonZeroU16,
    sync::{Arc, atomic::Ordering},
    time::Duration,
};
use tokio::{
    sync::{mpsc, oneshot},
    time::timeout,
};

fn error(text: &str) -> Error {
    Error::Voice(text.into())
}
fn state(guild: u64, channel: Option<u64>, deaf: bool) -> Value {
    json!({"op":4,"d":{"guild_id":guild.to_string(),"channel_id":channel.map(|c|c.to_string()),"self_mute":false,"self_deaf":deaf}})
}

struct Membership {
    handle: Option<GatewayHandle>,
    guild: u64,
}
impl Drop for Membership {
    fn drop(&mut self) {
        if let Some(h) = &self.handle {
            h.try_leave(self.guild);
        }
    }
}

impl GatewayHandle {
    /// Update the bot voice state for one guild. Use None to leave.
    pub async fn update_voice_state(
        &self,
        guild: u64,
        channel: Option<u64>,
        mute: bool,
        deaf: bool,
    ) -> Result<(), Error> {
        let mut payload = state(guild, channel, deaf);
        payload["d"]["self_mute"] = json!(mute);
        self.send(payload).await
    }
}

impl GatewayConnection {
    /// Call after READY with GUILD_VOICE_STATES enabled. Other dispatches
    /// remain available via next_event. Set listen only with speaker consent.
    pub async fn join_voice(
        &mut self,
        guild: u64,
        channel: u64,
        user: u64,
        listen: bool,
    ) -> Result<VoiceCall, Error> {
        self.join_with_state(guild, channel, user, listen, false)
            .await
    }

    /// Join self-muted with input enabled from the first Gateway update.
    pub async fn join_listener(
        &mut self,
        guild: u64,
        channel: u64,
        user: u64,
    ) -> Result<VoiceCall, Error> {
        self.join_with_state(guild, channel, user, true, true).await
    }

    async fn join_with_state(
        &mut self,
        guild: u64,
        channel: u64,
        user: u64,
        listen: bool,
        mute: bool,
    ) -> Result<VoiceCall, Error> {
        let handle = self.handle();
        handle
            .update_voice_state(guild, Some(channel), mute, !listen)
            .await?;
        let membership = Membership {
            handle: Some(handle),
            guild,
        };
        let result = timeout(Duration::from_secs(20), async {
            let mut session = None;
            let mut server = None;
            let gid = guild.to_string();
            let uid = user.to_string();
            let cid = channel.to_string();
            loop {
                let event = self
                    .events
                    .recv()
                    .await
                    .ok_or_else(|| error("gateway closed during join"))?;
                if let GatewayEvent::Dispatch(d) = &event
                    && d.d["guild_id"] == gid
                {
                    match d.t.as_deref() {
                        Some("VOICE_STATE_UPDATE")
                            if d.d["user_id"] == uid && d.d["channel_id"] == cid =>
                        {
                            session = d.d["session_id"].as_str().map(str::to_owned)
                        }
                        Some("VOICE_SERVER_UPDATE") => {
                            server = d.d["endpoint"]
                                .as_str()
                                .zip(d.d["token"].as_str())
                                .map(|(e, t)| (e.to_owned(), t.to_owned()))
                        }
                        _ => {}
                    }
                }
                let disconnected = matches!(event, GatewayEvent::Disconnected { .. });
                self.pending.push_back(event);
                if disconnected || self.pending.len() > 4096 {
                    return Err(error(
                        "gateway interrupted or backlog full during voice join",
                    ));
                }
                if let (Some(session_id), Some((endpoint, token))) = (&session, &server) {
                    let id = VoiceIdentify {
                        server_id: gid,
                        user_id: uid,
                        session_id: session_id.clone(),
                        token: token.clone(),
                        max_dave_protocol_version: 1,
                    };
                    return VoiceCall::connect(endpoint, id, user, channel, listen, membership)
                        .await;
                }
            }
        })
        .await
        .map_err(|_| error("voice join timed out"))
        .and_then(|call| call);
        if let Some(log) = &self.logger {
            match &result {
                Ok(_) => log.success("Voice connected"),
                Err(_) => log.sdk_failed("Voice join failed"),
            }
        }
        result
    }
}

async fn next(ws: &mut VoiceGatewayClient) -> Result<VoiceGatewayNotice, Error> {
    match ws.next_event().await {
        Some(VoiceGatewayEvent::Notice(n)) => Ok(n),
        Some(VoiceGatewayEvent::Error(e)) => Err(e),
        Some(VoiceGatewayEvent::Closed { close_code, .. }) => {
            Err(Error::Voice(format!("voice closed: {close_code:?}")))
        }
        None => Err(error("voice socket closed")),
    }
}

enum Command {
    Speaking(bool),
    Packet(Vec<u8>, oneshot::Sender<()>),
}
struct Speaking(mpsc::Sender<Command>);
impl Drop for Speaking {
    fn drop(&mut self) {
        let _ = self.0.try_send(Command::Speaking(false));
    }
}

/// A connected voice channel. Explicitly disconnect before shutting down the gateway.
pub struct VoiceCall {
    channel: u64,
    deaf: bool,
    membership: Membership,
    commands: mpsc::Sender<Command>,
    incoming: Option<VoiceInput>,
    counters: Arc<Counters>,
    task: Option<tokio::task::JoinHandle<Result<(), Error>>>,
    mode: String,
}

impl VoiceCall {
    async fn connect(
        endpoint: &str,
        id: VoiceIdentify,
        user: u64,
        channel: u64,
        listen: bool,
        membership: Membership,
    ) -> Result<Self, Error> {
        let mut ws = VoiceGatewayClient::connect(endpoint, id, None).await?;
        let mut early = Vec::new();
        let ready = loop {
            match next(&mut ws).await? {
                VoiceGatewayNotice::Ready(r) => break r,
                n => early.push(n),
            }
        };
        let mode = select_encryption_mode(&ready.modes).ok_or_else(|| error("no shared cipher"))?;
        let udp = VoiceUdpSocket::connect(&ready.ip, ready.port).await?;
        let (address, port) = udp.discover_ip(ready.ssrc, Duration::from_secs(5)).await?;
        ws.select_protocol(&address, port, mode).await?;
        let desc = loop {
            match next(&mut ws).await? {
                VoiceGatewayNotice::SessionDescription(d) => break d,
                n => early.push(n),
            }
        };
        if desc.mode != mode {
            return Err(error("unexpected voice cipher"));
        }
        if desc.dave_protocol_version != Some(1) {
            return Err(error("expected DAVE v1"));
        }
        let mut session =
            DaveSession::new(NonZeroU16::MIN, user, channel, None).map_err(dave::fail)?;
        dave::start(&ws, &mut session).await?;
        let cipher = create_voice_box(mode, &desc.secret_key)?;
        let mut receiver = VoiceReceiver::new(create_voice_box(mode, &desc.secret_key)?);
        for n in early {
            control(&ws, &mut receiver, &mut session, n).await?;
        }
        let (commands, mut rx) = mpsc::channel(8);
        let (tx, incoming) = mpsc::channel(50);
        let mut rtp = RtpSession::new(ready.ssrc);
        let counters = Arc::new(Counters::default());
        let stats = counters.clone();
        let task = tokio::spawn(async move {
            let mut waiting: Option<(Vec<u8>, oneshot::Sender<()>)> = None;
            loop {
                if session.can_encrypt()
                    && let Some((frame, done)) = waiting.take()
                    && !done.is_closed()
                {
                    let packet = session.encrypt_opus(&frame).map_err(dave::fail)?;
                    rtp.send_opus(&udp, cipher.as_ref(), &packet).await?;
                    let _ = done.send(());
                }
                tokio::select! {

                    event=next(&mut ws)=>control(&ws,&mut receiver,&mut session,event?).await?,
                    cmd=rx.recv(), if waiting.is_none()=>match cmd {
                        Some(Command::Packet(frame,done))=>waiting=Some((frame,done)),
                        Some(Command::Speaking(on))=>ws.set_speaking(ready.ssrc,u32::from(on)).await?,
                        None=>return Ok(()),
                    },
                    packet = udp.recv(), if listen && !tx.is_closed() => {
                        let mut frame = match receiver.process(&packet?) {
                            Ok(Some(frame)) => frame,
                            Ok(None) => continue,
                            Err(_) => {
                                stats.invalid_transport.fetch_add(1,Ordering::Relaxed);
                                continue;
                            }
                        };
                        if frame.opus != SILENCE_FRAME {
                            let Some(uid) = frame.user_id else {
                                stats.unknown_speaker.fetch_add(1,Ordering::Relaxed);
                                continue;
                            };
                            let Ok(opus) = session.decrypt(uid,MediaType::AUDIO,&frame.opus) else {
                                stats.invalid_dave.fetch_add(1,Ordering::Relaxed);
                                continue;
                            };
                            frame.opus = opus;
                        }
                        if let Err(mpsc::error::TrySendError::Full(_)) = tx.try_send(frame) {
                            stats.queue_full.fetch_add(1,Ordering::Relaxed);
                        }
                    }
                }
            }
        });
        Ok(Self {
            channel,
            deaf: !listen,
            membership,
            commands,
            incoming: listen.then(|| VoiceInput::new(incoming, counters.clone())),
            counters,
            task: Some(task),
            mode: mode.into(),
        })
    }
    /// Send Gateway self-mute without changing the input setting. Pause playback separately.
    pub async fn set_muted(&self, muted: bool) -> Result<(), Error> {
        self.membership
            .handle
            .as_ref()
            .ok_or_else(|| error("disconnected"))?
            .update_voice_state(self.membership.guild, Some(self.channel), muted, self.deaf)
            .await
    }
    pub fn mode(&self) -> &str {
        &self.mode
    }
    async fn stopped(&mut self) -> Error {
        if let Some(task) = self.task.take()
            && let Ok(Err(e)) = task.await
        {
            return e;
        }
        error("voice worker stopped")
    }
    async fn send(&mut self, frame: Vec<u8>) -> Result<(), Error> {
        let (tx, rx) = oneshot::channel();
        if self
            .commands
            .send(Command::Packet(frame, tx))
            .await
            .is_err()
        {
            return Err(self.stopped().await);
        }
        match timeout(Duration::from_secs(10), rx).await {
            Ok(Ok(())) => Ok(()),
            Ok(Err(_)) => Err(self.stopped().await),
            Err(_) => {
                if let Some(task) = self.task.take() {
                    task.abort();
                }
                Err(error("voice keys or UDP timed out"))
            }
        }
    }
    /// Play 20 ms Opus packets, including the five silence packets at EOF.
    pub async fn play(&mut self, source: &mut impl AudioSource) -> Result<usize, Error> {
        broadcast(std::slice::from_mut(self), source).await
    }
    /// Move receive access to a separate task while retaining playback here.
    pub fn take_input(&mut self) -> Option<VoiceInput> {
        self.incoming.take()
    }

    pub fn receive_stats(&self) -> ReceiveStats {
        self.counters.snapshot()
    }

    /// Play raw signed little-endian 48 kHz stereo PCM.
    pub async fn play_pcm(
        &mut self,
        reader: impl tokio::io::AsyncRead + Unpin + Send,
    ) -> Result<usize, Error> {
        self.play(&mut PcmSource::new(reader)?).await
    }

    /// Play pre-encoded 20 ms packets.
    pub async fn play_opus<I>(&mut self, packets: I) -> Result<usize, Error>
    where
        I: IntoIterator<Item = Vec<u8>>,
        I::IntoIter: Send,
    {
        self.play(&mut OpusFrameSource::new(packets.into_iter()))
            .await
    }

    /// Read one authenticated Opus packet. The bounded queue drops overflow.
    pub async fn recv(&mut self) -> Result<ReceivedFrame, Error> {
        let rx = self
            .incoming
            .as_mut()
            .ok_or_else(|| error("listening disabled or input already taken"))?;
        match rx.recv().await {
            Some(frame) => Ok(frame),
            None => Err(self.stopped().await),
        }
    }
    pub async fn disconnect(mut self) -> Result<(), Error> {
        if let Some(h) = &self.membership.handle {
            h.send(state(self.membership.guild, None, false)).await?;
        }
        self.membership.handle = None;
        Ok(())
    }
}
impl Drop for VoiceCall {
    fn drop(&mut self) {
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }
}

async fn control(
    ws: &VoiceGatewayClient,
    receiver: &mut VoiceReceiver,
    session: &mut DaveSession,
    n: VoiceGatewayNotice,
) -> Result<(), Error> {
    match n {
        VoiceGatewayNotice::Speaking { ssrc, user_id, .. } => receiver.map_ssrc(ssrc, user_id),
        VoiceGatewayNotice::ClientDisconnect { user_id } => receiver.forget_user(user_id),
        VoiceGatewayNotice::SessionDescription(_) => {
            return Err(error("voice session changed, rejoin required"));
        }
        other => dave::handle(ws, session, other).await?,
    }
    Ok(())
}

/// Play a single Opus stream in multiple guilds. Each call owns its DAVE
/// session, speaking state, transport keys and packet sequence.
pub async fn broadcast(
    calls: &mut [VoiceCall],
    source: &mut impl AudioSource,
) -> Result<usize, Error> {
    use futures_util::future::try_join_all;
    if calls.is_empty() {
        return Err(error("no voice calls"));
    }
    let mut guilds = std::collections::HashSet::new();
    if calls.iter().any(|c| !guilds.insert(c.membership.guild)) {
        return Err(error("Discord permits one voice channel per guild"));
    }
    let Some(first) = source.next_frame().await? else {
        return Ok(0);
    };
    let mut guards = Vec::new();
    for call in calls.iter() {
        call.commands
            .send(Command::Speaking(true))
            .await
            .map_err(|_| error("voice worker stopped"))?;
        guards.push(Speaking(call.commands.clone()));
    }
    let mut pacer = FramePacer::new();
    let mut packet = Some(first);
    let mut count = 0;
    while let Some(frame) = packet {
        pacer.tick().await;
        try_join_all(calls.iter_mut().map(|call| call.send(frame.clone()))).await?;
        count += 1;
        packet = source.next_frame().await?;
    }
    for _ in 0..5 {
        pacer.tick().await;
        try_join_all(
            calls
                .iter_mut()
                .map(|call| call.send(SILENCE_FRAME.to_vec())),
        )
        .await?;
    }
    Ok(count)
}
