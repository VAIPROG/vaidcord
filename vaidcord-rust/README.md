![The VaidCord heroine and robot trace three API routes](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/routegen.webp)

[First run](https://github.com/VAIPROG/vaidcord/blob/main/docs/README.md) · [Examples](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-rust/examples) · [API lookup](https://github.com/VAIPROG/vaidcord/blob/main/tools/COVERAGE.md#rest-methods) · [Voice](https://github.com/VAIPROG/vaidcord/blob/main/docs/voice.md)

# VaidCord Rust

[![Stable SDK](https://img.shields.io/badge/status-stable-22863a)](https://crates.io/crates/vaidcord) [![rust](https://img.shields.io/badge/Rust-edition%202024-a34b26?logo=rust&logoColor=white)](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-rust/examples) [![CI](https://github.com/VAIPROG/vaidcord/actions/workflows/ci.yml/badge.svg)](https://github.com/VAIPROG/vaidcord/actions/workflows/ci.yml)

Build a bot with the Gateway, typed models, REST client and middleware.
Enable `voice` for playback and listening. [Test a call locally](https://github.com/VAIPROG/vaidcord/blob/main/docs/voice.md)
or [compare the four SDKs](https://github.com/VAIPROG/vaidcord/blob/main/docs/sdk.md).

## Reactions

[Run the local example](https://github.com/VAIPROG/vaidcord/blob/main/docs/reactions.md) to add and remove Unicode
and custom emoji. The guide also shows how to split normal and super
reactions before middleware runs. See the [Gateway guide](https://github.com/VAIPROG/vaidcord/blob/main/docs/updates.md) for voice, typing and message edits.

## Shared REST methods

See the [route list](https://github.com/VAIPROG/vaidcord/blob/main/tools/routes.txt) and [request examples](https://github.com/VAIPROG/vaidcord/blob/main/tools/README.md)
for scheduled events, soundboard, voice states, threads, emoji and moderation.

## Feature overview

### Bot facade

`Bot` wires gateway dispatch -> parsed models -> the dispatcher:

```rust,no_run
use vaidcord::{Bot, Intents, Message, Router};

#[tokio::main]
async fn main() -> Result<(), vaidcord::Error> {
    let mut router = Router::new();
    router.on_message(|message: &Message| {
        println!("{}: {}", message.author.username, message.content);
        Ok(())
    });

    Bot::builder()
        .token(std::env::var("DISCORD_BOT_TOKEN").unwrap())
        .intents(Intents::GUILDS | Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT)
        .router(router)
        .run()
        .await
}
```

### Gateway

- Heartbeat runs on an independent tokio task (interval from HELLO, jittered
  first beat); a missed heartbeat ACK forces a reconnect.
- RESUME support (`session_id` + `resume_gateway_url` + sequence replay) and
  automatic reconnect with exponential backoff.
- Close-code policy per the Discord docs (`classify_gateway_close_code`):
  fatal (4004/4010-4014) vs re-identify (4007/4009/1000/1001) vs resume.
- Typed `Intents` bitflags, op 3 presence updates and op 8 guild-member
  requests via the cloneable `GatewayHandle`.

### Router, middleware, dispatcher

Middleware has `(event, next)` semantics; outer middleware wraps inner
middleware and the innermost wraps the handler. Routers nest via
`Router::include`, and the standalone `Dispatcher` precomposes each route's
middleware chain at include-time so the dispatch hot path is O(1) in
allocations (UNITED.md §7):

```rust
use vaidcord::{Dispatcher, Router, command};

let mut child = Router::named("commands");
child.use_middleware(|event, bag, next| {
    // before handler
    let result = next.run(event, bag);
    // after handler
    result
});
child.on_message_filtered(|message| { println!("pong {}", message.content); Ok(()) },
                          vec![command("ping")]);

let mut root = Router::named("root");
root.include(child); // root middleware would wrap child middleware

let mut dispatcher = Dispatcher::new();
dispatcher.include(&root);
```

Filters are unchanged: multi-filter AND routing, `any = [..]` OR composition,
`command!`, `ExtractBag` extraction, `register_on_message!` and
`#[vaidcord::on_message(...)]` all keep working.

### REST client

- Per-route rate-limit buckets parsed from `X-RateLimit-*` headers, with
  sleep-and-retry on 429 (`retry_after`, route or global) and exponential
  backoff on 5xx/transport errors.
- Endpoints: messages (send/get/edit/delete + reactions), channels
  (get/modify/delete), guilds (roles/members CRUD basics, bans), interactions
  (create response, followups, edit original), webhooks (execute), threads
  (start/join/leave), and application command sync.

### Models

Typed `User`, `Channel`, `Message`, `Guild`, `Role`, `Member`, `Embed`
(with a fluent builder), `Interaction`, `Ready`. All deserializers ignore
unknown fields.

### Voice calls and transport

Use `voice-transport` for packet crypto, `voice` for DAVE calls and `proxy` for SOCKS and the native network helper.

The `voice` module mirrors `vaidcord-py/src/vaidcord/voice/` and is verified
wire-compatible (byte-for-byte known-answer tests generated from the Python
implementation):

- Voice gateway v8 websocket client: identify/resume/heartbeat with
  `seq_ack`, READY, session description, SSRC->user map from op 5/12/13, and
  the close-code policy (`classify_voice_close_code`: resume / rejoin /
  fatal). The protocol state machine (`VoiceGatewayState`) is synchronous and
  fully unit-tested.
- UDP socket with 74-byte IP discovery packets.
- RTP packet builder/parser (`_rtpsize` unencrypted prefix: 12-byte header +
  CSRCs + 4-byte extension preamble when the X bit is set).
- Transport encryption in both directions for `aead_aes256_gcm_rtpsize`,
  `aead_xchacha20_poly1305_rtpsize` and `xsalsa20_poly1305_lite_rtpsize`
  (RustCrypto). Wire format: `prefix || ciphertext || 4-byte BE nonce
  counter`; AEAD nonce = zero-padded counter; AAD = the unencrypted prefix.
- Drift-corrected 20 ms `FramePacer` (`MissedTickBehavior::Delay`),
  `speaking_payload` helpers, an `AudioSource` trait yielding opus packets,
  and a `VoiceReceiver` that decrypts inbound RTP into `(user_id, opus)`
  frames.
- DAVE opcode/close-code constants and `DaveIdentifyConfig` carrier.

Use `session.send_opus(&udp, cipher.as_ref(), &packet).await?` for one packet
or `session.play(&udp, cipher.as_ref(), &mut source).await?` to pace a whole
source and append five silence packets. Set speaking on the voice gateway
before playback and clear it afterwards. These helpers handle RTP transport.
For DAVE calls use [join_voice](https://github.com/VAIPROG/vaidcord/blob/main/docs/voice.md) with the `voice` feature. It manages the MLS session and wraps Opus before transport encryption.

Opus encode/decode is optional:

```toml
vaidcord = { version = "0.3", features = ["opus"] }  # needs system libopus
```

Without the `opus` feature the SDK is opus-passthrough: you feed pre-encoded
opus packets in and receive opus packets out.

## Examples

| Example | What it shows |
|---|---|
| `examples/preview_rest_request.rs` | REST request parts + formatting helpers |
| `examples/route_start_command.rs` | imperative router registration |
| `examples/combine_command_filters.rs` | every `#[on_message]` filter form |
| `examples/trace_middleware.rs` | middleware ordering, nesting, dispatcher |
| `examples/inspect_voice_transport.rs` | no-network voice packet seal/open + IP discovery |
| [build_message_card](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/build_message_card.rs) | Format the same message as Python and Go |
| [preview_embed](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/preview_embed.rs) | Inspect an embed as JSON |
| [replay_gateway_events](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/replay_gateway_events.rs) | Voice state, soundboard effects and partial message edits |
| [route_emoji_votes](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/route_emoji_votes.rs) | Route normal, super and removed votes offline |
| [edit_and_delete_message](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/edit_and_delete_message.rs) | Post, edit, read and delete with the [MockCord server](https://github.com/VAIPROG/vaidcord/blob/main/docs/local.md) |
| [page_reaction_voters](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/page_reaction_voters.rs) | Page through voters on the same mock |
| [inspect_stage](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/inspect_stage.rs) | Read a typed stage on the mock |
| [encode_pcm_stream](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/encode_pcm_stream.rs) | Convert short reads to 20 ms frames with `--features opus` |
| [check_voice_roundtrip](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/check_voice_roundtrip.rs) | Test two notes with `--features voice`. Live playback requires `-- --live` |
| [simulate_voice_call](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/simulate_voice_call.rs) | Run both sides of a DAVE call with `--features voice-test` |

Run `cargo run --example route_emoji_votes` or follow the [voice walkthrough](https://github.com/VAIPROG/vaidcord/blob/main/docs/voice.md).

## Development

```bash
cargo test                       # unit + doc tests
cargo test --features opus       # includes Opus encode/decode tests
cargo clippy --all-targets       # lint (warning-free)
cargo doc --open --no-deps       # API reference
```
