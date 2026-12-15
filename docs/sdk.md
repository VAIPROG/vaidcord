![The VaidCord heroine and robot trace three API routes](assets/routegen.webp)

[VaidCord](../README.md) · [Local setup](local.md) · [Voice](voice.md) · [REST models](../tools/RESOURCES.md)

# Switch between SDKs

Python and Rust use snake_case. Go exports the same words in
PascalCase and takes a context as the first argument for network calls.

## Render a message without connecting

From the repository root, choose a command. Each prints
[the same five lines](../tools/message-card.txt). CI compares all three outputs.

| SDK | Run | Import |
| --- | --- | --- |
| [Python](../vaidcord-py/examples/message_card.py) | `cd vaidcord-py && uv run --locked python examples/message_card.py` | `from vaidcord import Formatter as fmt` |
| [Rust](../vaidcord-rust/examples/message_card.rs) | `cd vaidcord-rust && cargo run --locked --example message_card` | `use vaidcord as fmt;` |
| [Go](../vaidcord-go/examples/message-card/main.go) | `cd vaidcord-go && go run ./examples/message-card` | `import fmtvc "github.com/VAIPROG/vaidcord/vaidcord-go"` |

| Task | Python and Rust | Go |
| --- | --- | --- |
| Emphasis | `bold`, `italic`, `underline`, `strikethrough` | `Bold`, `Italic`, `Underline`, `Strikethrough` |
| Hidden text and block quotes | `spoiler`, `quote` | `Spoiler`, `Quote` |
| Code | `inline_code`, `code_block` | `InlineCode`, `CodeBlock` |
| Mentions | `mention_user`, `mention_role`, `mention_channel` | `MentionUser`, `MentionRole`, `MentionChannel` |
| Creation time from a numeric ID | `snowflake_time_ms` | `SnowflakeTimeMS` |
| Relative Discord timestamp | `relative_time` | `RelativeTime` |
| Jump to a message | `message_link` | `MessageLink` |

Divide the snowflake time by 1,000 using integer division before passing
it to relative time. Use decimal strings for message links in Rust and Go.
Pass `@me` as the guild for DMs. The link grants no extra access.

## Manage messages and reactions

Use Python's `APIClient`, Rust's `Client` or Go's `Client`. Python's older
`fetch_message`, `list_messages`, `add_reaction` and `clear_reaction` still work.
Go keeps `GetChannelMessages`. Python takes the history limit by keyword.

| Operation | Python and Rust | Go |
| --- | --- | --- |
| Post and edit | `send_message`, `edit_message` | `SendMessage`, `EditMessage` |
| Fetch one or many | `get_message`, `get_messages` | `GetMessage`, `GetMessages` |
| Delete one | `delete_message` | `DeleteMessage` |
| Vote | `create_reaction` | `CreateReaction` |
| Read a page | `list_reactions` | `ListReactions` |
| Undo the bot's vote | `delete_own_reaction` | `DeleteOwnReaction` |
| Remove another vote | `delete_user_reaction` | `DeleteUserReaction` |
| Clear one emoji or all | `clear_emoji`, `delete_all_reactions` | `ClearEmoji`, `DeleteAllReactions` |

For super reactions, pass `type=1` in Python, `ReactionQuery { super_only: true,
..Default::default() }` in Rust, or `ReactionQuery{SuperOnly: true}` in Go.
Each page has at most 100 people. Start a separate cursor for each type.
Removing other people's votes requires Manage Messages.

Try [Python's simulated vote](../vaidcord-py/examples/local_reactions.py)
or [Rust's reaction router](reactions.md). The [generator](../tools/README.md)
maintains the shared REST routes. Language-specific event filters, voice
backends and convenience methods can still differ.

## Find a method by Discord endpoint

Search [API coverage](../tools/COVERAGE.md) by path, for example
`/channels/{channel_id}/voice-status`. The client can set a channel status
without joining a call. Check the bot's permissions before updating it.

```python
await api.update_voice_channel_status(channel_id, {"status": "Sound check"})
```

```rust
client.update_voice_channel_status(channel_id, &serde_json::json!({"status": "Sound check"})).await?;
```

```go
err := client.UpdateVoiceChannelStatus(ctx, channelID, map[string]any{"status": "Sound check"})
```

Pass a JSON null for `status` to clear it. Some lobby and application
operations require additional access from Discord.

## Try invites and guild templates locally

Run these commands in separate terminals from the repository root.
The Python mock listens on loopback. The Rust example uses a dummy token.

```sh
cd vaidcord-py
uv run python examples/local_stage.py --serve
```

```sh
cd vaidcord-rust
cargo run --locked --example local_invites
```

The [example](../vaidcord-rust/examples/local_invites.rs) creates an invite
for channel 123, requests the member count and revokes the invite. Expect
`Members: 2` on a fresh mock. It then creates a template for guild 999,
edits the description, syncs the guild snapshot and deletes the template.

| Action | Python and Rust | Go |
|---|---|---|
| Look up an invite | `fetch_invite` | `FetchInvite` |
| Revoke an invite | `delete_invite` | `DeleteInvite` |
| Read a template | `get_guild_template` | `GetGuildTemplate` |
| Edit its name or description | `update_guild_template` | `UpdateGuildTemplate` |
| Refresh its copy of the guild | `sync_guild_template` | `SyncGuildTemplate` |

Pass the code exactly as returned in the `code` field. Each client handles
URL escaping. The mock stores invites and templates across state exports.
It does not simulate invite redemption, expiration or target-user jobs.
