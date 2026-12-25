//! Compare a partial message edit with a full create event before reading optional fields.
//! Observe voice flags and soundboard activity without joining or recording.
use serde_json::json;
use vaidcord::{Dispatcher, Event, Router};

fn main() -> Result<(), vaidcord::Error> {
    let mut router = Router::new();
    router.on_voice_state(|state| {
        match &state.channel_id {
            None => println!("{} left voice", state.user_id),
            Some(channel) => println!(
                "{} in {channel}: camera={}, Go Live={}",
                state.user_id, state.self_video, state.self_stream
            ),
        }
        Ok(())
    });
    router.on_voice_effect(|effect| {
        if let Some(sound) = &effect.sound_id {
            println!("{} played sound {sound}", effect.user_id);
        }
        Ok(())
    });
    router.on_message_patch(|edit| {
        if let Some(content) = edit.content() {
            println!(
                "{} now contains {} characters",
                edit.id,
                content.chars().count()
            );
        }
        Ok(())
    });
    let mut dispatcher = Dispatcher::new();
    dispatcher.include(&router);
    let mut state = json!({"channel_id":"20","user_id":"30","guild_id":"10","session_id":"demo",
        "deaf":false,"mute":false,"self_deaf":false,"self_mute":false,
        "self_video":false,"self_stream":true,"suppress":false});
    dispatcher.dispatch(&Event::parse("VOICE_STATE_UPDATE", state.clone()))?;
    dispatcher.dispatch(&Event::parse(
        "VOICE_CHANNEL_EFFECT_SEND",
        json!({
            "guild_id":"10","channel_id":"20","user_id":"30","sound_id":42
        }),
    ))?;
    state["channel_id"] = json!(null);
    state["self_stream"] = json!(false);
    dispatcher.dispatch(&Event::parse("VOICE_STATE_UPDATE", state))?;
    dispatcher.dispatch(&Event::parse(
        "MESSAGE_UPDATE",
        json!({"channel_id":"20","id":"99","content":"Done"}),
    ))
}
