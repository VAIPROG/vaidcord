![The VaidCord heroine and robot at a laptop](assets/local.webp)

[Guides](README.md) · [SDK cookbook](sdk.md) · [MockCord](../mockcord/README.md) · [REST lookup](../tools/COVERAGE.md#rest-methods)

# Check a voice call

| Step | [Python](../vaidcord-py/examples/check_voice_roundtrip.py) | [Rust](../vaidcord-rust/examples/check_voice_roundtrip.rs) | [Go](../vaidcord-go/README.md#voice) |
| --- | --- | --- | --- |
| Connect | `bot.voice_channel(...)` | `gateway.join_voice(...)` | `NewVoiceConnection`, then `Connect` with server info |
| Playback | `play`, `play_file` | `play` with Opus packets or `PcmSource` | `Play`, `PlayFile`, `PlayOpus` |
| Receive | `listen`, `record_wav` | `recv` returns a sender ID when known and one Opus frame | `Listen` |
| Leave | Exit the context manager | `disconnect().await` | `Close()` |
| DAVE | Native adapter with the voice extra | v1 with the voice feature | No bundled MLS backend |

**TypeScript** can test the [local PCM relay](../vaidcord-ts/mockcord.test.ts) with two WebSockets.
Bun and Go use the shared native radio worker for DAVE playback and reception.
## Hear one speaker

Install only the parts your bot uses. Python needs `vaidcord[voice]`.
Rust uses `--features voice` for calls or `--features voice-transport`
for packet encryption alone. Go's low-level voice connection and packet
crypto require `-tags voice`. The Go Radio and Bun helpers only need the
[radio worker](#play-radio-in-multiple-guilds) on PATH for DAVE.

Use a private test channel with everyone's consent. The worker joins
self-muted and receives channel traffic. Only the selected user's decoded
samples reach stdout. Each invocation listens for five seconds after
joining one guild. Silence can yield zero bytes. Gaps between packets
are not filled. The worker writes no files.

Set `DISCORD_BOT_TOKEN` privately. Choose one command after building the
worker. Omit `--live` to hear two offline notes without any credentials.

```bash
export VAIDCORD_VOICE_TARGETS='GUILD_ID:CHANNEL_ID'
export VAIDCORD_LISTEN_USER_ID='YOUR_USER_ID'
vaidcord-radio --live --listen | ffplay -nodisp -autoexit -f s16le -ar 48000 -ch_layout stereo -
(cd vaidcord-go && go run ./examples/radio --live --listen) | wc -c
(cd vaidcord-ts && bun examples/radio.ts --live --listen) | wc -c
```

For Python, keep the handler synchronous and fast. Move expensive work
to a bounded queue. Leaving the context stops the receiver.

```python
async with bot.voice_channel(guild, channel, self_mute=True, self_deaf=False) as call:
    @call.on_audio(user_id=speaker)
    def audio(frame):
        print(frame.sequence, len(frame.pcm or b""))

    await asyncio.sleep(5)
```

In Rust, use `gateway.join_listener(guild, channel, bot_id).await?` and
take the input once. Each `input.recv_from(speaker).await?` consumes the
stream until a matching frame or EOF. Wrap it in a timeout for silence.
Call `call.disconnect().await?` when finished.

Go accepts an `io.Writer` via `radio.Listen(ctx, speakerID, writer)`.
Bun supports `await listenRadio({token, targets, userId, onAudio})`.
Both deliver little-endian signed 16-bit stereo at 48 kHz. Buffer partial
samples across writes. Keep consuming data to avoid blocking the pipe.

For Gateway self-mute use `await call.set_muted(True)` in Python or
`call.set_muted(true).await?` in Rust. Go and Bun Gateway clients expose
`SetVoiceMuted(guild, channel, muted, deaf)` and
`setVoiceMuted(guild, channel, muted, deaf)`. Pass the current deaf
setting and use the Gateway that owns the call. Pause local playback
separately. The radio worker owns its own Gateway.


## Play radio in multiple guilds

One bot account can hold one voice state **per guild**. Two channels in
one guild need two separate bots. A guild can have many text listeners.
A Gateway shard does not grant an extra voice state.

Use the Rust worker for the same audio in several guilds. It owns one
Gateway session and independent voice WebSockets, DAVE sessions, UDP
sockets and RTP counters. It encodes PCM once and sends each 20 ms Opus
frame to all calls. It requests self-deafen and leaves the microphone
unmuted. No audio is recorded. Playback waits for all joins and stops
the group on a failed join or send. A slow call can delay other calls.
The worker uses a separate session from any existing bot Gateway. Avoid
running multiple voice controllers for the same bot. REST proxy settings
do not apply to the worker.

### Test on Linux or WSL

Use a current stable Rust toolchain, Go 1.26.12+ and Bun 1.4.4+. From the
repository root on Debian or Ubuntu run the following in Bash.

```bash
sudo apt-get install build-essential pkg-config libopus-dev ffmpeg
cargo build --locked --manifest-path vaidcord-rust/Cargo.toml --features voice --bin vaidcord-radio
export PATH="$PWD/vaidcord-rust/target/debug:$PATH"
bash .github/scripts/test-radio.sh
cargo run --locked --manifest-path vaidcord-rust/Cargo.toml --features voice-test --example simulate_voice_call
```

The first test checks the codec and PCM pipe from all three languages.
The second starts local voice peers with independent keys in two simulated
guilds. Neither needs a token.

### Listen in Discord

Invite the bot with View Channel, Connect and Speak. Choose ordinary voice
channels with willing listeners. Stop other voice tests. Use one pair for
a single guild or separate several pairs with commas and no spaces.

```bash
read -rsp 'Bot token: ' DISCORD_BOT_TOKEN; echo
export DISCORD_BOT_TOKEN
export VAIDCORD_VOICE_TARGETS='GUILD_ID:VOICE_CHANNEL_ID'
vaidcord-radio --live
(cd vaidcord-go && go run ./examples/radio --live)
(cd vaidcord-ts && bun examples/radio.ts --live)
```

Run one command at a time. Expect two notes, a deafened headphones icon
during playback and a disconnect. For a longer test stream a local track
you have permission to play. Use separate guilds for the two targets.

```bash
export VAIDCORD_VOICE_TARGETS='GUILD_A:CHANNEL_A,GUILD_B:CHANNEL_B'
ffmpeg -v error -i track.mp3 -t 15 -ar 48000 -ac 2 -f s16le - | vaidcord-radio --live --pcm
unset DISCORD_BOT_TOKEN
```

### Embed playback in a bot

The [Go](../vaidcord-go/examples/radio/main.go) and [Bun](../vaidcord-ts/examples/radio.ts)
helpers launch `vaidcord-radio` on PATH. Supply a trusted executable with
`Binary` or `binary`. Pass raw 48 kHz stereo signed 16-bit little-endian PCM.
Leaving out the input plays the test notes. Keep the token out of command
arguments, logs and source control.

```go
radio := vaidcord.Radio{Token: token, Targets: map[string]string{
    guildA: channelA, guildB: channelB,
}}
err := radio.Play(ctx, pcmReader)
```

```ts
import { playRadio } from "vaidcord";
await playRadio({ token, targets: { [guildA]: channelA, [guildB]: channelB }, pcm: stream });
```

In Rust use an existing Gateway and `voice::broadcast(&mut calls, &mut source).await`
with a mutable slice of joined calls. Drain the Gateway during playback,
then disconnect each call even on error.

### Show the deafened icon

Self-deafen tells Discord to stop sending incoming audio. Self-mute would
also prevent playback. A voice state update alone does not negotiate media.

| SDK | Send a playback-only state |
| --- | --- |
| Python | `async with bot.voice_channel(guild, channel, self_deaf=True) as call:` |
| Rust | `gateway.join_voice(guild, channel, bot_id, false).await?` |
| Go | `gateway.UpdateVoiceState(guild, channel, false, true)` |
| Bun | `gateway.updateVoiceState(guild, channel, { mute: false, deaf: true })` |

## First test without Discord

Run the command in the matching SDK directory. Rust needs libopus development
files (`libopus-dev` on Debian or Ubuntu). Python's check also needs FFmpeg.

```sh
# vaidcord-py
uv run --locked --extra voice python examples/check_voice_roundtrip.py

# vaidcord-go
go run -tags voice ./examples/inspect-voice-transport

# vaidcord-rust
cargo run --locked --features voice --example check_voice_roundtrip
cargo run --locked --features voice-test --example simulate_voice_call
```

The Go example checks transport packets. The Python check verifies two notes
through the preferred ciphers. The Rust offline check runs the codec, then
[local_voice](../vaidcord-rust/examples/simulate_voice_call.rs) runs two MLS participants
over local WebSockets and UDP. It verifies both frequencies, five silence
packets, an encrypted reply with RTP padding and the leave request.

## Join from Rust

Enable the `voice` feature in a source checkout. Connect with
`Intents::GUILDS | Intents::GUILD_VOICE_STATES` and read the bot ID from
READY. Use the channel ID of a normal guild voice channel.

```rust
let mut call = gateway.join_voice(guild_id, channel_id, bot_id, false).await?;
let mut track = vaidcord::voice::PcmSource::new(reader)?;
let playback = call.play(&mut track).await;
call.disconnect().await?;
let sent = playback?;
```

The last join argument controls listening. With `false` the bot joins
self-deafened. The reader supplies raw signed 16-bit little-endian stereo PCM
at 48 kHz. Strip file headers or decode compressed input first. For encoded
audio use `OpusFrameSource` with one 20 ms packet per iterator item.

The worker handles speaking state, DAVE key changes and the silence tail.
Keep draining the main Gateway during long tracks. For receiving, get
everyone's permission first, join with `true`, and call `recv().await`.

## Send and receive at the same time in Rust

Use `play_pcm(reader)` for raw samples or `play_opus(packets)` for an iterator
of encoded packets. Take the input once before starting playback. This
example counts frames in memory and stops listening when the track ends.

```rust
let mut input = call.take_input().expect("join with listening enabled");
let listener = tokio::spawn(async move {
    let mut count = 0u64;
    while let Some(frame) = input.recv_pcm().await? {
        if frame.user_id.is_some() {
            count += 1;
        }
    }
    Ok::<_, vaidcord::Error>(count)
});
let playback = call.play_pcm(reader).await;
call.disconnect().await?;
let received = listener.await??;
println!("{} sent, {received} received", playback?);
```

`recv_pcm` decodes each SSRC separately in arrival order. Use `input.recv()`
for encoded Opus. The input queue holds 50 packets. Check `input.stats()` or
`call.receive_stats()` for transport errors, unknown speakers, DAVE errors and
queue overflow. These counters cannot measure packets lost before reaching
the socket. Dropping the input leaves playback running. Rejoin after a
socket failure or a server move.

## Can a bot broadcast video?

Discord's documented bot API does not provide a way to start a camera
broadcast or Go Live stream. [Update Voice State](https://docs.discord.com/developers/events/gateway-events#update-voice-state)
accepts guild, channel, mute and deaf settings. The [voice state object](https://docs.discord.com/developers/resources/voice#voice-state-object)
reports other users' camera and Go Live status. The [STREAM permission](https://docs.discord.com/developers/topics/permissions#permissions-bitwise-permission-flags)
alone does not add a bot command. [Voice connections](https://docs.discord.com/developers/topics/voice-connections)
describes DAVE for audio and video, but encryption support alone cannot
start a broadcast.

Use [voice state events](updates.md) to show who is streaming. If Discord
publishes bot video support, check eligibility and signaling first. Then
implement the specified codec and RTP packetization, keyframes, bandwidth
feedback, DAVE video encryption and audio sync. Verify screen sharing and
camera separately with an official client before exposing a public method.

## Probe a Rust call without playback

Set the same environment variables as for playback below. From vaidcord-rust run

```sh
cargo run --locked --features voice --example check_voice_roundtrip -- --live --probe-only
```

The bot joins self-deafened, negotiates transport and DAVE, and leaves without
sending audio. UDP discovery sends up to three probes within five seconds and
ignores stale responses with a different SSRC. A socket refusal can end the
probe immediately. Gateway READY alone confirms only the control connection.

## Confirm live playback

Set `DISCORD_BOT_TOKEN`, `VAIDCORD_VOICE_GUILD_ID` and
`VAIDCORD_VOICE_CHANNEL_ID` in your shell. Never paste the token into an
issue. The bot needs View Channel, Connect and Speak. Ask a listener to
join the test channel first.

```sh
cargo run --locked --features voice --example check_voice_roundtrip -- --live
```

The Rust example plays two short notes without recording. A frame count
confirms UDP sends. Only a listener can confirm audibility. If the Gateway
fails on a network requiring a proxy, `VAIDCORD_WS_PROXY` accepts an HTTP
proxy URL without credentials for secure WebSockets. An HTTP proxy cannot
carry Discord's UDP discovery packets. If UDP fails, run on a host with
outbound UDP access. If keys time out, confirm another participant is
present. The call requires DAVE v1 and rejects a downgrade.

## Diagnose an empty Python receive window

With everyone’s consent, run this from `vaidcord-py` after setting the bot token
and voice target described above. Speak after the two notes. This check counts
frames in memory and does not save a recording.

```bash
uv run --locked --extra voice python examples/check_voice_roundtrip.py --live --receive --seconds 10
```

The default receive window is five seconds. Choose 1 to 60 with `--seconds`.
If no frames decode, the command exits unsuccessfully. Check the counters together.

- **UDP datagrams** counts everything delivered to the receiver, including control packets.
  At zero, check whether Discord shows you speaking, then check UDP connectivity.
- **Opus silence** counts silence markers skipped before PCM decoding.
  Check your selected microphone, mute state and push-to-talk key.
- **Dropped** counts processing errors. A zero here alone cannot confirm audio delivery.
