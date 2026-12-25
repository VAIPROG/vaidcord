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

#[tokio::test]
async fn retry_multipart_webhook_without_leaking_bot_credentials() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut config = Config::new("never-forward");
    config.base_url = format!("http://{}/api", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        for (status, body) in [
            ("429 Too Many Requests", r#"{"retry_after":0.01}"#),
            ("503 Unavailable", ""),
            ("200 OK", r#"{"id":"7"}"#),
        ] {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buf = Vec::new();
            while !buf.ends_with(b"\r\n\r\n") {
                buf.push(socket.read_u8().await.unwrap());
            }
            let headers = String::from_utf8(buf).unwrap().to_ascii_lowercase();
            assert!(headers.starts_with(
                "post /api/v10/webhooks/7/local?wait=true&thread_id=88&with_components=true "
            ));
            assert!(!headers.contains("authorization:") && !headers.contains("never-forward"));
            let size: usize = headers
                .lines()
                .find_map(|l| l.strip_prefix("content-length: "))
                .unwrap()
                .parse()
                .unwrap();
            let mut bytes = vec![0; size];
            socket.read_exact(&mut bytes).await.unwrap();
            let data = String::from_utf8(bytes).unwrap();
            for key in [
                "files[0]",
                "notes.txt",
                "payload_json",
                "hello",
                "version-one",
            ] {
                assert!(data.contains(key));
            }
            socket.write_all(format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).as_bytes()).await.unwrap();
        }
    });
    let hook = Client::new(config)
        .webhook(7, "local")
        .unwrap()
        .wait(true)
        .thread(88)
        .with_components(true)
        .file("notes.txt", b"version-one".to_vec());
    let result = tokio::time::timeout(std::time::Duration::from_secs(6), hook.send("hello"))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(result["id"], "7");
    server.await.unwrap();
}
