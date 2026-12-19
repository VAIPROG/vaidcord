use super::Guests;
use vaidcord::{Message, Router};

fn key(message: &Message) -> (String, String) {
    (message.channel_id.clone(), message.author.id.clone())
}

pub fn router(guests: Guests) -> Router {
    let mut router = Router::named("attendance");
    let arrivals = guests.clone();
    router.on_command("join", move |message, _| {
        let added = arrivals.lock().unwrap().insert(key(message));
        println!(
            "{}",
            if added {
                "You're in!"
            } else {
                "Already on the list."
            }
        );
        Ok(())
    });
    router.on_command("leave", move |message, _| {
        let removed = guests.lock().unwrap().remove(&key(message));
        println!(
            "{}",
            if removed {
                "See you next time!"
            } else {
                "You're not on the list."
            }
        );
        Ok(())
    });
    router
}
