"""Run after building tools/transport and its fixture example."""

import asyncio
from instrument import instrument
import os
from pathlib import Path

from vaidcord.api_client import APIClient
from vaidcord.network import network

ROOT = Path(__file__).resolve().parents[2]
BIN = ROOT / "tools/transport/target/debug"


class DNS(asyncio.DatagramProtocol):
    """Answer only our fixture domain. Preserve the question's randomized case."""

    def connection_made(self, transport):
        self.transport = transport
        self.queries = []

    def datagram_received(self, data, addr):
        end = data.index(0, 12) + 1
        name = data[12:end].lower()
        self.queries.append(name)
        assert name == b"\x07fixture\x07example\x03net\x00"
        question = data[12 : end + 4]
        record = b""
        if question[-4:-2] == b"\0\x01":
            record = bytes.fromhex("c00c00010001000000100004c0000237")
        self.transport.sendto(
            data[:2]
            + b"\x81\x80\0\x01\0"
            + bytes([bool(record)])
            + bytes(4)
            + question
            + record,
            addr,
        )


async def check_direct():
    async def handle(reader, writer):
        head = await reader.readuntil(b"\r\n\r\n")
        assert b"host: fixture.invalid:" in head.lower()
        writer.write(b'HTTP/1.1 200 OK\r\nContent-Length: 11\r\n\r\n{"id":"88"}')
        await writer.drain()
        writer.close()

    server = await asyncio.start_server(handle, "127.0.0.1", 0)
    async with server, network(hosts={"fixture.invalid": "127.0.0.1"}) as proxy:
        api = APIClient(
            "local",
            proxy=proxy,
            base_url=f"http://fixture.invalid:{server.sockets[0].getsockname()[1]}/api",
        )
        try:
            assert (await api.get_bot_application_info())["id"] == "88"
        finally:
            await api.close()


async def main():
    os.environ["PATH"] = str(BIN) + os.pathsep + os.environ["PATH"]
    await check_direct()
    peer = await asyncio.create_subprocess_exec(
        BIN / "examples/fixture", stdout=asyncio.subprocess.PIPE
    )
    try:
        addr = (await peer.stdout.readline()).decode().strip()
        url = "ss://aes-256-gcm:fixture@" + addr
        os.environ["VAIDCORD_TEST_ENCRYPTED"] = url
        udp, resolver = await asyncio.get_running_loop().create_datagram_endpoint(
            DNS, local_addr=("127.0.0.1", 0)
        )
        try:
            async with network(
                shadowsocks=url, dns=f"127.0.0.1:{udp.get_extra_info('sockname')[1]}"
            ) as proxy:
                api = APIClient(
                    "local",
                    proxy=proxy,
                    base_url="http://fixture.example.net:8080/api",
                    max_attempts=1,
                )
                try:
                    assert (await api.get_bot_application_info())["id"] == "55"
                    assert resolver.queries
                finally:
                    await api.close()
        finally:
            udp.close()
        for lang, cmd in [
            ("ts", ["bun", "../mockcord/tests/network.ts"]),
            ("go", ["go", "test", "-count=1", "-run", "^TestNativeTransport$"]),
            (
                "rust",
                ["cargo", "test", "--locked", "--features", "proxy", "--test", "socks", "--", "native_transport"],
            ),
        ]:
            cmd = instrument(lang, cmd, "network")
            if cmd is None:
                continue
            child = await asyncio.create_subprocess_exec(
                *cmd, cwd=ROOT / ("vaidcord-" + lang)
            )
            assert await child.wait() == 0
        print("Shadowsocks, host overrides and original Host header OK in all SDKs")
    finally:
        if peer.returncode is None:
            peer.kill()
        await peer.wait()


asyncio.run(main())
