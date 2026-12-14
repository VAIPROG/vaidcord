![The VaidCord heroine and robot at a laptop](assets/local.webp)

[VaidCord](../README.md) · [Local setup](local.md) · [REST models](../tools/RESOURCES.md)

# Handle Discord reactions in Rust

Use this branch for the examples below. The reaction routes are newer than
the published Rust crate 0.3.0.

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
