//! One authenticated loopback listener per SDK scope. Configuration arrives
//! on stdin. Closing that pipe tears down the listener and all active streams.
use hickory_resolver::{
    TokioResolver,
    config::{NameServerConfigGroup, ResolveHosts, ResolverConfig},
    name_server::TokioConnectionProvider,
};
use serde::Deserialize;
use shadowsocks::{
    ProxyClientStream,
    config::{ServerAddr, ServerConfig, ServerType},
    context::Context,
    relay::socks5::Address,
};
use std::{
    collections::HashMap,
    io,
    net::{IpAddr, SocketAddr},
    sync::Arc,
    time::Duration,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, copy_bidirectional},
    net::{TcpListener, TcpStream},
    time::timeout,
};

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Options {
    shadowsocks: Option<String>,
    dns: Option<SocketAddr>,
    hosts: HashMap<String, IpAddr>,
}
struct Route {
    server: Option<ServerConfig>,
    resolver: Option<TokioResolver>,
    hosts: HashMap<String, IpAddr>,
    password: String,
}
fn invalid() -> io::Error {
    io::Error::other("invalid network configuration or handshake")
}
impl Route {
    async fn new(opts: Options) -> io::Result<Self> {
        if opts.dns.is_none() && opts.hosts.is_empty() && opts.shadowsocks.is_none() {
            return Err(invalid());
        }
        let resolver = opts.dns.map(|addr| {
            let servers = NameServerConfigGroup::from_ips_clear(&[addr.ip()], addr.port(), true);
            let config = ResolverConfig::from_parts(None, vec![], servers);
            let mut builder =
                TokioResolver::builder_with_config(config, TokioConnectionProvider::default());
            builder.options_mut().use_hosts_file = ResolveHosts::Never;
            builder.build()
        });
        let mut bytes = [0; 24];
        getrandom::fill(&mut bytes).map_err(|_| invalid())?;
        let mut route = Self {
            server: None,
            resolver,
            hosts: opts
                .hosts
                .into_iter()
                .map(|(k, v)| (k.trim_end_matches('.').to_ascii_lowercase(), v))
                .collect(),
            password: bytes.iter().map(|b| format!("{b:02x}")).collect(),
        };
        if let Some(url) = opts.shadowsocks {
            let mut server = ServerConfig::from_url(&url).map_err(|_| invalid())?;
            if !server.method().is_aead()
                || server.password().is_empty()
                || server.plugin().is_some()
            {
                return Err(invalid());
            }
            if let ServerAddr::DomainName(host, port) = server.addr()
                && let Some(ip) = route.resolve(host).await?
            {
                server.set_addr(SocketAddr::new(ip, *port));
            }
            route.server = Some(server);
        }
        Ok(route)
    }
    async fn resolve(&self, host: &str) -> io::Result<Option<IpAddr>> {
        let name = host.trim_end_matches('.').to_ascii_lowercase();
        if let Some(ip) = self.hosts.get(&name) {
            return Ok(Some(*ip));
        }
        if let Some(resolver) = &self.resolver {
            let answer = resolver
                .lookup_ip(format!("{name}."))
                .await
                .map_err(|_| invalid())?;
            return answer.iter().next().map(Some).ok_or_else(invalid);
        }
        Ok(None)
    }
    async fn handshake(&self, s: &mut TcpStream) -> io::Result<Address> {
        if s.read_u8().await? != 5 || !field(s).await?.contains(&2) {
            return Err(invalid());
        }
        s.write_all(&[5, 2]).await?;
        if s.read_u8().await? != 1
            || field(s).await? != b"via"
            || field(s).await? != self.password.as_bytes()
        {
            return Err(invalid());
        }
        s.write_all(&[1, 0]).await?;
        let mut cmd = [0; 3];
        s.read_exact(&mut cmd).await?;
        if cmd != [5, 1, 0] {
            return Err(invalid());
        }
        let addr = Address::read_from(s).await.map_err(|_| invalid())?;
        if let Address::DomainNameAddress(host, port) = &addr
            && let Some(ip) = self.resolve(host).await?
        {
            return Ok(Address::SocketAddress(SocketAddr::new(ip, *port)));
        }
        Ok(addr)
    }
    async fn serve(&self, mut local: TcpStream) -> io::Result<()> {
        let limit = Duration::from_secs(12);
        let target = timeout(limit, self.handshake(&mut local)).await??;
        let granted = [5, 0, 0, 1, 0, 0, 0, 0, 0, 0];
        if let Some(server) = &self.server {
            let mut remote = timeout(
                limit,
                ProxyClientStream::connect(Context::new_shared(ServerType::Local), server, target),
            )
            .await??;
            local.write_all(&granted).await?;
            copy_bidirectional(&mut local, &mut remote).await?;
        } else {
            let mut remote = timeout(limit, TcpStream::connect(target.to_string())).await??;
            local.write_all(&granted).await?;
            copy_bidirectional(&mut local, &mut remote).await?;
        }
        Ok(())
    }
}
async fn field(s: &mut TcpStream) -> io::Result<Vec<u8>> {
    let mut bytes = vec![0; s.read_u8().await? as usize];
    s.read_exact(&mut bytes).await?;
    Ok(bytes)
}
#[tokio::main(flavor = "current_thread")]
async fn main() -> io::Result<()> {
    let mut input = BufReader::new(tokio::io::stdin()).lines();
    let line = input.next_line().await?.ok_or_else(invalid)?;
    let opts = serde_json::from_str(&line).map_err(|_| invalid())?;
    let route = Arc::new(timeout(Duration::from_secs(8), Route::new(opts)).await??);
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    println!("socks5://via:{}@{}", route.password, listener.local_addr()?);
    loop {
        tokio::select! {
            _ = input.next_line() => return Ok(()),
            accepted = listener.accept() => {
                let (socket, _) = accepted?;
                let route = route.clone();
                tokio::spawn(async move {
                    let _ = route.serve(socket).await;
                });
            }
        }
    }
}
