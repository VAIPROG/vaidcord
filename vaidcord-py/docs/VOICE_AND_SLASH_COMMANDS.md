![The VaidCord heroine and robot at a laptop](../../docs/assets/local.webp)

[VaidCord](../../README.md) · [Local setup](../../docs/local.md) · [Rust reactions](../../docs/reactions.md) · [REST models](../../tools/RESOURCES.md)

# Voice and slash commands

## Play a sound

Install `vaidcord[voice]`, FFmpeg and libopus. Give the bot View Channel,
Connect and Speak in the target voice channel. If you set your own intents,
include `GatewayIntent.GUILD_VOICE_STATES`.

After the bot receives READY, play a file and leave in one call.

```python
frames = await bot.play_sound(guild_id, channel_id, "chime.wav")
```

To stay connected between tracks, use a context manager.

```python
async with bot.voice_channel(guild_id, channel_id) as call:
    frames = await call.play_files("intro.wav", "episode.mp3")
```

Both helpers leave the channel if playback fails. They refuse to replace an
existing call. Use `bot.voice.get(guild_id)` to find that call, or
`await bot.leave_voice_channel(guild_id)` to end it. Frame counts exclude
the five silence packets that follow each track.

## Check audio locally

Run this from `vaidcord-py` with FFmpeg and libopus installed.

```bash
uv run --locked --extra voice python examples/check_voice_roundtrip.py
```

The default run stays offline even if a bot token is present. It creates
a quiet 0.8-second WAV, encodes 40 Opus frames and passes them through
AES-GCM and XChaCha20-Poly1305 with temporary keys. The decoder checks
for two rising notes near 523 Hz and 659 Hz. Expect two lines ending in
`both notes verified`. The DAVE version printed here comes from the
installed library. No remote participant has exchanged keys yet.

For the local two-participant protocol test, run
`uv run --locked --extra dev --extra voice pytest -q tests/test_voice_call.py`.
It uses loopback WebSocket and UDP connections.

## Check a live call

Use a dedicated bot in a private test guild. Stop any other copy of that
bot first. Give it View Channel, Connect and Speak in one ordinary voice
channel. Have a listener join with headphones at a comfortable volume.

Set these environment variables in the process running the check.

| Variable | Value |
| --- | --- |
| `DISCORD_BOT_TOKEN` | Test bot token from a secret store. Keep it out of shell history and logs. |
| `VAIDCORD_VOICE_GUILD_ID` | Server ID copied with Discord Developer Mode enabled |
| `VAIDCORD_VOICE_CHANNEL_ID` | Voice channel ID in that server |

Only the following command contacts Discord.

```bash
uv run --locked --extra voice python examples/check_voice_roundtrip.py --live
```

The script repeats the offline check first. It disables command sync, requests
only guild and voice state events, and checks the channel type and guild
before joining self-deafened. Stage channels need a separate speaker flow.
The script attempts one playback and leaves. The live phase has a 90-second
timeout, with up to 30 seconds for READY.

| Last observation | What to check |
| --- | --- |
| No gateway READY | Check the bot token and gateway connectivity. |
| READY but no join | Verify both IDs, channel type, permissions and outbound UDP access. |
| Joined but no frame count | Save the transport mode, negotiated DAVE version and exception name. Never share keys or tokens. |
| 40 frames sent but no sound | Check server mute, listener output and per-user volume. Repeat once with another listener. |

Record a pass only when a listener hears both notes in order and sees the
bot leave. A frame count confirms local sends. This test does not record
participants or verify inbound audio.

### Verify inbound audio without saving a recording

Use a private channel where everyone has agreed to the check. Run this
instead of the playback-only command.

```bash
uv run --locked --extra voice python examples/check_voice_roundtrip.py --live --receive
```

The bot joins with self-deafen off. After the chime, make a short sound
when the terminal says `Listening`. The receiver counts decoded PCM frames
for five seconds and reports dropped packets. It keeps no recording,
transcript or speaker list. A positive count confirms decoding. It cannot
tell you whether the sound was intelligible. If the count is zero, check
the speaker's microphone, voice activation and mute state.

### Save a short WAV for playback

Use a private channel and get consent from everyone present. Enable
Developer Mode in Discord and copy your own **user ID** from your profile.
The channel ID and bot ID will not select your microphone.

```bash
read -rp "Discord user ID: " SPEAKER
uv run --no-sync python -u examples/check_voice_roundtrip.py --live \
  --record "$HOME/vaidcord-recordings" --speaker "$SPEAKER" --seconds 10
```

Wait for the chime and the recording prompt, then speak. The program
prints the path to each WAV on the machine running the bot. Use
`ffplay -nodisp -autoexit /path/to/file.wav` on a computer with audio
output. If the bot runs on a remote host, copy the file to your computer
first with `scp`.

