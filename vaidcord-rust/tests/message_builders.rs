use vaidcord::{Embed, ExtractBag, Message, filters::*};

#[test]
fn rich_embed_round_trip() {
    let card = Embed::new()
        .title("Release")
        .description("Ready")
        .author("Staff")
        .color(0x102030)
        .url("https://example.org")
        .image("https://example.org/poster")
        .thumbnail("https://example.org/icon")
        .timestamp("2026-01-01T00:00:00Z")
        .field("Stage", "Live", true)
        .footer("Studio");
    let json = serde_json::to_value(&card).unwrap();
    assert_eq!(json["author"]["name"], "Staff");
    assert_eq!(json["image"]["url"], "https://example.org/poster");
    assert_eq!(json["thumbnail"]["url"], "https://example.org/icon");
    assert_eq!(json["fields"][0]["inline"], true);
    assert_eq!(serde_json::from_value::<Embed>(json).unwrap(), card);
}

fn passes(f: &MessageFilter, content: &str) -> bool {
    let msg:Message=serde_json::from_value(serde_json::json!({"id":"1","channel_id":"2","author":{"id":"42","username":"tester"},"content":content})).unwrap();
    matches!(f(&msg, &ExtractBag::new()).unwrap(), FilterOutcome::Pass(_))
}

#[test]
fn staff_commands() {
    for (name, standard, custom) in [
        (
            "start",
            command_start(),
            command_start_with_prefixes(&["?"]),
        ),
        ("help", command_help(), command_help_with_prefixes(&["?"])),
        (
            "settings",
            command_settings(),
            command_settings_with_prefixes(&["?"]),
        ),
    ] {
        assert!(passes(&standard, &format!("/{name}")));
        assert!(!passes(&custom, &format!("/{name}")));
        assert!(passes(&custom, &format!("?{name}")));
    }
    let route = and(author_id("42"), or(command_start(), command_help()));
    for input in ["/start", "!help now"] {
        assert!(passes(&route, input));
    }
    for input in ["", "/starter", "hello", "!", "/settings"] {
        assert!(!passes(&route, input));
    }
    assert!(!passes(&and(author_id("7"), command_help()), "/help"));
    let plain = not(content_starts_with("/"));
    assert!(passes(&plain, "hello"));
    assert!(!passes(&plain, "/help"));
}
