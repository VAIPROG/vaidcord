"""Scope a private native DNS / Shadowsocks transport to an async block."""

import asyncio
import json
from collections.abc import AsyncIterator, Mapping
from contextlib import asynccontextmanager


@asynccontextmanager
async def network(
    *,
    shadowsocks: str | None = None,
    dns: str | None = None,
    hosts: Mapping[str, str] | None = None,
    binary: str = "vaidcord-transport",
) -> AsyncIterator[str]:
    """Yield a temporary URL for APIClient(proxy=...). Close the client before exiting."""
    config = json.dumps({"shadowsocks": shadowsocks, "dns": dns, "hosts": dict(hosts or {})})
    proc = await asyncio.create_subprocess_exec(
        binary, stdin=asyncio.subprocess.PIPE, stdout=asyncio.subprocess.PIPE
    )
    assert proc.stdin and proc.stdout
    try:
        proc.stdin.write((config + "\n").encode())
        await proc.stdin.drain()
        endpoint = (await asyncio.wait_for(proc.stdout.readline(), 12)).decode().strip()
        if not endpoint.startswith("socks5://via:"):
            raise RuntimeError("VaidCord transport failed to start")
        yield endpoint
    finally:
        proc.stdin.close()
        try:
            await asyncio.wait_for(proc.wait(), 2)
        except TimeoutError:
            proc.kill()
            await proc.wait()


def socks5_proxy(host: str, port: int, username: str, password: str) -> str:
    """Encode raw SOCKS5 credentials. Treat the return value as a secret."""
    from urllib.parse import quote

    if not host or any(c in host for c in "/@?#") or not 0 < port <= 65535:
        raise ValueError("Invalid SOCKS5 address")
    if not all(1 <= len(v.encode()) <= 255 for v in (username, password)):
        raise ValueError("SOCKS5 credentials require 1–255 bytes per field")
    if ":" in host:
        host = f"[{host}]"
    return f"socks5://{quote(username, safe='')}:{quote(password, safe='')}@{host}:{port}"
