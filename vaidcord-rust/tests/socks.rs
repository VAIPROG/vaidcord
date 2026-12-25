//! Run via mockcord/tests/socks.py.
use vaidcord::{Client, Config};

#[tokio::test]
async fn socks_rest() {
    let Ok(port) = std::env::var("VAIDCORD_TEST_SOCKS_PORT") else {
        return;
    };
    for (scheme, target) in [
        ("socks4://", "127.0.0.1"),
        ("socks4a://", "fixture.invalid"),
        ("socks5", "fixture.invalid"),
    ] {
        let proxy = if scheme == "socks5" {
            vaidcord::network::socks5_proxy("127.0.0.1", port.parse().unwrap(), "test", "p@:/")
                .unwrap()
        } else {
            format!("{scheme}127.0.0.1:{port}")
        };
        let mut config = Config::new("local").with_proxy_url(proxy);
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

#[tokio::test]
async fn native_transport() {
    use vaidcord::network::{Network, NetworkOptions};
    let Ok(url) = std::env::var("VAIDCORD_TEST_ENCRYPTED") else {
        return;
    };
    let net = Network::open(NetworkOptions {
        shadowsocks: Some(url),
        hosts: [("fixture.example.net".into(), "192.0.2.55".into())].into(),
        ..Default::default()
    })
    .unwrap();
    let mut cfg = Config::new("local").with_proxy_url(net.proxy_url());
    cfg.base_url = "http://fixture.example.net:8080/api".into();
    assert_eq!(
        Client::new(cfg).get_bot_application_info().await.unwrap()["id"],
        "55"
    );
}
