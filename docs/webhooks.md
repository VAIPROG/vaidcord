![VaidCord local development](assets/local.webp)

# Choose events, post updates and manage invites

## Which events does my bot need?

For a server command such as `!ping`, subscribe to guilds, guild messages and
message content. All four examples produce **33281**. You can still pass that
number directly. Repeating a flag has no effect.

| SDK | Choose flags | Same preset |
|---|---|---|
| Python | `Intents.select(Intents.GUILDS, Intents.GUILD_MESSAGES, Intents.MESSAGE_CONTENT)` | `Intents.text_commands()` |
| Rust | `Intents::select([Intents::GUILDS, Intents::GUILD_MESSAGES, Intents::MESSAGE_CONTENT])` | `Intents::text_commands()` |
| Go | `vaidcord.SelectIntents(vaidcord.IntentGuilds, vaidcord.IntentGuildMessages, vaidcord.IntentMessageContent)` | `vaidcord.IntentsTextCommands` |
| TypeScript | `client.gateway({ intents: ["guilds", "guildMessages", "messageContent"] })` | `client.gateway({ intents: Intents.textCommands() })` |

Pass the mask to Python's `Bot(token=token, intents=mask)`, the Rust builder's
`.intents(mask)` or the Go configuration's `Intents` field.

Enable **Message Content Intent** in Developer Portal → Bot → Privileged Gateway
Intents before using this preset in Discord. Guild members and presences also
need explicit approval or activation. A slash command can usually skip message
content. Intents control event delivery. Server roles and channel permissions
control actions such as sending messages.

### Keep two Python handlers from updating the same channel at once

```python
from vaidcord import ConcurrencyLimit

router.add_middleware(ConcurrencyLimit(key=lambda event: event.data["channel_id"]))
```

Use this on a router for events that carry a channel ID. Calls for other channels
can proceed while one waits. Use `ConcurrencyLimit(4)` to share four slots across
all handlers using this instance. Each process has its own slots.

## Post once and edit in place

Use an existing REST client. Store the webhook token as a secret. Sending a
string disables mention parsing and waits for the message ID by default.
Supply a message payload to customize mentions, embeds or components.
Omit the thread call to post directly in the webhook's channel.

**Python**

```python
hook = api.webhook(hook_id, token).thread(thread_id)
sent = await hook.send("Building…")
await hook.edit(int(sent["id"]), "Build passed")
```

**Rust**

```rust
let hook = api.webhook(hook_id, &token)?.thread(thread_id);
let sent = hook.send("Building…").await?;
let id = sent["id"].as_str().ok_or("missing message ID")?.parse::<u64>()?;
hook.edit(id, "Build passed").await?;
```

**Go**

```go
hook := api.Webhook(hookID, token).Thread(threadID)
sent, err := hook.Send(ctx, "Building…")
if err != nil { return err }
_, err = hook.Edit(ctx, sent.ID, "Build passed")
return err
```

**TypeScript**

```ts
const hook = api.webhook(hookId, token).thread(threadId);
const sent = await hook.send("Building…");
await hook.edit(sent.id, "Build passed");
```

Use the **application ID and interaction token** for `original()`,
`edit_original()` and `delete_original()`. These refer to the first interaction
response. For follow-ups use the returned message ID. Deleting the webhook
itself invalidates its token. To delete just one post use `delete_message`.

The [method table](../tools/COVERAGE.md#rest-methods) also lists tokenless
administration, GitHub event delivery and Slack-compatible payloads.
The local examples exercise independent routes against synthetic IDs.
They include deletes and must stay pointed at the test recorder.

## Replace an invite's allowed users

| SDK | Read | Replace |
|---|---|---|
| Python | `await api.get_invite_target_users(code)` | `await api.update_invite_target_users(code, ids)` |
| Rust | `api.get_invite_target_users(code).await?` | `api.update_invite_target_users(code, &ids).await?` |
| Go | `api.GetInviteTargetUsers(ctx, code)` | `api.UpdateInviteTargetUsers(ctx, code, ids)` |
| TypeScript | `await api.getInviteTargetUsers(code)` | `await api.updateInviteTargetUsers(code, ids)` |

Pass the complete list. Use strings in Go and TypeScript to preserve large IDs.
The SDK reads the `user_id` CSV and uploads a multipart `target_users_file`.
The inviter or a member with Manage Server can replace the list. View Audit Log
also permits reading it. Check the invite target users job status before relying
on a bulk update.

## Run all four examples locally

Stop any service listening on port 18081. With Go, Rust and Bun 1.4.4+ installed,
run the following from the repository root.

```sh
cd vaidcord-py
uv run --extra dev python ../mockcord/tests/webhooks.py
```

The recorder checks [Python](../vaidcord-py/examples/verify_webhooks.py),
[Rust](../vaidcord-rust/examples/verify_webhooks.rs),
[Go](../vaidcord-go/examples/verify-webhooks/main.go) and
[TypeScript](../vaidcord-ts/examples/verify_webhooks.ts) without contacting Discord.
