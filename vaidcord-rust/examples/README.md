# Rust recipes

[All SDKs](https://github.com/VAIPROG/vaidcord/blob/main/docs/examples.md) · [Mod Desk walkthrough](https://github.com/VAIPROG/vaidcord/blob/main/docs/examples.md#mod-desk) · [Bot Club commands](https://github.com/VAIPROG/vaidcord/blob/main/docs/examples.md#bot-club)

Run commands from **vaidcord-rust** in the checkout. For shared examples,
[start MockCord](https://github.com/VAIPROG/vaidcord/blob/main/docs/local.md) in another terminal. Offline examples need
no server. The [webhook recorder](https://github.com/VAIPROG/vaidcord/blob/main/docs/webhooks.md) launches its own clients.

| Source | Try this | Environment | Run |
|---|---|---|---|
| [preview_rest_request](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/preview_rest_request.rs) | Preview three REST paths without credentials | Offline | `cargo run --locked --example preview_rest_request` |
| [trace_middleware](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/trace_middleware.rs) | Follow dispatcher and nested router order | Offline | `cargo run --locked --example trace_middleware` |
| [combine_command_filters](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/combine_command_filters.rs) | Match one filter, all conditions or any condition | Offline | `cargo run --locked --example combine_command_filters` |
| [preview_embed](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/preview_embed.rs) | Inspect the serialized embed | Offline | `cargo run --locked --example preview_embed` |
| [replay_gateway_events](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/replay_gateway_events.rs) | Replay Gateway updates and partial edits | Offline | `cargo run --locked --example replay_gateway_events` |
| [edit_and_delete_message](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/edit_and_delete_message.rs) | Check a message after editing it | Shared | `cargo run --locked --example edit_and_delete_message` |
| [page_reaction_voters](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/page_reaction_voters.rs) | Page through reactions and clear votes | Shared | `cargo run --locked --example page_reaction_voters` |
| [inspect_stage](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/inspect_stage.rs) | Check stage 42 and read its privacy level | Shared | `cargo run --locked --example inspect_stage` |
| [simulate_voice_call](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/simulate_voice_call.rs) | Simulate two peers with DAVE | Offline | `cargo run --locked --example simulate_voice_call --features voice-test` |
| [meetup_rsvp](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-rust/examples/meetup_rsvp) | Share attendance between command modules | Offline | `cargo run --locked --example meetup_rsvp` |
| [build_message_card](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/build_message_card.rs) | Match the shared Markdown snapshot | Offline | `cargo run --locked --example build_message_card` |
| [confirm_a_seat](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/confirm_a_seat.rs) | Handle a click, inspect state and search | Shared | `cargo run --locked --example confirm_a_seat` |
| [host_a_party](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/host_a_party.rs) | Create a temporary room for Orbit | Shared | `cargo run --locked --example host_a_party` |
| [encode_pcm_stream](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/encode_pcm_stream.rs) | Encode short reads into Opus frames | Offline | `cargo run --locked --example encode_pcm_stream --features opus` |
| [route_emoji_votes](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/route_emoji_votes.rs) | Distinguish normal and super reactions | Offline | `cargo run --locked --example route_emoji_votes` |
| [route_start_command](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/route_start_command.rs) | Register a filtered handler | Offline | `cargo run --locked --example route_start_command` |
| [check_voice_roundtrip](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/check_voice_roundtrip.rs) | Check two tones offline before optional live playback | Offline | `cargo run --locked --example check_voice_roundtrip --features voice` |
| [inspect_voice_transport](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/inspect_voice_transport.rs) | Seal and open a voice packet | Offline | `cargo run --locked --features voice-transport --example inspect_voice_transport` |
| [verify_webhooks](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/examples/verify_webhooks.rs) | Verify webhook and invite requests | Recorder | `(cd ../vaidcord-py && uv run --extra dev python ../mockcord/tests/webhooks.py)` |
| [mod_desk](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-rust/examples/mod_desk) | Resolve reports as a moderator | Shared | `cargo run --locked --example mod_desk` |
| [bot_club](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-rust/examples/bot_club) | Test six commands across two guests | Shared | `cargo run --locked --example bot_club` |
