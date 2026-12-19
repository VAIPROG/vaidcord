use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use vaidcord::{Form, MessageGuard, Router};
#[test]
fn form_lifecycle() {
    assert!(Form::new("X", &["a", "a"]).is_err());
    let mut f = Form::new("Join", &["name", "city"]).unwrap();
    assert!(f.capture("oops").is_err());
    assert_eq!(f.advance(), Some("Join:name"));
    assert_eq!(f.rewind(), None);
    assert_eq!(f.capture("Ada"), Ok(Some("Join:city")));
    assert_eq!(f.rewind(), Some("Join:name"));
    f.capture("Luna").unwrap();
    assert_eq!(f.capture("Paris"), Ok(None));
    assert_eq!(f.state(), Some("Join:city"));
    assert_eq!(f.finish()["name"], "Luna");
    assert!(f.data().is_empty() && f.state().is_none());
}
#[test]
fn guard() {
    let hits = Arc::new(AtomicUsize::new(0));
    let copy = hits.clone();
    let mut r = Router::new();
    r.use_middleware(
        MessageGuard {
            channels: vec!["1".into()],
            prefix: "!".into(),
            ..Default::default()
        }
        .middleware(),
    );
    r.on_message(move |_| {
        copy.fetch_add(1, Ordering::Relaxed);
        Ok(())
    });
    for (channel, bot, text) in [
        ("1", false, "!ping"),
        ("1", true, "!ping"),
        ("2", false, "!ping"),
        ("1", false, "hello"),
    ] {
        let m=serde_json::from_value(serde_json::json!({"id":"3","channel_id":channel,"content":text,"author":{"id":"2","username":"guest","bot":bot}})).unwrap();
        r.dispatch_message(&m).unwrap();
    }
    assert_eq!(hits.load(Ordering::Relaxed), 1);
}