Repeat `--speaker USER_ID` for each consenting speaker. Each run creates a
new private subdirectory. Unselected and unidentified speakers are skipped.
The CLI accepts 1 to 60 seconds. It writes separate 48 kHz stereo WAV files
with 16-bit samples. Pauses without received frames are omitted, so tracks
can be shorter than the capture window and are not time-aligned. Keep these
files private and delete them when the check is finished.

### Read the receiver counters

`Decoded` counts frames delivered to the PCM callback. `Dropped` counts
packets rejected by the receiver. Neither number measures network loss.
The check reports nonzero counters without printing audio or sender IDs.

| Counter | Meaning |
| --- | --- |
| `RTP padding` | Authenticated packets with the RTP padding bit. The receiver removes the trailing padding before DAVE. |
| `padding-only` | A subset of padded packets with no media. These do not count as drops. |
| `dave_unencrypted` | DAVE rejected a frame without end-to-end protection. The receiver discards it and keeps listening. |
| `dave_crypto` | Another DAVE decryption failure. |
| `dave_payload` | A DAVE payload or speaker mapping was unavailable or invalid. |
| `transport` | Transport authentication or decrypted RTP framing failed. |
| `unexpected` | An unexpected receive or sink error. Check the exception log. |

When troubleshooting, compare the counters with a listener's report of the
two notes. Decoding incoming audio cannot confirm outbound playback.

### When the bot appears in the channel but stays silent

Discord uses HTTPS for REST and WSS for the two gateways. Voice discovery
and media use a separate UDP socket. A bot can appear in the participant
list before the first UDP reply arrives.

If your network requires a trusted HTTP proxy, set `HTTPS_PROXY` for REST,
`WSS_PROXY` for WebSockets and `VAIDCORD_TRUST_ENV=1` for the example.
In your own code, pass `trust_env=True` to `Bot`. This enables aiohttp's
environment and netrc settings. The default is off.

These proxy settings do not carry UDP. If discovery reports
`ConnectionRefusedError`, check whether the host permits outbound UDP and
replies from the voice endpoint. Compare with the same command on a machine
with direct UDP access. Changing audio codecs cannot fix discovery.

## Voice transport

- voice join coordination (`VOICE_STATE_UPDATE` + `VOICE_SERVER_UPDATE`)
- voice websocket identify/resume, plus a persistent reader task with an
  automatic reconnect policy driven by close codes
  (`classify_voice_close_code`: resume / rejoin / fatal)
- voice server failover: a mid-session `VOICE_SERVER_UPDATE` migrates the
  live connection to the new endpoint automatically
- UDP IP discovery and protocol selection
- transport encryption for **all** Discord `_rtpsize` modes, both directions
  (`aead_aes256_gcm_rtpsize`, `aead_xchacha20_poly1305_rtpsize`,
  `xsalsa20_poly1305_lite_rtpsize`) via `vaidcord.voice.crypto`
- a bundled ctypes binding to **libopus** (`vaidcord.voice.opus`) — no
  third-party Opus wrapper needed for encode *or* decode
- **playback**: `connection.play(source)` with `AudioPlayer`
  (drift-corrected 20 ms pacing, pause/resume/stop, after-callbacks) and
  audio sources: `FFmpegPCMAudio` (any file/URL/pipe), `FFmpegOpusAudio`
  (zero re-encode Ogg/Opus demux), `PCMAudio`, `OpusFrameSource`,
  `PCMVolumeTransformer`, `SilenceSource`
- **receive/listen**: `connection.listen(sink)` decrypts inbound RTP,
  decodes Opus per speaker, and demultiplexes by SSRC→user mapping fed by
  speaking events; sinks include `WaveSink` (per-user .wav files),
  `BufferSink`, `CallbackSink`, or your own `AudioSink`
- speaking state control and `on_speaking` callbacks
- dependency diagnostics for audio/encryption backends
- DAVE/E2EE controller integration with pluggable crypto backend hooks
  (frames are DAVE-decrypted on receive when a backend is active)

Voice gateway version:

- VaidCord uses Voice Gateway **v8** (`?v=8`) and sends `seq_ack` in heartbeats/resume payloads.

Main types:

- `VoiceManager` (tracks live connections; `get()`, `disconnect()`)
- `VoiceConnection` (`play`, `listen`, `pause`, `stop`, `disconnect`, `latency`)
- `AudioPlayer`, `AudioSource`, `AudioSink`, `VoiceReceiver`, `VoiceFrame`
- `VoiceUDPClient`, `VoiceGatewayConfig`, `AudioBackendStatus`
- `DaveProtocolController`, `DaveCryptoBackend`

### Play a file and record selected speakers

```python
async with bot.voice_channel(GUILD_ID, CHANNEL_ID, self_deaf=False) as call:
    await call.play_file("chime.wav")
    paths = await call.record_wav("~/vaidcord-recordings", user_ids=[SPEAKER_ID], seconds=10)
```

The helper returns a list of paths, or an empty list if no selected speaker
sent decodable audio. It stops its own listener even if the task is cancelled.

## Voice connection flow

Typical flow:

