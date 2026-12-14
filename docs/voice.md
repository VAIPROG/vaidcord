![The VaidCord heroine and robot at a laptop](assets/local.webp)

[VaidCord](../README.md) · [SDK names](sdk.md) · [Local setup](local.md)

# Check a voice call

| Step | [Python](../vaidcord-py/examples/voice_check.py) | [Rust](../vaidcord-rust/examples/voice_check.rs) | [Go](../vaidcord-go/README.md#voice) |
| --- | --- | --- | --- |
| Connect | `bot.voice_channel(...)` | `gateway.join_voice(...)` | `NewVoiceConnection`, then `Connect` with server info |
| Playback | `play`, `play_file` | `play` with Opus packets or `PcmSource` | `Play`, `PlayFile`, `PlayOpus` |
| Receive | `listen`, `record_wav` | `recv` returns a sender ID when known and one Opus frame | `Listen` |
| Leave | Exit the context manager | `disconnect().await` | `Close()` |
| DAVE | Native adapter with the voice extra | v1 with the voice feature | No bundled MLS backend |

## First test without Discord

Run the command in the matching SDK directory. Rust needs libopus development
files (`libopus-dev` on Debian or Ubuntu). Python's check also needs FFmpeg.

```sh
# vaidcord-py
uv run --locked --extra voice python examples/voice_check.py

# vaidcord-go
go run ./examples/voice-transport

# vaidcord-rust
cargo run --locked --features voice --example voice_check
cargo run --locked --features voice-test --example local_voice
```

The Go example checks transport packets. The Python check verifies two notes
through the preferred ciphers. The Rust offline check runs the codec, then
[local_voice](../vaidcord-rust/examples/local_voice.rs) runs two MLS participants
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
Keep one Opus decoder per speaker. The queue holds 50 packets and drops
overflow. The current API borrows the call mutably for playback. It cannot
drain receive frames concurrently through the same handle. Rejoin after a
socket failure or a server move.

## Confirm live playback

Set `DISCORD_BOT_TOKEN`, `VAIDCORD_VOICE_GUILD_ID` and
`VAIDCORD_VOICE_CHANNEL_ID` in your shell. Never paste the token into an
issue. The bot needs View Channel, Connect and Speak. Ask a listener to
join the test channel first.

```sh
cargo run --locked --features voice --example voice_check -- --live
```

The Rust example plays two short notes without recording. A frame count
confirms UDP sends. Only a listener can confirm audibility. If the Gateway
fails on a network requiring a proxy, `VAIDCORD_WS_PROXY` accepts an HTTP
proxy URL without credentials for secure WebSockets. An HTTP proxy cannot
carry Discord's UDP discovery packets. If UDP fails, run on a host with
outbound UDP access. If keys time out, confirm another participant is
present. The call requires DAVE v1 and rejects a downgrade.
