//! Optional HTTP CONNECT for both secure gateways. UDP still needs direct routing.
use crate::Error;
use reqwest::Url;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, client_async_tls, connect_async};

fn handshake(
    url: &str,
) -> Result<tokio_tungstenite::tungstenite::handshake::client::Request, Error> {
    use tokio_tungstenite::tungstenite::{client::IntoClientRequest, http::HeaderValue};
    let mut request = url.into_client_request()?;
    request
        .headers_mut()
        .insert("User-Agent", HeaderValue::from_static(crate::USER_AGENT));
    Ok(request)
}

pub(crate) async fn connect(
    url: String,
) -> Result<WebSocketStream<MaybeTlsStream<TcpStream>>, Error> {
    let Ok(proxy) = std::env::var("VAIDCORD_WS_PROXY") else {
        return Ok(connect_async(handshake(&url)?).await?.0);
    };
    if !url.starts_with("wss://") {
        return Ok(connect_async(handshake(&url)?).await?.0);
    }
    via_proxy(url, &proxy).await
}

async fn via_proxy(
    url: String,
    proxy: &str,
) -> Result<WebSocketStream<MaybeTlsStream<TcpStream>>, Error> {
    let invalid =
        || Error::Other("VAIDCORD_WS_PROXY must be an HTTP proxy without credentials".into());
    let proxy = Url::parse(proxy).map_err(|_| invalid())?;
    if proxy.scheme() != "http" || !proxy.username().is_empty() || proxy.password().is_some() {
        return Err(invalid());
    }
    let dest = Url::parse(&url).map_err(|_| Error::Other("invalid websocket URL".into()))?;
    let host = dest
        .host()
        .ok_or_else(|| Error::Other("missing gateway host".into()))?;
    let authority = format!("{host}:{}", dest.port().unwrap_or(443));
    let io = |e: std::io::Error| Error::Other(format!("gateway proxy: {e}"));
    let mut stream = TcpStream::connect((
        proxy.host_str().ok_or_else(invalid)?,
        proxy.port().unwrap_or(80),
    ))
    .await
    .map_err(io)?;
    stream
        .write_all(format!("CONNECT {authority} HTTP/1.1\r\nHost: {authority}\r\n\r\n").as_bytes())
        .await
        .map_err(io)?;
    let mut response = Vec::new();
    while !response.ends_with(b"\r\n\r\n") {
        if response.len() >= 16384 {
            return Err(Error::Other("oversized proxy response".into()));
        }
        response.push(stream.read_u8().await.map_err(io)?);
    }
    let mut status = response
        .split(|b| *b == b'\r')
        .next()
        .unwrap_or_default()
        .split(|b| *b == b' ');
    if !matches!(status.next(), Some(b"HTTP/1.0" | b"HTTP/1.1")) || status.next() != Some(b"200") {
        return Err(Error::Other("gateway proxy rejected CONNECT".into()));
    }
    Ok(client_async_tls(handshake(&url)?, stream).await?.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gateway_reports_crate_version() {
        let req = handshake("wss://gateway.discord.gg/?v=10").unwrap();
        assert_eq!(req.headers()["user-agent"], crate::USER_AGENT);
        assert!(crate::USER_AGENT.ends_with(concat!("vaidcord-rust/", env!("CARGO_PKG_VERSION"))));
    }
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn connect_rejects_untrusted_responses_and_credentials() {
        let endpoint = "wss://gateway.invalid:8443/path?secret=fixture";
        for proxy in [
            "broken",
            "http://user:secret@localhost",
            "https://localhost",
        ] {
            let err = via_proxy(endpoint.into(), proxy).await.unwrap_err();
            assert!(!err.to_string().contains("secret"));
        }
        for response in [
            b"HTTP/1.1 407 Denied\r\n\r\n".to_vec(),
            b"INVALID 200 OK\r\n\r\n".to_vec(),
            vec![b'X'; 16385],
            b"HTTP/1.1 200 OK\r\n\r\n".to_vec(),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let proxy = format!("http://{}", listener.local_addr().unwrap());
            let server = tokio::spawn(async move {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut head = vec![];
                while !head.ends_with(b"\r\n\r\n") {
                    head.push(stream.read_u8().await.unwrap())
                }
                assert_eq!(
                    head,
                    b"CONNECT gateway.invalid:8443 HTTP/1.1\r\nHost: gateway.invalid:8443\r\n\r\n"
                );
                stream.write_all(&response).await.unwrap();
            });
            // A successful tunnel still has to authenticate the TLS peer.
            assert!(via_proxy(endpoint.into(), &proxy).await.is_err());
            server.await.unwrap();
        }
    }
}
