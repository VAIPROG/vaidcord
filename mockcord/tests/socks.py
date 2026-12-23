"""Exercise each SDK against a local SOCKS peer. No forwarding or external DNS."""

import asyncio
from instrument import instrument
import os
import sys
from pathlib import Path

from vaidcord.api_client import APIClient
from vaidcord.network import socks5_proxy

ROOT = Path(__file__).resolve().parents[2]


async def main():
    seen = []
    direct = []

    async def trap(reader, writer):
        direct.append(True)
        writer.close()

    guard = await asyncio.start_server(trap, "127.0.0.1", 0)
    blocked = guard.sockets[0].getsockname()[1]
    os.environ["VAIDCORD_TEST_BLOCKED"] = str(blocked)
    errors = []

    async def peer(reader, writer):
        read = reader.readexactly
        try:
            version = (await read(1))[0]
            if version == 4:
                data = await read(8)
                if data[1:3] == blocked.to_bytes(2, "big"):
                    seen.append("denied")
                    writer.write(bytes([0, 91]) + bytes(6))
                    await writer.drain()
                    return
                if data[3:6] == bytes(3):
                    assert data[6] and await read(16) == b"fixture.invalid\0"
                    version = "4a"
                else:
                    assert data == bytes([1, 31, 144, 127, 0, 0, 1, 0])
                writer.write(bytes([0, 90]) + bytes(6))
            else:
                assert version == 5
                assert 2 in await read((await read(1))[0])
                writer.write(bytes([5, 2]))
                assert await read(11) == b"\x01\x04test\x04p@:/"
                writer.write(bytes([1, 0]))
                assert await read(5) == bytes([5, 1, 0, 3, 15])
                assert await read(17) == b"fixture.invalid\x1f\x90"
                writer.write(bytes([5, 0, 0, 1]) + bytes(6))
            head = await reader.readuntil(b"\r\n\r\n")
            assert head.startswith(b"GET /api/v10/oauth2/applications/@me HTTP/1.1")
            assert b"proxy-authorization" not in head.lower()
            seen.append(version)
            writer.write(
                b'HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 11\r\n\r\n{"id":"42"}'
            )
            await writer.drain()
        except Exception as exc:
            errors.append(exc)
            import traceback

            traceback.print_exc()
            print("Protocol error", repr(exc), flush=True)
        finally:
            writer.close()

    server = await asyncio.start_server(peer, "127.0.0.1", 0)
    async with server, guard:
        port = str(server.sockets[0].getsockname()[1])
        os.environ["VAIDCORD_TEST_SOCKS_PORT"] = port
        for name, cmd in [
            ("py", []),
            ("go", ["go", "test", "-count=1", "-run", "^TestSocksREST$"]),
            ("ts", ["bun", "../mockcord/tests/socks.ts"]),
            ("rust", ["cargo", "test", "--locked", "--features", "proxy", "--test", "socks"]),
        ]:
            cmd = instrument(name, cmd, "socks")
            if cmd is None:
                continue
            if sys.argv[1:] and name not in sys.argv[1:]:
                continue
            seen.clear()
            if cmd:
                proc = await asyncio.create_subprocess_exec(
                    *cmd, cwd=ROOT / ("vaidcord-" + name)
                )
                assert await proc.wait() == 0
            else:
                for scheme, host in [
                    ("socks4://", "127.0.0.1"),
                    ("socks4a://", "fixture.invalid"),
                    ("socks5", "fixture.invalid"),
                ]:
                    client = APIClient(
                        "local",
                        proxy=socks5_proxy("127.0.0.1", int(port), "test", "p@:/")
                        if scheme == "socks5"
                        else scheme + "127.0.0.1:" + port,
                        base_url=f"http://{host}:8080/api",
                        max_attempts=1,
                    )
                    try:
                        assert (await client.get_bot_application_info())["id"] == "42"
                    finally:
                        await client.close()
                client = APIClient(
                    "local",
                    proxy="socks4://127.0.0.1:" + port,
                    base_url=f"http://127.0.0.1:{blocked}/api",
                    max_attempts=1,
                )
                try:
                    await client.get_bot_application_info()
                except Exception:
                    pass
                else:
                    raise AssertionError("Rejected CONNECT succeeded")
                finally:
                    await client.close()
            assert seen[:3] == [4, "4a", 5] and set(seen[3:]) == {"denied"}, seen
            assert not errors and not direct, (errors, direct)
            print(name, "SOCKS4, SOCKS4a and authenticated SOCKS5 OK", flush=True)


asyncio.run(main())
