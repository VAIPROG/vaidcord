![The VaidCord heroine and robot at a laptop](assets/local.webp)

[Guides](README.md) · [SDK cookbook](sdk.md) · [MockCord](../mockcord/README.md) · [REST lookup](../tools/COVERAGE.md#rest-methods)

# Add and handle reactions

| SDK | Add the bot’s reaction | Handle a new vote |
|---|---|---|
| Python | `await api.create_reaction(channel, message, "👍")` | `@router.on_reaction_add()` |
| Rust | `client.create_reaction(channel, message, "👍").await?` | [Reaction router](../vaidcord-rust/examples/reaction_router.rs) |
| Go | `client.CreateReaction(ctx, channel, message, "👍")` | `router.OnReaction("👍")` |
| TypeScript | `await client.rest.addReaction(channel, message, "👍")` | REST only. Read votes with `client.rest.listReactions`. |

Use channel and message IDs from the same server. For offline voting, run
[the Python example](../vaidcord-py/examples/local_reactions.py) or follow the Rust walkthrough below.

## Rust walkthrough

The examples use the Rust SDK in this repository. The published 0.3.0 crate
predates reaction routing.

## Check the REST client without a bot token

Start the [local server](local.md) in one terminal and leave it running.

```sh
cd vaidcord-py
uv run --locked python examples/local_stage.py --serve
```

From the repository root in a second terminal, run the
[Rust example](../vaidcord-rust/examples/local_reactions.rs).

```sh
cd vaidcord-rust
cargo run --locked --example local_reactions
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
