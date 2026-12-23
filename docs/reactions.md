![The VaidCord heroine and robot at a laptop](assets/local.webp)

[Guides](README.md) · [SDK cookbook](sdk.md) · [MockCord](../mockcord/README.md) · [REST lookup](../tools/COVERAGE.md#rest-methods)

# Add and handle reactions

| SDK | Add the bot’s reaction | Handle a new vote |
|---|---|---|
| Python | `await api.create_reaction(channel, message, "👍")` | `@router.on_reaction_add()` |
| Rust | `client.create_reaction(channel, message, "👍").await?` | [Reaction router](../vaidcord-rust/examples/route_emoji_votes.rs) |
| Go | `client.CreateReaction(ctx, channel, message, "👍")` | `router.OnReaction("👍")` |
| TypeScript | `await client.rest.addReaction(channel, message, "👍")` | `gateway.on("MESSAGE_REACTION_ADD", handler)` |

Use channel and message IDs from the same server. For offline voting, run
[the Python example](../vaidcord-py/examples/two_bot_vote.py) or follow the Rust walkthrough below.

## Rust walkthrough

The examples use the Rust SDK in this repository. The published 0.3.0 crate
predates reaction routing.

## Check the REST client without a bot token

Start the [local server](local.md) in one terminal and leave it running.

```sh
cargo run --locked --manifest-path mockcord/Cargo.toml
```

From the repository root in a second terminal, run the
[Rust example](../vaidcord-rust/examples/page_reaction_voters.rs).

```sh
cd vaidcord-rust
cargo run --locked --example page_reaction_voters
```

The client posts a message in mock channel 123. For each emoji it adds a
reaction, reads the first user, asks for users after that ID and checks
the separate super reaction list. It then clears the emoji and checks again.

```text
💜 added, paged and cleared
wave:42 added, paged and cleared
```

Keep the example on loopback. On Discord, `clear_emoji` removes that
emoji for everyone and requires Manage Messages. Use `delete_own_reaction`
to undo just the bot's vote.

## Route votes by emoji

Enable `Intents::GUILD_MESSAGE_REACTIONS` for servers or
`Intents::DIRECT_MESSAGE_REACTIONS` for DMs. Register the handlers before
including the router in your bot.

```rust
use vaidcord::{ReactionFilter, Router};

let mut votes = Router::new();
votes.on_reaction(ReactionFilter::from("💜").normal(), |r| {
    println!("{} voted on {}", r.user_id, r.message_id);
    Ok(())
});
votes.on_super_reaction("💜", |r| {
    println!("{} picked {:?}", r.user_id, r.burst_colors);
    Ok(())
});
votes.on_reaction_remove(42u64, |r| {
    println!("{} removed the custom emoji", r.user_id);
    Ok(())
});
```

A plain `on_reaction("💜", ...)` receives both types. If you also register
a super reaction handler, both run for a super reaction. Use `.normal()`
as above to avoid counting the same event twice. Filter by message ID
inside the handler if your bot runs several polls in one channel.

| Situation | What to use |
| --- | --- |
| A custom emoji was renamed or deleted | Match its numeric ID in the router. Its name can be null. |
| REST returns Unknown Emoji | Pass Unicode or `name:id` directly. The client encodes the path. |
| More than 25 people voted | Set `ReactionQuery.limit` to 1–100 and pass the last user ID as `after` on the next page. |
| Super votes are missing from REST | Use `super_only: true` and a separate cursor. |
| A moderator cleared votes | Handle `EventKind::ReactionRemoveEmoji` and `ReactionRemoveAll` with `on_event`. These events have no voter ID. |

## Send a super reaction

| SDK | Add a burst vote as the bot | Remove the bot’s votes |
|---|---|---|
| Python | `await chat.super_react(mid, "🎧")` | `await chat.unreact(mid, "🎧")` |
| Rust | `chat.super_react(mid, "🎧").await?` | `chat.unreact(mid, "🎧").await?` |
| Go | `chat.SuperReact(ctx, mid, "🎧")` | `chat.Unreact(ctx, mid, "🎧")` |
| TypeScript | `await chat.superReact(mid, "🎧")` | `await chat.unreact(mid, "🎧")` |

Pass Unicode or a raw custom emoji such as `dance:123456789012345678`.
The SDK handles percent encoding. Use `react` for the ordinary vote.
Both votes can coexist. **Removing your reaction clears both kinds on
the same emoji.** It leaves other users' votes alone.

The super helper is experimental. Discord accepted `PUT .../@me?burst=true`
in a live test. We verified the bot's ID with `GET .../reactions/{emoji}?type=1`.
A 204 response alone does not confirm a burst. Check `me_burst` on the
message or query the voter list if the distinction matters.

## Simulate another user in MockCord

Discord's [Create Reaction](https://docs.discord.com/developers/resources/message#create-reaction)
does not document a burst option for bots. MockCord can simulate a second user who cast a vote. Start with the [status board](examples.md#update-a-status-message)
and use the ID of the message it posted.

| SDK | Add a synthetic vote in MockCord | Select super voters when listing reactions |
|---|---|---|
| Python | `await mock.super_react(123, mid, 42, "🎧")` | `type=1` |
| Rust | `mock.super_react(123, mid, 42, "🎧", true).await?` | `ReactionQuery { super_only: true, ..Default::default() }` |
| Go | `mock.SuperReact(ctx, "123", mid, "42", "🎧", true)` | `ReactionQuery{SuperOnly: true}` |
| TypeScript | `await mock.superReact("123", mid, "42", "🎧")` | `{ type: 1 }` |

To remove the vote, pass `present=False` in Python or a final `false` in
the other SDKs. Retrying the same operation is safe. The ordinary reaction
for that emoji stays in place. Use a simulated human ID such as 42.
