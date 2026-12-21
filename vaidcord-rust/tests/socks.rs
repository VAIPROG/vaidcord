//! Run via mockcord/tests/socks.py.
use vaidcord::{Client, Config};

#[tokio::test]
async fn socks_rest() {
    let Ok(port) = std::env::var("VAIDCORD_TEST_SOCKS_PORT") else {
        return;
    };
    for (scheme, target) in [
        ("socks4://", "127.0.0.1"),
        ("socks5://test:pass@", "fixture.invalid"),
    ] {
        let mut config = Config::new("local").with_proxy_url(format!("{scheme}127.0.0.1:{port}"));
        config.base_url = format!("http://{target}:8080/api");
        let res = Client::new(config)
            .get_bot_application_info()
            .await
            .unwrap();
        assert_eq!(res["id"], "42");
    }
    let blocked = std::env::var("VAIDCORD_TEST_BLOCKED").unwrap();
    let mut config = Config::new("local").with_proxy_url(format!("socks4://127.0.0.1:{port}"));
    config.base_url = format!("http://127.0.0.1:{blocked}/api");
    assert!(
        Client::new(config)
            .get_bot_application_info()
            .await
            .is_err()
    );
}
