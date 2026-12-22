use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};
use vaidcord::{Client, Config, Error};

#[test]
fn config_debug_omits_credentials() {
    let config =
        Config::new("test-bot-secret").with_proxy_url("http://name:proxy-secret@localhost:8080");
    assert!(!format!("{config:#?}").contains("secret"));
}

#[tokio::test]
async fn post_returns_original_redirect_status() {
    let statuses: Vec<u16> =
        serde_json::from_str(include_str!("fixtures/rest-redirects.json")).unwrap();
    for status in statuses {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let mut config = Config::new("fixture");
        config.base_url = format!("http://{addr}/api");
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut buf = [0; 4096];
            let n = stream.read(&mut buf).await.unwrap();
            assert!(buf[..n].starts_with(b"POST "));
            stream.write_all(format!("HTTP/1.1 {status} Redirect\r\nLocation: /unexpected\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").as_bytes()).await.unwrap();
        });
        let result = Client::new(config)
            .request_empty(
                reqwest::Method::POST,
                "/channels/1/messages",
                Some(&serde_json::json!({"content":"fixture"})),
            )
            .await;
        server.await.unwrap();
        assert!(
            matches!(result, Err(Error::Api{status:s,..}) if s.as_u16()==status),
            "{result:?}"
        );
    }
}
