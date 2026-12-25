//! Compare add and remove events for the same emoji before changing filters.
//! Feed synthetic Discord events through the same dispatcher as the bot.
use serde_json::json;
use vaidcord::{Dispatcher, Event, ReactionFilter, Router};
fn main() -> Result<(), vaidcord::Error> {
    let mut votes = Router::new();
    votes.on_reaction(ReactionFilter::from("💜").normal(), |vote| {
        println!("Normal vote by {}", vote.user_id);
        Ok(())
    });
    votes.on_super_reaction("💜", |vote| {
        println!(
            "Super vote by {} with colors {:?}",
            vote.user_id, vote.burst_colors
        );
        Ok(())
    });
    votes.on_reaction_remove(42u64, |vote| {
        println!("{} removed a custom emoji", vote.user_id);
        Ok(())
    });
    let mut dispatcher = Dispatcher::new();
    dispatcher.include(&votes);
    let mut data =
        json!({"user_id":"2","channel_id":"123","message_id":"99","emoji":{"name":"💜","id":null}});
    dispatcher.dispatch(&Event::parse("MESSAGE_REACTION_ADD", data.clone()))?;
    data["burst"] = json!(true);
    data["burst_colors"] = json!(["#a477ff"]);
    dispatcher.dispatch(&Event::parse("MESSAGE_REACTION_ADD", data.clone()))?;
    data["emoji"] = json!({"id":"42","name":null});
    dispatcher.dispatch(&Event::parse("MESSAGE_REACTION_REMOVE", data))
}
