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
The Bun SDK does not implement Discord voice negotiation, Opus or DAVE.

## First test without Discord

Run the command in the matching SDK directory. Rust needs libopus development
files (`libopus-dev` on Debian or Ubuntu). Python's check also needs FFmpeg.

```sh
# vaidcord-py
uv run --locked --extra voice python examples/check_voice_roundtrip.py

# vaidcord-go
go run ./examples/inspect-voice-transport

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
