fn main() {
    let client = vaidcord::Client::new(vaidcord::Config::new("BOT_TOKEN"));
    // Inspect routes without sending a request or printing authorization headers.
    for path in ["/users/@me", "/gateway/bot", "/channels/123/messages"] {
        let request = client.request_parts("GET", path, false);
        assert!(request.url.ends_with(path));
        println!("GET {}", request.url);
    }
    println!("{}", vaidcord::bold("ready"));
}
