use super::Guests;
use vaidcord::Router;

pub fn router(guests: Guests) -> Router {
    let mut router = Router::named("summary");
    router.on_command("count", move |message, _| {
        let count = guests
            .lock()
            .unwrap()
            .iter()
            .filter(|(channel, _)| channel == &message.channel_id)
            .count();
        println!("Attending: {count}");
        Ok(())
    });
    router
}
