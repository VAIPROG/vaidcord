import { lookup } from "node:dns/promises";
import { connect } from "node:tls";
import { SocksClient } from "socks";
// Bun 1.4.4 maps bare "undici" to a shim that ignores the custom dispatcher.
import { Agent, request, type Dispatcher } from "undici/index.js";

// Keep the destination hostname for TLS even when SOCKS4 needs an IPv4 address.
export function socksTransport(proxy: URL) {
  const v4 = proxy.protocol === "socks4:";
  const dispatcher = new Agent({
    connect(options, done) {
      const failed = () => done(new Error("SOCKS connection failed"), null);
      const open = async () => {
        const host = options.hostname;
        const destination = v4 ? (await lookup(host, {family: 4})).address : host;
        const {socket} = await SocksClient.createConnection({
          proxy: {
            host: proxy.hostname.replace(/^\[|\]$/g, ""), port: Number(proxy.port),
            type: proxy.protocol.startsWith("socks4") ? 4 : 5,
            userId: decodeURIComponent(proxy.username), password: decodeURIComponent(proxy.password),
          },
          command: "connect", timeout: 10000,
          destination: {host: destination, port: Number(options.port || 443)},
        });
        if (options.protocol !== "https:") return done(null, socket);
        const tls = connect({socket, servername: host, rejectUnauthorized: true});
        tls.setTimeout(10000, () => tls.destroy(new Error("TLS timeout")));
        tls.once("error", failed);
        tls.once("secureConnect", () => {
          tls.removeListener("error", failed);
          tls.setTimeout(0);
          done(null, tls);
        });
      };
      open().catch(failed);
    },
  });
  return async (url: string, init: RequestInit): Promise<Response> => {
    const req = new Request(url, init);
    const body = req.body ? Buffer.from(await req.arrayBuffer()) : undefined;
    const res = await request(url, {
      dispatcher, method: req.method as Dispatcher.HttpMethod,
      headers: Object.fromEntries(req.headers), body, signal: req.signal,
    });
    const headers = new Headers();
    for (const [key, value] of Object.entries(res.headers)) {
      if (value !== undefined) headers.set(key, String(value));
    }
    const bytes = await res.body.arrayBuffer();
    return new Response(bytes.byteLength ? bytes : null, {status: res.statusCode, headers});
  };
}
