![The VaidCord heroine and robot trace three API routes](assets/routegen.webp)

[Guides](README.md) · [SDK cookbook](sdk.md) · [MockCord](../mockcord/README.md) · [REST lookup](../tools/COVERAGE.md#rest-methods)

# Route Gateway updates

## Try a reconnect

Start [MockCord](README.md#send-a-message-and-click-a-button), then run
`bun vaidcord-ts/examples/mock_gateway_ping.ts` in a second terminal. Send `!ping` to
#general, click **Drop Gateway** in the inspector and send it again once
the terminal reports a resumed session. Both messages should get a reply.

| Event | Python decorator | Rust handler | Go route | TypeScript |
|---|---|---|---|---|
| Session resumed | `@router.on_resumed()` | `on_resumed` | `router.OnResumed()` | `gateway.on("RESUMED", handler)` |
| Gateway limit | `@router.on_rate_limited()` | `on_rate_limited` | `router.OnRateLimited()` | `gateway.on("RATE_LIMITED", handler)` |
| Typing | `@router.on_typing_start()` | `on_typing` | `router.On(vaidcord.EventTypingStart)` | `gateway.on("TYPING_START", handler)` |
| Voice state | `@router.on_voice_state_update()` | `on_voice_state` | `router.On(vaidcord.EventVoiceStateUpdate)` | `gateway.on("VOICE_STATE_UPDATE", handler)` |
| Voice server | `@router.on_voice_server_update()` | `on_voice_server` | `router.On(vaidcord.EventVoiceServerUpdate)` | `gateway.on("VOICE_SERVER_UPDATE", handler)` |

`RESUMED` can carry an empty object. Keep the session ID from READY.
`RATE_LIMITED` reports a Gateway command limit. Wait `retry_after` seconds
before trying that opcode again. For opcode 8, match `meta.guild_id` and the
optional `meta.nonce` to your request. REST 429 responses use the HTTP client.

## Connect from TypeScript

```ts
import { Client } from "./vaidcord-ts/index";
const client = new Client("MOCK");
const gateway = client.gateway({ intents: ["guilds", "guildMessages", "messageContent"] });
gateway.on("MESSAGE_CREATE", async message => {
  if (!message.channel_id || message.author?.bot || message.content !== "!ping") return;
  await client.sendMessage(message.channel_id, "Pong!");
});
await gateway.start();
```

For Discord use `new Client("PROD", process.env.DISCORD_BOT_TOKEN)` on the server.
Enable Message Content in the Developer Portal for this example.
The mask requests Guilds, Guild Messages and Message Content. Requesting all
members also requires the Guild Members intent. Handle errors with the
`onError` option and stop with `gateway.stop()` or an AbortSignal.

Each Bun Gateway runs one JSON WebSocket. It handles Hello, Identify,
heartbeats, ACKs, reconnect requests, invalid sessions and resume.
Use `shard: [index, total]` for one shard or `await client.shards(...)` for a group.
Compression, ETF and Discord voice
are outside this implementation. Async callbacks can overlap.

[Dispatch inventory](../tools/COVERAGE.md#gateway) counts named events.
Payloads expose selected fields. Preserve partial updates and check optional
values before using them.

## Inspect an update offline in Rust

Run the [offline example](../vaidcord-rust/examples/replay_gateway_events.rs) with
`cargo run --locked --example replay_gateway_events` from `vaidcord-rust`. It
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

## Run a modular bot on Bun

Start MockCord, run `bun vaidcord-ts/examples/shard_cafe/main.ts` and type
`!order cocoa` in #general. [The menu module](../vaidcord-ts/examples/shard_cafe/menu.ts)
handles commands. [The launcher](../vaidcord-ts/examples/shard_cafe/main.ts)
connects it to every shard.

```ts
import { Client, Router, messageGuard } from "vaidcord";

const api = new Client("MOCK");
const help = new Router()
  .use(messageGuard({ channels: ["123"] }))
  .command("!help", message => api.sendMessage(message.channel_id!, "Try !menu"));
const group = await api.shards({
  intents: ["guilds", "guildMessages", "messageContent"],
  routers: [help],
});
process.once("SIGINT", () => group.stop());
await group.start();
```

Commands match the first word exactly and skip bots. The second argument
contains the remaining text. Router middleware wraps the module once per
message. For a single Gateway, call `gateway.include(help)` or keep the
cleanup function returned by `help.mount(gateway)`.

Use one group per token in one process. The client reads `/gateway/bot`
and uses the recommended shard count unless you pass `count`. It refuses
to start if the available session budget is too small. Each IDENTIFY uses
one start and waits five seconds after the previous start in the same
`shard_id % max_concurrency` bucket. RESUME uses no starts. The queue
applies the advertised reset once. Recreate the group for fresh limits
after exhaustion. A fatal close stops the whole group. Separate processes
need an external coordinator. MockCord advertises a single shard.
