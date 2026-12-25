export interface NetworkOptions {
  shadowsocks?: string;
  dns?: string;
  hosts?: Record<string, string>;
  binary?: string;
}

/** The generated proxy URL is private and valid only inside the callback. */
export async function withNetwork<T>(
  {binary = "vaidcord-transport", ...options}: NetworkOptions,
  run: (proxyUrl: string) => Promise<T>,
): Promise<T> {
  const proc = Bun.spawn([binary], {stdin: "pipe", stdout: "pipe", stderr: "inherit"});
  try {
    proc.stdin.write(JSON.stringify(options) + "\n");
    await proc.stdin.flush();
    const reader = proc.stdout.getReader();
    let url = "";
    while (!url.includes("\n")) {
      const chunk = await reader.read();
      if (chunk.done) throw Error("VaidCord transport failed to start");
      url += new TextDecoder().decode(chunk.value);
    }
    if (!url.startsWith("socks5://via:")) throw Error("Invalid transport endpoint");
    return await run(url.trim());
  } finally {
    proc.stdin.end();
    await proc.exited;
  }
}

/** Encode raw SOCKS5 credentials. Treat the returned URL as a secret. */
export function socks5Proxy(host: string, port: number, username: string, password: string): string {
  if (!host || /[/@?#]/.test(host) || !Number.isInteger(port) || port < 1 || port > 65535)
    throw Error("Invalid SOCKS5 address");
  for (const field of [username, password]) {
    if (!field || Buffer.byteLength(field) > 255) throw Error("Expected 1–255 bytes per SOCKS5 field");
  }
  const address = host.includes(":") ? "[" + host + "]" : host;
  return "socks5://" + encodeURIComponent(username) + ":" + encodeURIComponent(password) + "@" + address + ":" + port;
}
