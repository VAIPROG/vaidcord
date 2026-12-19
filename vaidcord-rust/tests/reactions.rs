use serde_json::json;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering::SeqCst},
};
use vaidcord::{Dispatcher, Event, EventKind, ReactionFilter, Router};

#[test]
fn reaction_filter_runs_before_nested_middleware() {
    let hits = Arc::new(AtomicUsize::new(0));
    let count = hits.clone();
    let mut parent = Router::new();
    parent.use_middleware(move |event, bag, next| {
        count.fetch_add(1, SeqCst);
        next.run(event, bag)
    });
    let mut child = Router::new();
    child.on_super_reaction("💜", |r| {
        assert_eq!(r.burst_colors, ["#ffffff"]);
        Ok(())
    });
    child.on_reaction(ReactionFilter::from("💜").normal(), |_| panic!());
    child.on_reaction_remove(42u64, |r| {
        assert!(r.emoji.name.is_none());
        Ok(())
    });
    parent.include(child);
    let mut dispatcher = Dispatcher::new();
    dispatcher.include(&parent);
    let mut data = json!({"message_id":"5","channel_id":"4","user_id":"3",
        "emoji":{"name":"💜","id":null},"type":1,"burst_colors":["#ffffff"]});
    dispatcher
        .dispatch(&Event::parse("MESSAGE_REACTION_ADD", data.clone()))
        .unwrap();
    assert_eq!(hits.load(SeqCst), 1);
    data["emoji"] = json!({"name":null,"id":"42"});
    dispatcher
        .dispatch(&Event::parse("MESSAGE_REACTION_ADD", data.clone()))
        .unwrap();
    assert_eq!(hits.load(SeqCst), 1);
    dispatcher
        .dispatch(&Event::parse("MESSAGE_REACTION_REMOVE", data))
        .unwrap();
    assert_eq!(hits.load(SeqCst), 2);
}

#[test]
fn clears_need_no_actor_and_invalid_add_keeps_raw_json() {
    let mut data = json!({"message_id":"1","channel_id":"2"});
    assert_eq!(
        Event::parse("MESSAGE_REACTION_REMOVE_ALL", data.clone()).kind(),
        EventKind::ReactionRemoveAll
    );
    data["emoji"] = json!({"name":"💜"});
    assert_eq!(
        Event::parse("MESSAGE_REACTION_REMOVE_EMOJI", data.clone()).kind(),
        EventKind::ReactionRemoveEmoji
    );
    assert!(
        matches!(Event::parse("MESSAGE_REACTION_ADD",data.clone()), Event::Unknown{data: raw,..} if raw == data)
    );
}
