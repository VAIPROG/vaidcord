//! Loopback-only encrypted peer. Never opens a connection to the target.
use shadowsocks::{
    ProxyListener,
    config::{ServerConfig, ServerType},
    context::Context,
    crypto::CipherKind,
};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    let cfg = ServerConfig::new(
        "127.0.0.1:0".parse::<std::net::SocketAddr>().unwrap(),
        "fixture",
        CipherKind::AES_256_GCM,
    )
    .unwrap();
    let listener = ProxyListener::bind(Context::new_shared(ServerType::Server), &cfg).await?;
    println!("{}", listener.local_addr()?);
    loop {
        let (mut s, _) = listener.accept().await?;
        let target = s.handshake().await?;
        assert_eq!(target.to_string(), "192.0.2.55:8080");
        let mut reader = BufReader::new(s);
        let mut line = String::new();
        reader.read_line(&mut line).await?;
        assert!(line.starts_with("GET /api/v10/oauth2/applications/@me "));
        let mut host = false;
        loop {
            line.clear();
            assert!(reader.read_line(&mut line).await? > 0);
            if line == "\r\n" {
                break;
            }
            host |= line.to_lowercase().trim() == "host: fixture.example.net:8080";
        }
        assert!(host);
        reader.get_mut().write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 11\r\n\r\n{\"id\":\"55\"}").await?;
        reader.get_mut().flush().await?;
    }
}
