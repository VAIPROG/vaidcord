//! Scoped native Shadowsocks and DNS transport.
use std::{
    collections::HashMap,
    io::{self, BufRead, BufReader, Write},
    process::{Child, Command, Stdio},
};

#[derive(Default, serde::Serialize)]
pub struct NetworkOptions {
    pub shadowsocks: Option<String>,
    pub dns: Option<String>,
    pub hosts: HashMap<String, String>,
}

/// Keep this guard alive until the last request has completed.
pub struct Network {
    child: Child,
    url: String,
}
impl Network {
    pub fn open(options: NetworkOptions) -> io::Result<Self> {
        Self::open_with("vaidcord-transport", options)
    }
    pub fn open_with(binary: &str, options: NetworkOptions) -> io::Result<Self> {
        let child = Command::new(binary)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let mut guard = Self {
            child,
            url: String::new(),
        };
        let input = guard.child.stdin.as_mut().unwrap();
        serde_json::to_writer(&mut *input, &options)?;
        input.write_all(b"\n")?;
        BufReader::new(guard.child.stdout.take().unwrap()).read_line(&mut guard.url)?;
        if !guard.url.starts_with("socks5://via:") {
            return Err(io::Error::other("VaidCord transport failed to start"));
        }
        Ok(guard)
    }
    pub fn proxy_url(&self) -> &str {
        self.url.trim()
    }
}
impl Drop for Network {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        let _ = self.child.wait();
    }
}

/// Encode raw credentials. Treat the returned URL as a secret.
pub fn socks5_proxy(host: &str, port: u16, username: &str, password: &str) -> io::Result<String> {
    if host.is_empty()
        || host.contains(['/', '@', '?', '#'])
        || port == 0
        || !(1..=255).contains(&username.len())
        || !(1..=255).contains(&password.len())
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid SOCKS5 address or credentials",
        ));
    }
    let encode = |value: &str| {
        form_urlencoded::byte_serialize(value.as_bytes())
            .collect::<String>()
            .replace('+', "%20")
    };
    let host = if host.contains(':') {
        format!("[{host}]")
    } else {
        host.to_owned()
    };
    Ok(format!(
        "socks5://{}:{}@{host}:{port}",
        encode(username),
        encode(password)
    ))
}
