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

For SOCKS, install `vaidcord[proxy]` in Python, enable the Rust `proxy` feature,
or run `bun add socks@^2.8.7 undici@^7` in the consuming Bun project. Go uses
its built-in adapter. HTTP proxies need no extra install. Shadowsocks and
scoped DNS also require the separate `vaidcord-transport` executable.

## Choose a protocol

The client resolves the proxy host locally. The DNS column below refers to
the destination of an HTTPS REST call. The support table describes the
built-in clients. A custom HTTP client in Rust or Go owns its own routing.

| URL scheme | Built-in REST adapters | Destination DNS | Credentials and failure behavior |
| --- | --- | --- | --- |
| `http://` | Python, Rust, Go, Bun | Proxy receives hostname via CONNECT | Optional Basic user info travels to the proxy in clear text. Use only on trusted links. Refused connections and denied tunnels fail the request. |
| `https://` | Python with TLS-in-TLS support, Rust, Go, Bun | Proxy receives hostname via CONNECT | Basic credentials travel inside TLS to the proxy. Certificate errors or missing nested TLS support fail the request. |
| `socks4://` | Python, Rust, Go, Bun | Local IPv4 lookup | Anonymous CONNECT only. Credentials are rejected. An IPv6 destination or denied tunnel fails the request. |
| `socks4a://` | Python, Rust, Go, Bun | Proxy receives the domain | Anonymous CONNECT. Username/password authentication requires SOCKS5. |
| `socks5://`, `socks5h://` | Python, Rust, Go, Bun | Destination hostname goes to the proxy for both spellings | Optional username/password authentication. Authentication or negotiation failure stops the request. |
| `ss://` | All four via the native network scope below | Upstream by default | Use the Shadowsocks option. A raw ss link in the ordinary REST proxy field is rejected. |

For SOCKS, include an explicit port. Set `endpoint` in the examples above to
`socks4://127.0.0.1:1080` or `socks5://127.0.0.1:1080`. Prefer SOCKS5 when
local DNS is unavailable or returns IPv6 first. Use an SDK-owned session
in Python. In a TypeScript source checkout run `bun install --frozen-lockfile`
inside `vaidcord-ts`. Published packages include the dependency declarations.

SOCKS does not encrypt its handshake. Use a trusted network or a local
listener. For authenticated SOCKS5 the URL form is
`socks5://username:password@host:1080`.
Read credentials at runtime from a secret store. Percent-encode username
and password separately before building URL user info. Never log the URL,
client configuration, raw transport errors or debug objects. Discord bot
tokens belong only in the SDK token field. Treat proxy credentials as
separate secrets.

Python and Bun reject unsupported schemes during construction. Go and
Rust surface configuration errors when sending a request. A transport
retry uses the same explicit proxy. Bun rejects an explicit proxy in
MOCK mode. Keep loopback fixtures out of system proxies as well.

## Build a SOCKS5 URL

Pass the original username and password once. These helpers encode reserved
characters and check the 255-byte limit on each field. Keep their output
private. Pass the resulting URL to the REST setting above.

| SDK | Helper |
| --- | --- |
| Python | `from vaidcord.network import socks5_proxy` then `endpoint = socks5_proxy(host, 1080, user, password)` |
| Rust | `let endpoint = vaidcord::network::socks5_proxy(host, 1080, user, password)?;` |
| Go | `endpoint, err := vaidcord.SOCKS5Proxy(host, 1080, user, password)` |
| Bun | `const endpoint = socks5Proxy(host, 1080, user, password);` from `vaidcord` |

## Shadowsocks and per-client DNS

From the repository root, install the shared native transport once with
`cargo install --locked --path tools/transport`. Put the resulting
`vaidcord-transport` executable on PATH. Ordinary HTTP and SOCKS connections
work without this executable.

The SDK starts one Rust process per network scope. It reads configuration
through a pipe and listens on an ephemeral loopback port with random SOCKS5
credentials. The returned URL belongs to that scope. Keep it open while
making requests. No separate Shadowsocks client or system DNS change is
required. The Rust process handles the encrypted TCP connection using
shadowsocks-rust. Use an AEAD server URI such as an AES-256-GCM SIP002 link
from your secret store. Plugins and Shadowsocks 2022 are unsupported.

All three settings are optional. Supply at least one.

- `hosts` maps exact destination names to IP addresses. It takes priority
  over DNS and preserves the hostname for HTTP and TLS verification.
- `dns` selects a resolver by IP and port, for example `127.0.0.1:5353`.
  DNS queries go directly to this resolver over ordinary UDP/TCP, outside
  the encrypted tunnel. Resolution errors stop the request. The setting
  also applies to a named Shadowsocks server.
- `shadowsocks` sets the upstream `ss://` URI. Without an explicit resolver
  or host match, the upstream resolves the destination. Without Shadowsocks,
  unmatched destinations use the selected DNS server or system resolver.

Use only trusted overrides. Do not pin an arbitrary CDN address indefinitely.
To use DNS alone, omit the Shadowsocks field. Pass `ss` from a secret store
in these examples. The `dns` value must point to a running resolver.

### Python

```python
from vaidcord.api_client import APIClient
from vaidcord.network import network

async with network(shadowsocks=ss, dns=dns) as proxy:
    api = APIClient(token, proxy=proxy)
    try:
        app = await api.get_bot_application_info()
    finally:
        await api.close()
```

### Rust

```rust
use vaidcord::{Client, Config, network::{Network, NetworkOptions}};

let net = Network::open(NetworkOptions {
    shadowsocks: Some(ss),
    dns: Some(dns),
    ..Default::default()
})?;
let api = Client::new(Config::new(token).with_proxy_url(net.proxy_url()));
let app = api.get_bot_application_info().await?;
```

### Go

```go
net, err := vaidcord.OpenNetwork(ctx, vaidcord.NetworkOptions{
    Shadowsocks: ss, DNS: dns,
})
if err != nil { return err }
defer net.Close()
api := vaidcord.NewClient(vaidcord.Config{Token: token, ProxyURL: net.ProxyURL}, nil)
app, err := api.GetBotApplicationInfo(ctx)
```

### TypeScript on Bun

```ts
import { Client, withNetwork } from "vaidcord";

const app = await withNetwork({ shadowsocks: ss, dns }, async proxyUrl => {
  const api = new Client("PROD", token, "1", {proxyUrl});
  return api.rest.getBotApplicationInfo();
});
```

For an isolated integration test, build the two executables using
`cargo build --locked --manifest-path tools/transport/Cargo.toml --bins --examples`
and run `uv run python ../mockcord/tests/network.py` from `vaidcord-py`.
The test uses a local DNS server and an encrypted fixture that checks
the target and original Host header without forwarding requests.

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
was used. Run the cross-language check from `vaidcord-py` with
`uv run python ../mockcord/tests/socks.py`. It checks SOCKS4, SOCKS4a, authenticated
SOCKS5 with a proxy-resolved hostname and a rejected SOCKS4 connection.
A separate listener catches any direct fallback. The test uses loopback
and synthetic credentials, with no connection to Discord.
