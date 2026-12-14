//! Optional HTTP CONNECT for both secure gateways. UDP still needs direct routing.
use crate::Error;
use reqwest::Url;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, client_async_tls, connect_async};

pub(crate) async fn connect(
    url: String,
) -> Result<WebSocketStream<MaybeTlsStream<TcpStream>>, Error> {
    let Ok(proxy) = std::env::var("VAIDCORD_WS_PROXY") else {
        return Ok(connect_async(url).await?.0);
    };
    if !url.starts_with("wss://") {
        return Ok(connect_async(url).await?.0);
    }
    let invalid =
        || Error::Other("VAIDCORD_WS_PROXY must be an HTTP proxy without credentials".into());
    let proxy = Url::parse(&proxy).map_err(|_| invalid())?;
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
    if !matches!(response.split(|b| *b == b' ').nth(1), Some(b"200")) {
        return Err(Error::Other("gateway proxy rejected CONNECT".into()));
    }
    Ok(client_async_tls(url, stream).await?.0)
}
