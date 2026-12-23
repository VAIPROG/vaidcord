use serde_json::json;
use std::sync::{Arc, Mutex};
use vaidcord::{Dispatcher, Event, EventKind, Router};

#[test]
fn leave_is_not_a_missing_channel_and_video_flags_are_independent() {
    let mut data = json!({"guild_id":"1","user_id":"2","session_id":"example",
        "self_video":true,"deaf":false,"mute":false,"self_deaf":false,"self_mute":true,"suppress":false});
    assert_eq!(
        Event::parse("VOICE_STATE_UPDATE", data.clone()).kind(),
        EventKind::Unknown
    );
    data["channel_id"] = json!(null);
    let Event::VoiceStateUpdate(v) = Event::parse("VOICE_STATE_UPDATE", data.clone()) else {
        panic!()
    };
    assert!(v.left() && v.is_muted() && !v.is_deafened());
    assert!(v.self_video && !v.self_stream);
    data["channel_id"] = json!("9");
    data["self_stream"] = json!(true);
    let Event::VoiceStateUpdate(v) = Event::parse("VOICE_STATE_UPDATE", data) else {
        panic!()
    };
    assert!(!v.left() && v.self_stream);
}

#[test]
fn reallocation_keeps_token_out_of_debug() {
    let ev = Event::parse(
        "VOICE_SERVER_UPDATE",
        json!({"guild_id":"1","token":"dummy-secret","endpoint":null}),
    );
    assert!(!format!("{ev:?}").contains("dummy-secret"));
    let Event::VoiceServerUpdate(v) = ev else {
        panic!()
    };
    assert_eq!(v.token, "dummy-secret");
    assert_eq!(v.endpoint, None);
}

#[test]
fn route_partial_edits_without_fabricating_missing_fields() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let patches = seen.clone();
    let full = seen.clone();
    let mut router = Router::new();
    router.on_message_patch(move |edit| {
        assert!(edit.changed("edited_timestamp"));
        assert!(edit.fields["edited_timestamp"].is_null());
        patches
            .lock()
            .unwrap()
            .push(edit.content().map(str::to_owned));
        Ok(())
    });
    router.on_message_update(move |msg| {
        full.lock().unwrap().push(Some(msg.content.clone()));
        Ok(())
    });
    let mut dispatcher = Dispatcher::new();
    dispatcher.include(&router);
    let mut data = json!({"channel_id":"1","id":"2","edited_timestamp":null,"embeds":[]});
    for content in [None, Some(""), Some("updated")] {
        if let Some(value) = content {
            data["content"] = json!(value);
        }
        if content == Some("updated") {
            data["author"] = json!({"id":"3","username":"test"});
        }
        dispatcher
            .dispatch(&Event::parse("MESSAGE_UPDATE", data.clone()))
            .unwrap();
    }
    assert_eq!(
        *seen.lock().unwrap(),
        vec![None, Some(String::new()), Some("updated".into())]
    );
}

#[test]
fn effects_accept_default_and_custom_sound_ids() {
    for id in [json!(42), json!("42")] {
        let ev = Event::parse(
            "VOICE_CHANNEL_EFFECT_SEND",
            json!({"guild_id":"1","user_id":"2","channel_id":"3","sound_id":id}),
        );
        let Event::VoiceChannelEffect(effect) = ev else {
            panic!()
        };
        assert_eq!(effect.sound_id.as_deref(), Some("42"));
    }
    let typing = Event::parse(
        "TYPING_START",
        json!({"channel_id":"1","user_id":"2","timestamp":100}),
    );
    assert_eq!(typing.kind(), EventKind::TypingStart);
    let bulk = Event::parse(
        "MESSAGE_DELETE_BULK",
        json!({"channel_id":"1","ids":["4","5"]}),
    );
    assert_eq!(bulk.kind(), EventKind::MessageDeleteBulk);
}

#[test]
fn poll_votes_are_scoped_to_a_message_and_can_be_removed() {
    let data = json!({"channel_id":"1","message_id":"2","user_id":"3","answer_id":4});
    let Event::PollVoteAdd(vote) = Event::parse("MESSAGE_POLL_VOTE_ADD", data.clone()) else {
        panic!()
    };
    assert_eq!(vote.answer_id, 4);
    assert_eq!(vote.message_id, "2");
    assert_eq!(vote.guild_id, None);
    assert_eq!(
        Event::parse("MESSAGE_POLL_VOTE_REMOVE", data).kind(),
        EventKind::PollVoteRemove
    );
}

#[test]
fn shared_voice_states() {
    let rows: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/voice-states.json")).unwrap();
    for row in rows {
        let result = Event::parse(row["t"].as_str().unwrap(), row["d"].clone());
        let expected = &row["expected"];
        if expected.is_null() {
            assert!(matches!(result, Event::Unknown { .. }), "{}", row["name"]);
            continue;
        }
        let Event::VoiceStateUpdate(state) = result else {
            panic!("{}", row["name"]);
        };
        assert_eq!(json!(state.channel_id), row["d"]["channel_id"]);
        assert_eq!(
            json!({"left":state.left(),"muted":state.is_muted(),"deafened":state.is_deafened()}),
            *expected,
            "{}",
            row["name"]
        );
    }
}