1. `await bot.join_voice_channel(...)`
2. Wait for voice state/server events
3. Voice WS identify
4. Receive `READY`
5. UDP connect + IP discovery
6. `Select Protocol`
7. Receive session description
8. Start sending frames (`stream_audio` / `play_file`)

## Audio streaming and file playback

`VoiceConnection` has high-level helpers:

- `start_speaking()`
- `stop_speaking()`
- `send_audio_frame(payload: bytes, ...)`
- `stream_audio(frames: AsyncIterator[bytes], ...)`
- `play_file(path: str, ...)`
- `send_silence_frames(...)`

`play_file(...)` decodes common file formats through `ffmpeg`, encodes PCM into Opus frames with libopus, sends encrypted RTP packets, and returns the number of Opus frames sent. If a file produces zero frames, it raises an explicit audio backend error.

For real playback install voice extras:

```bash
uv add "vaidcord[voice]"
```

This enables:

- Opus encoding pipeline (`ffmpeg` PCM decode -> Opus frames)
- transport encryption (`aead_xchacha20_poly1305_rtpsize` / `aead_aes256_gcm_rtpsize`)

Important:

- `ffmpeg` must be available in `PATH`
- voice extras require `PyNaCl`, `cryptography`, and `opuslib`

Before joining voice you can check the local stack:

```python
from vaidcord.voice import check_voice_dependencies

status = check_voice_dependencies()
status.raise_for_playback()
print(status)
```

For lower-level streaming examples, see [stream_voice_audio.py](../examples/stream_voice_audio.py).
When you manage a connection yourself, use `await connection.disconnect()` to
leave the channel and close the transports.

## Slash commands: how they work

VaidCord provides decorator-based registration:

- `@bot.slash_command(...)`
- `@bot.user_command(...)`
- `@bot.message_command(...)`

Handlers for slash commands receive `CommandContext` with helpers:

- `ctx.options`
- `ctx.option_str/int/float/bool(...)`
- `ctx.require_str/int/float/bool(...)`

Example:

```python
@bot.slash_command(
    name="echo",
    description="Echo text back",
    options=[{"name": "text", "description": "Message", "type": 3, "required": True}],
)
async def echo(ctx) -> None:
    text = ctx.require_str("text")
    await bot.create_interaction_response(
        int(ctx["id"]),
        ctx["token"],
        type=4,
        data={"content": text},
    )
```

See runnable example:

- [examples/register_guild_commands.py](../examples/register_guild_commands.py)

## Slash commands vs `on_message`

`on_message`:

- reacts to plain text messages
- depends on gateway message events and intents
- command parsing is your responsibility (or message filters)

Slash commands:

- are explicit Discord application commands
- appear in Discord UI command picker
- arguments arrive as structured options
- better UX and clearer permissions/discovery

Use `on_message` for free-form chat flows.
Use slash commands for stable, discoverable command interfaces.

## `command_dev_guild_id` (dev guild sync)

`BotConfig.command_dev_guild_id` lets you sync otherwise-global commands into one guild for fast iteration:

- faster propagation than global command rollout
- safer for staging/testing
- avoids noisy global updates while developing

Example:

```python
bot = Bot(config=BotConfig(token="...", command_dev_guild_id=123456789012345678))
```

When set, commands without explicit `guild_id` are synced to that guild during command sync.

Related sync controls in `BotConfig`:

- `command_sync_mode="replace"` (default): overwrite list in target scope
- `command_sync_mode="merge"`: keep existing commands and upsert only VaidCord-registered ones
- `command_sync_guild_ids=(...)`: explicit guild scopes that should be synced (and cleaned in replace mode)

The decorators also expose modern Discord command fields:

- `name_localizations`
- `description_localizations`
- `integration_types`
- `contexts`
- `nsfw`

User and message commands intentionally do not send a `description` field.

## Components V2

VaidCord includes native builders for Discord Components V2:

```python
from vaidcord import (
    ButtonStyle,
    action_row,
    button,
    components_v2_message,
    text_display,
)

payload = components_v2_message(
    [
        text_display("# Playback ready"),
        action_row([button(style=ButtonStyle.PRIMARY, custom_id="play", label="Play")]),
    ]
)
await bot.send_message(channel_id=123, components=payload["components"], flags=payload["flags"])
```

Available builders cover message layout/content components (`container`, `section`, `separator`, `thumbnail`, `media_gallery`, `file_component`) and modal/input components (`label`, `text_input`, `select_menu`, `checkbox`).

## Recommended production strategy

1. Develop with `command_dev_guild_id`
2. Validate command behavior in dev guild
3. Move stable commands to global scope (or explicit guild scopes)
4. Keep voice playback logic separated from command handlers (service layer)

## What the local tests cover

[The call test](../tests/test_voice_call.py) starts a voice WebSocket and
a UDP peer on localhost. Two DAVE participants exchange audio in both
directions. It tests AES-GCM and XChaCha20-Poly1305 separately. Discord
permissions, server routing and the listener's audio device require a live check.
See [DAVE](DAVE.md) for key negotiation and custom backends.
