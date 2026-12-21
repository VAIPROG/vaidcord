# Route REST requests through a proxy

Use an absolute URL with a hostname and port, for example
`http://127.0.0.1:8080`. Omit the setting to use the runtime defaults.
A runtime may still honor system or environment proxy settings. Pass
only the proxy origin, without a path, query or fragment.

| SDK | Explicit REST setting |
| --- | --- |
| Python | `APIClient(token, proxy=endpoint)` |
| Rust | `Client::new(Config::new(token).with_proxy_url(endpoint))` |
| Go | `NewClient(Config{Token: token, ProxyURL: endpoint}, nil)` |
| TypeScript on Bun | `new Client("PROD", token, "1", {proxyUrl: endpoint})` |

## Choose a protocol

The client resolves the proxy host locally. The DNS column below refers to
the destination of an HTTPS REST call. The support table describes the
built-in clients. A custom HTTP client in Rust or Go owns its own routing.

| URL scheme | Built-in REST adapters | Destination DNS | Credentials and failure behavior |
| --- | --- | --- | --- |
| `http://` | Python, Rust, Go, Bun | Proxy receives hostname via CONNECT | Optional Basic user info travels to the proxy in clear text. Use only on trusted links. Refused connections and denied tunnels fail the request. |
| `https://` | Python with TLS-in-TLS support, Rust, Go, Bun | Proxy receives hostname via CONNECT | Basic credentials travel inside TLS to the proxy. Certificate errors or missing nested TLS support fail the request. |
| `socks4://` | None | SOCKS4 requires local IPv4 resolution | No portable password authentication. Rejected before connecting. SOCKS4a is unsupported. |
| `socks5://`, `socks5h://` | Go | Go sends the destination hostname to the proxy for either spelling | Optional username/password authentication is unencrypted. Negotiation failure stops the request. Other clients reject these schemes. |
| `ss://` (Shadowsocks) | None | Determined by the external adapter | Native links are rejected. Keep cipher and key in an external client. Point the SDK at its loopback HTTP listener, or use its SOCKS5 listener with Go. If the listener stops, requests fail. |

Read credentials at runtime from a secret store. Percent-encode username
and password separately before building URL user info. Never log the URL,
client configuration, raw transport errors or debug objects. Discord bot
tokens belong only in the SDK token field. Treat proxy credentials as
separate secrets.

Python and Bun reject unsupported schemes during construction. Go and
Rust surface configuration errors when sending a request. A transport
retry uses the same explicit proxy. Bun rejects an explicit proxy in
MOCK mode. Keep loopback fixtures out of system proxies as well.

## Transport boundaries

These options apply to calls made through the REST client, including
multipart uploads. They do not configure independent CDN downloads,
OAuth clients, Gateway connections, voice signaling or voice UDP.
Rust separately supports `VAIDCORD_WS_PROXY` for HTTP CONNECT without
credentials on sockets using its WebSocket connector. There is no
cross-SDK UDP proxy or automatic VPN routing. If every connection must
follow one route, enforce that policy at the operating system boundary
and verify DNS, WebSockets and UDP separately.

Before using a production token, test with a disposable credential and
a local proxy configured to reject CONNECT. Confirm that it sees the
destination hostname, that the request fails and that no direct route
was used. The local SDK tests cover invalid configurations. They do not
certify every proxy server, DNS resolver or TLS stack.
