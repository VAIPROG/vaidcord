# Rust examples

From vaidcord-rust run `cargo run --locked --example party_room` with
[MockCord running](../../docs/local.md). Substitute another example name below.

| Topic | Examples |
|---|---|
| Shared MockCord | party_room, mockcord, local_messages, local_reactions, local_stage |
| Dispatch and modules | basic, router, decorator_router, reaction_router, meetup, bot_middleware, gateway_updates |
| Payloads | embed_preview, message_card |
| [Audio](../../docs/voice.md) | voice_transport, pcm_stream (--features opus), local_voice (--features voice-test), voice_check (--features voice) |
| [Recorder](../../docs/webhooks.md) | webhooks |

Use voice_check offline first. Only pass `-- --live` when ready to join a real call.
The support directory contains shared helpers. [Compare all SDKs](../../docs/examples.md).
