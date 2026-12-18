![The VaidCord heroine and robot trace three API routes](assets/routegen.webp)

[Guides](README.md) · [SDK cookbook](sdk.md) · [MockCord](../mockcord/README.md) · [REST lookup](../tools/COVERAGE.md#rest-methods)

# Switch between SDKs

TypeScript uses camelCase and keeps generated calls on `client.rest`.
Python and Rust use snake_case. Go exports the same words in
PascalCase and takes a context as the first argument for network calls.

## Ask for confirmation

Give each prompt a key of 1–96 UTF-16 units. All four helpers create a green
**Confirm** button and a secondary **Cancel** button. For the key `lounge`,
route `lounge:yes` and `lounge:no`. Check the user and message ID before acting
on a click. Anyone who can see the message can press a button.

| SDK | Build the message | Click in MockCord as user 42 |
|---|---|---|
| Python | `from vaidcord import confirm` then `confirm("Join?", "lounge")` | `await api.click_button(123, int(sent["id"]), "lounge:yes", user_id=42)` |
| Rust | `MessagePayload::confirm("Join?", "lounge")?` | `mock.click_button(123, sent.id.parse()?, "lounge:yes", 42).await?` |
| Go | `prompt, err := vaidcord.Confirm("Join?", "lounge")` | `mock.ClickButton(ctx, "123", sent.ID, "lounge:yes", "42")` |
| TypeScript | `confirm("Join?", "lounge")` | `await mock.clickButton(sent, "lounge:yes", "42")` |

For custom labels and embeds, build the message directly. This Bun example waits
for user 42 to click **Reserve** in [MockCord](../mockcord/README.md#try-a-button-in-the-browser).

```ts
import { MockCord, actionRow, button } from "./vaidcord-ts/index";

const mock = new MockCord();
const sent = await mock.api.sendMessage("123", {
  embeds: [{ title: "Friday voice check", color: 0x9268ff }],
  components: [actionRow(button("Reserve", "friday:reserve", 3))],
});
const click = await mock.waitForButton(sent, {
  user: "42", customId: "friday:reserve", timeout: 60_000,
});
await mock.api.respond(click, "Seat reserved.");
```

Use a fresh prompt for each wait. Bun polls the 100 most recent local events and
returns the newest match, including one that arrived before polling began.
It does not consume the event. A second response to the same click fails.
The wait helper only works with MockCord. See complete examples for
[Bun](../vaidcord-ts/examples/confirm.ts), [Rust](../vaidcord-rust/examples/mockcord.rs)
and [Go](../vaidcord-go/examples/mockcord/main.go).

## Split a bot into feature modules

For Bun, register handlers on the same [Gateway](../vaidcord-ts/examples/gateway.ts)
from each module before calling `start()`. The router examples below use the
Python, Rust and Go dispatchers.

Try a meetup in one channel. Send `!join` twice, then `!count`. You should
see one guest. Send `!leave` and the count returns to zero. These are text
commands. All three demos below run offline from the repository root.

```sh
(cd vaidcord-py && uv run python -m examples.meetup)
(cd vaidcord-rust && cargo run --locked --example meetup)
(cd vaidcord-go && go run ./examples/modular-with-deps)
```

### Python

[Meetup](../vaidcord-py/examples/meetup) separates signups in
`attendance.py` from reporting in `summary.py`. Each module exports a
function that creates a router. Build a fresh app for every bot or test.

```python
app = Dispatcher()
app.provide("guests", GuestList())
app.add_filter(lambda event: not (event.message and event.message.author.bot))
app.include_modules(attendance.router, summary.router)
```

The dispatcher supplies the same `guests` object to both modules by name.
To add a feature, create another router factory and pass it to
`include_modules`. For example, add this handler inside `summary.router`
before returning the router.

```python
@feature.command("empty")
async def empty(message: Message, guests: GuestList) -> None:
    if guests.count(message.channel_id) == 0:
        await message.reply("No guests yet. Try !join.")
```

For an existing router instance, use `include_router`. A router can belong
to one parent. If a group contains a duplicate, an ancestor or an already
attached router, none of the group gets attached.

To use Discord, enable Message Content Intent in the Developer Portal.
Give the bot View Channel, Send Messages and Read Message History for
replies. Set `DISCORD_BOT_TOKEN` in the environment, then run
`uv run python -m examples.meetup --live` from `vaidcord-py`.
Lists live in memory per channel and disappear on restart. For multiple
workers, back `GuestList` with a shared store keyed by channel and user.

### Rust and Go

The [Rust meetup](../vaidcord-rust/examples/meetup) replays Gateway events
and prints replies. The two modules share a guest list via `Arc`.

```rust
let root = Router::named("meetup").with_routers([
    attendance::router(guests.clone()),
    summary::router(guests),
]);
```

Use `router.on_command("join", |message, args| { /* ... */ Ok(()) })`
inside a module. The second argument contains the text after the command.

The [Go example](../vaidcord-go/examples/modular-with-deps) passes the
owner ID into an admin module. Additional filters run after the command
matches. Only the configured owner can trigger this handler.

```go
router.OnCommand("admin", vaidcord.AuthorID(deps.OwnerID)).Handle(handleAdmin)
```

## Render a message without connecting

The formatting helpers below are available in Python, Rust and Go.
For Bun, pass Discord Markdown strings to `client.sendMessage` directly.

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

| Operation | Python and Rust | Go | TypeScript |
| --- | --- | --- | --- |
| Post and edit | `send_message`, `edit_message` | `SendMessage`, `EditMessage` | `sendMessage`, `editMessage` |
| Fetch one or many | `get_message`, `get_messages` | `GetMessage`, `GetMessages` | `getMessage`, `listMessages` |
| Delete one | `delete_message` | `DeleteMessage` | `deleteMessage` |
| Vote | `create_reaction` | `CreateReaction` | `rest.addReaction` |
| Read a page | `list_reactions` | `ListReactions` | `rest.listReactions` |
| Undo the bot's vote | `delete_own_reaction` | `DeleteOwnReaction` | `rest.deleteOwnReaction` |
| Remove another vote | `delete_user_reaction` | `DeleteUserReaction` | `rest.deleteUserReaction` |
| Clear one emoji or all | `clear_emoji`, `delete_all_reactions` | `ClearEmoji`, `DeleteAllReactions` | `rest.clearReaction`, `rest.clearReactions` |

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

```ts
await client.rest.updateVoiceChannelStatus(channelId, { status: "Sound check" });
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

| Action | Python and Rust | Go | TypeScript |
|---|---|---| --- |
| Look up an invite | `fetch_invite` | `FetchInvite` | `rest.fetchInvite` |
| Revoke an invite | `delete_invite` | `DeleteInvite` | `rest.deleteInvite` |
| Read a template | `get_guild_template` | `GetGuildTemplate` | `rest.getGuildTemplate` |
| Edit its name or description | `update_guild_template` | `UpdateGuildTemplate` | `rest.updateGuildTemplate` |
| Refresh its copy of the guild | `sync_guild_template` | `SyncGuildTemplate` | `rest.syncGuildTemplate` |

Pass the code exactly as returned in the `code` field. Each client handles
URL escaping. The mock stores invites and templates across state exports.
It does not simulate invite redemption, expiration or target-user jobs.

## Search messages and threads

Find messages from either of two users in a channel. These examples
use the same filters. Use guild 999 and channel 124 on MockCord,
or IDs the bot can access when connected to Discord.

```python
page = await api.search_guild_messages(
    999, author_id=[2, 42], channel_id=[124], content="join", limit=10,
)
```

```rust
use vaidcord::resources::SearchGuildMessagesQuery;

let page = api.search_guild_messages(999, &SearchGuildMessagesQuery {
    author_id: Some(vec![2, 42]),
    channel_id: Some(vec![124]),
    content: Some("join".into()),
    limit: Some(10),
    ..Default::default()
}).await?;
```

```go
page, err := api.SearchGuildMessages(ctx, "999", vaidcord.SearchGuildMessagesQuery{
    AuthorID:  vaidcord.QueryParam([]string{"2", "42"}),
    ChannelID: vaidcord.QueryParam([]string{"124"}),
    Content:   vaidcord.QueryParam("join"),
    Limit:     vaidcord.QueryParam(uint64(10)),
})
```

```ts
const page = await api.searchGuildMessages("999", {
  author_id: ["2", "42"], channel_id: ["124"], content: "join", limit: 10,
});
```

Discord may respond with HTTP 202 while indexing. Check for `retry_after`
before reading `messages`. Each result is a group of messages. Use `hit`
to distinguish a match from nearby context. Page with `offset` and
`limit` (1–25). Empty lists omit the filter.

Search a channel's threads with `search_threads`, `SearchThreads` or
`searchThreads`. The query accepts a name, tag IDs and an archived flag.
Thread search and the following additional generated helpers use the
Discord preview contract and have no local server equivalent.

| Python and Rust | Go | TypeScript |
|---|---| --- |
| `count_guild_scheduled_event_users` | `CountGuildScheduledEventUsers` | `rest.countGuildScheduledEventUsers` |
| `get_current_user_application_entitlements` | `GetCurrentUserApplicationEntitlements` | `rest.getCurrentUserApplicationEntitlements` |
| `get_public_keys` | `GetPublicKeys` | `rest.getPublicKeys` |

Check Discord's authorization requirements for the target application.
The generated clients serialize these requests without granting access.

### Wait for indexing and stream matches

Use the single-page methods above to inspect the initial response.
For automatic retries, choose a **Ready** method from the table.
Each page allows three retries and ten seconds of combined index delay.
That budget excludes HTTP request time and transport retries. The helper
stops if the next delay exceeds the remaining budget. Ordinary HTTP errors
still follow each client's transport policy.

| SDK | Message page | Thread page | Matching messages |
|---|---|---|---|
| Python | `search_guild_messages_ready` | `search_threads_ready` | `iter_search_hits` |
| Rust | `search_guild_messages_ready` | `search_threads_ready` | `iter_search_hits` |
| Go | `SearchGuildMessagesReady` | `SearchThreadsReady` | `IterSearchHits` |
| TypeScript | `searchGuildMessagesReady` | `searchThreadsReady` | `iterSearchHits` |

The iterators skip surrounding context and duplicate IDs. Here the limit
means the total number of unique hits, default 100. Requests fetch up to
25 groups at a time and stop before the offset exceeds 9975. Breaking the
loop prevents the next page request. A changing index can shift results
between pages.

```python
async for hit in api.iter_search_hits(999, content="join", limit=50):
    print(hit["id"], hit["content"])
```

```rust
use futures_util::{pin_mut, TryStreamExt};
use vaidcord::resources::SearchGuildMessagesQuery;

let hits = api.iter_search_hits(999, SearchGuildMessagesQuery {
    content: Some("join".into()),
    limit: Some(50),
    ..Default::default()
});
pin_mut!(hits);
while let Some(hit) = hits.try_next().await? {
    println!("{}", hit["content"]);
}
```

```go
for hit, err := range api.IterSearchHits(ctx, "999", vaidcord.SearchGuildMessagesQuery{
    Content: vaidcord.QueryParam("join"),
    Limit:   vaidcord.QueryParam(uint64(50)),
}) {
    if err != nil {
        return err
    }
    fmt.Println(hit["content"])
}
```

```ts
for await (const hit of api.iterSearchHits("999", { content: "join", limit: 50 })) {
  console.log(hit.id, hit.content);
}
```

[Reproduce a pending index in MockCord](../mockcord/README.md#test-a-pending-index).
