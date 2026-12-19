//! Replay a meetup without a token. Each module gets the same guest list.
mod attendance;
mod summary;

use serde_json::json;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use vaidcord::{Bot, Event, Router};

type Guests = Arc<Mutex<HashSet<(String, String)>>>;

fn main() -> Result<(), vaidcord::Error> {
    let guests = Guests::default();
    let mut root = Router::named("meetup")
        .with_routers([attendance::router(guests.clone()), summary::router(guests)]);
    root.use_middleware(|event, bag, next| {
        if event.message().is_some_and(|message| message.author.bot) {
            return Ok(());
        }
        next.run(event, bag)
    });
    let bot = Bot::builder().token("local").router(root).build()?;
    for (index, text) in ["!join", "!join", "!count", "!leave", "!count"]
        .iter()
        .enumerate()
    {
        let event = Event::parse(
            "MESSAGE_CREATE",
            json!({
                "id": (index + 1).to_string(), "channel_id": "123", "content": text,
                "author": {"id": "42", "username": "guest"}
            }),
        );
        bot.feed_event(&event)?;
    }
    Ok(())
}
