//! Compare stdout with tools/message-card.txt before changing shared formatting.
//! Same output as the Python and Go message card examples.
use vaidcord::{
    message_link, quote, relative_time, snowflake_time_ms, spoiler, strikethrough, underline,
};
fn main() {
    let mid = 175928847299117063;
    println!("{} {}", underline("Sound check"), spoiler("Track 02"));
    println!("{}", quote("Joined\nPlaying"));
    println!(
        "{} {}",
        strikethrough("Queued"),
        relative_time(snowflake_time_ms(mid) / 1000)
    );
    println!("{}", message_link("10", "20", &mid.to_string()));
}
