![The VaidCord heroine and robot trace three API routes](assets/routegen.webp)

[Guides](README.md) · [SDK cookbook](sdk.md) · [MockCord](../mockcord/README.md) · [REST lookup](../tools/COVERAGE.md#rest-methods)

# Route Gateway updates

| Event | Python decorator | Rust handler | Go route |
|---|---|---|---|
| Typing | `@router.on_typing_start()` | `on_typing` | `router.On(vaidcord.EventTypingStart)` |
| Voice state | `@router.on_voice_state_update()` | `on_voice_state` | `router.On(vaidcord.EventVoiceStateUpdate)` |
| Voice server | `@router.on_voice_server_update()` | `on_voice_server` | `router.On(vaidcord.EventVoiceServerUpdate)` |

TypeScript can [wait for a local button click](sdk.md#ask-for-confirmation).
That helper reads the MockCord log. It cannot subscribe to Discord Gateway events.

## Inspect an update offline in Rust

Run the [offline example](../vaidcord-rust/examples/gateway_updates.rs) with
`cargo run --locked --example gateway_updates` from `vaidcord-rust`. It
dispatches synthetic events through a router without opening a call.

| Handler | What the payload tells you |
| --- | --- |
| `on_voice_state` | Current channel, mute/deaf status, Go Live and camera flags. A null channel means the user left. |
| `on_voice_server` | A new voice endpoint and token. A null endpoint means wait for reassignment. Keep tokens private. |
| `on_voice_effect` | Soundboard or emoji effect in a channel the bot has joined. Sound IDs are normalized to strings. |
| `on_poll_vote_add`, `on_poll_vote_remove` | A poll vote. Pair the answer ID with the message ID to identify a choice. |
| `on_typing` | User, channel and Unix timestamp. Direct messages may omit the guild. |
| `on_message_update` | A complete message that includes author and content. |
| `on_message_patch` | A partial edit. Only apply fields Discord actually sent. |
| `on_message_delete` | One deleted message ID and its channel. |
| `on_bulk_delete` | All deleted IDs in one channel. |

For polls use `GUILD_MESSAGE_POLLS` or `DIRECT_MESSAGE_POLLS`.
Enable `GUILD_VOICE_STATES` for voice state and effect events. For typing
use `GUILD_MESSAGE_TYPING` or `DIRECT_MESSAGE_TYPING`. For message events
use `GUILD_MESSAGES` or `DIRECT_MESSAGES`. Reading message text may also
require the privileged `MESSAGE_CONTENT` intent.

## Keep cached text when only an embed changes

```rust
router.on_message_patch(|edit| {
    if let Some(text) = edit.content() {
        println!("{} now has {} characters", edit.id, text.chars().count());
    }
    if edit.changed("edited_timestamp") {
        // This key can be present with a JSON null value.
        println!("Timestamp changed for {}", edit.id);
    }
    Ok(())
});
```

An empty string is a supplied value. A missing content key leaves the old
text untouched. Register both update handlers if your cache needs complete
and partial edits. Malformed events that fail both decoders retain their
raw payload in `Event::Unknown`. Avoid logging raw events containing secrets.
