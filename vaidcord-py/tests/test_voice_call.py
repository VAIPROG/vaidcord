"""A guild command, two independent MLS participants and real loopback media."""

import asyncio
import json
import math
import shutil
import socket
import struct
import wave

import aiohttp
import pytest
from aiohttp import web
from aiohttp.test_utils import TestServer
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec

from vaidcord import Bot
from vaidcord.voice import CallbackSink, VoiceServerUpdate, create_voice_box, opus

pytestmark = pytest.mark.asyncio


def vector(data):
    """MLS variable length vector for a small test message."""
    size = len(data)
    return (bytes([size]) if size < 64 else struct.pack(">H", 0x4000 | size)) + data


def proposal(key, channel, package):
    # RFC 9420 external Add proposal signed by the local voice server.
    content = (
        vector(struct.pack(">Q", channel))
        + struct.pack(">QBIBBH", 0, 2, 0, 0, 2, 1)
        + package
    )
    tbs = b"\0\1\0\1" + content
    signature = key.sign(
        vector(b"MLS 1.0 FramedContentTBS") + vector(tbs), ec.ECDSA(hashes.SHA256())
    )
    return vector(tbs + vector(signature))


class MainGateway:
    closed = False
    close_code = None

    def __init__(self):
        self.events = asyncio.Queue()
        self.channels = []
        self.emit(
            "INTERACTION_CREATE",
            {"id": "123", "type": 2, "guild_id": "10", "data": {"name": "tone"}},
        )

    def emit(self, name, data):
        self.events.put_nowait(json.dumps({"op": 0, "t": name, "d": data}))

    def __aiter__(self):
        return self

    async def __anext__(self):
        data = await self.events.get()
        if data is None:
            raise StopAsyncIteration
        return aiohttp.WSMessage(aiohttp.WSMsgType.TEXT, data, "")

    async def send_json(self, payload):
        assert payload["op"] == 4
        channel = payload["d"]["channel_id"]
        self.channels.append(channel)
        if channel is None:
            self.events.put_nowait(None)
            return
        for user, target in [("31", "20"), ("30", "19"), ("30", "20")]:
            self.emit(
                "VOICE_STATE_UPDATE",
                {
                    "guild_id": "10",
                    "user_id": user,
                    "channel_id": target,
                    "session_id": user + target,
                },
            )
        for endpoint in (None, "local"):
            self.emit(
                "VOICE_SERVER_UPDATE",
                {"guild_id": "10", "endpoint": endpoint, "token": "test"},
            )

    async def close(self):
        self.closed = True


@pytest.mark.parametrize(
    "mode", ["aead_aes256_gcm_rtpsize", "aead_xchacha20_poly1305_rtpsize"]
)
@pytest.mark.skipif(
    not shutil.which("ffmpeg") or not opus.is_loaded(),
    reason="requires FFmpeg and libopus",
)
async def test_call_from_command(tmp_path, monkeypatch, mode):
    davey = pytest.importorskip("davey")
    loop = asyncio.get_running_loop()
    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    sock.bind(("127.0.0.1", 0))
    sock.setblocking(False)
    bot = Bot(token="test")
    bot._user = bot._parse_user({"id": "30"})
    main = MainGateway()
    bot.runtime._ws = main
    peer = davey.DaveSession(1, 31, 20)
    key = ec.generate_private_key(ec.SECP256R1())
    public = key.public_key().public_bytes(
        serialization.Encoding.X962, serialization.PublicFormat.UncompressedPoint
    )
    sender = vector(public) + b"\0\1\1\0"
    peer.set_external_sender(sender)
    box = create_voice_box(mode, bytes(range(32)))
    received = asyncio.Queue()
    speaking = []
    tone = tmp_path / "tone.wav"
    pcm = b"".join(
        struct.pack("<hh", *([int(9000 * math.sin(i / 8))] * 2)) for i in range(1920)
    )
    with wave.open(str(tone), "wb") as wav:
        wav.setparams((2, 2, 48000, 0, "NONE", "NONE"))
        wav.writeframes(pcm)

    async def gateway(request):
        ws = web.WebSocketResponse()
        await ws.prepare(request)
        identify = await ws.receive_json()
        assert identify["d"]["session_id"] == "3020"
        assert identify["d"]["max_dave_protocol_version"] == 1
        await ws.send_json({"op": 8, "d": {"heartbeat_interval": 30000}})
        await ws.send_json(
            {
                "op": 2,
                "d": {
                    "ssrc": 55,
                    "ip": "127.0.0.1",
                    "port": sock.getsockname()[1],
                    "modes": [mode],
                },
            }
        )
        discovery, address = await loop.sock_recvfrom(sock, 100)
        assert discovery[:8] == struct.pack(">HHI", 1, 70, 55)
        await loop.sock_sendto(
            sock, struct.pack(">HHI64sH", 2, 70, 55, b"127.0.0.1", address[1]), address
        )
        async for msg in ws:
            if msg.type == aiohttp.WSMsgType.BINARY:
                assert msg.data[0] == 26
                result = peer.process_proposals(
                    davey.ProposalsOperationType.append, proposal(key, 20, msg.data[1:])
                )
                peer.process_commit(result.commit)
                peer.prepare_transition(0, 1)
                await ws.send_bytes(struct.pack(">HB", 4, 25) + sender)
                await ws.send_bytes(struct.pack(">HBH", 5, 30, 7) + result.welcome)
                continue
            event = msg.json()
            if event["op"] == 1:
                assert event["d"]["data"]["port"] == address[1]
                await ws.send_json(
                    {
                        "op": 4,
                        "d": {
                            "mode": mode,
                            "secret_key": list(range(32)),
                            "dave_protocol_version": 1,
                        },
                    }
                )
            elif event["op"] == 3:
                await ws.send_json({"op": 6, "d": {}})
            elif event["op"] == 23:
                assert event["d"]["transition_id"] == 7
                await ws.send_json({"op": 22, "d": {"transition_id": 7}})
                await ws.send_json(
                    {"op": 5, "d": {"user_id": "31", "ssrc": 77, "speaking": 1}}
                )
                remote.set_result(address)
            elif event["op"] == 5:
                speaking.append(event["d"]["speaking"])
        return ws

    remote = loop.create_future()

    @bot.slash_command("tone")
    async def tone_command(ctx):
        async with bot.voice_channel(10, 20) as call:
            mapped = asyncio.Event()
            call.on_speaking(lambda *_: mapped.set())
            receiver = call.listen(CallbackSink(received.put_nowait))
            address = await remote
            if call.ssrc_to_user(77) is None:
                await mapped.wait()
            # Transport-authenticated audio without DAVE must still be rejected.
            raw = opus.Encoder().encode(pcm[:3840])
            audio = peer.encrypt_opus(raw)
            padding = bytes(15) + b"\x10"
            for seq, (flags, payload) in enumerate(
                [(0x80, raw), (0xA0, padding), (0xA0, audio + padding), (0x80, peer.encrypt_opus(raw))],
                start=1,
            ):
                header = struct.pack(">BBHII", flags, 120, seq, seq * 960, 77)
                await loop.sock_sendto(sock, header + box.seal(header, payload, seq + 10), address)
            frame = await received.get()
            assert frame.sequence == 3
            assert (await received.get()).sequence == 4
            assert receiver.dropped_packets == 1
            assert receiver.drop_reasons == {"dave_unencrypted": 1}
            assert receiver.padded_packets == 2
            assert receiver.padding_only_packets == 1
            assert frame.user_id == 31 and len(frame.pcm) == 3840 and any(frame.pcm)
            assert await call.play_file(str(tone)) == 2

    app = web.Application()
    app.router.add_get("/", gateway)
    try:
        async with TestServer(app) as server, asyncio.timeout(8):
            url = str(server.make_url("/")).replace("http://", "ws://")
            monkeypatch.setattr(
                VoiceServerUpdate, "websocket_url", property(lambda self: url)
            )
            await bot.runtime.run()
            assert not bot.voice.connections
            assert main.channels == ["20", None]
            assert speaking == [1, 0]
            decoder = opus.Decoder()
            for i in range(7):
                packet, _ = await loop.sock_recvfrom(sock, 4096)
                header, encrypted = box.open_packet(packet)
                assert header.ssrc == 55
                assert header.timestamp == i * 960
                if i < 2:
                    decoded = peer.decrypt(30, davey.MediaType.audio, encrypted)
                    assert any(decoder.decode(decoded))
                else:
                    assert encrypted == opus.SILENCE_FRAME
    finally:
        sock.close()
        await bot.stop()


async def test_join_timeout_and_competing_request():
    bot = Bot(token="test")
    bot._user = bot._parse_user({"id": "30"})
    started = asyncio.Event()
    channels = []

    async def send(payload):
        channels.append(payload["d"]["channel_id"])
        started.set()

    bot.runtime.send_payload = send
    task = asyncio.create_task(bot.join_voice_channel(10, 20, wait_timeout=0.1))
    await started.wait()
    with pytest.raises(RuntimeError, match="Already joining"):
        await bot.join_voice_channel(10, 21)
    bot.voice.handle_gateway_event(
        "VOICE_SERVER_UPDATE", {"guild_id": "10", "endpoint": "test", "token": "test"}
    )
    for user, channel in [("31", "20"), ("30", "21")]:
        bot.voice.handle_gateway_event(
            "VOICE_STATE_UPDATE",
            {
                "guild_id": "10",
                "channel_id": channel,
                "user_id": user,
                "session_id": "wrong",
            },
        )
    with pytest.raises(TimeoutError):
        await task
    assert channels == ["20", None]
    assert not bot.voice.connections
    await bot.stop()


async def test_play_sound_leaves_on_file_error():
    from unittest.mock import AsyncMock

    bot = Bot(token="test")
    call = AsyncMock()
    call.play_file.side_effect = FileNotFoundError
    bot.join_voice_channel = AsyncMock(return_value=call)
    with pytest.raises(FileNotFoundError):
        await bot.play_sound(10, 20, "missing.wav")
    call.disconnect.assert_awaited_once()
    await bot.stop()


async def test_native_proposals_and_recovery():
    davey = pytest.importorskip("davey")
    from vaidcord.voice.dave.errors import DavePayloadError
    from vaidcord.voice.dave.native import NativeDaveController

    sent = []
    controller = NativeDaveController(30, 20, lambda _: 31, sent.append)
    controller.handle_session_description({"dave_protocol_version": 1})
    assert sent.pop().data[0] == 26
    with pytest.raises(DavePayloadError):
        controller.encrypt_frame(ssrc=55, frame=b"hello")
    key = ec.generate_private_key(ec.SECP256R1())
    public = key.public_key().public_bytes(
        serialization.Encoding.X962, serialization.PublicFormat.UncompressedPoint
    )
    sender = vector(public) + b"\0\1\1\0"
    controller.handle_gateway_payload(25, {"binary": sender})
    peer = davey.DaveSession(1, 31, 20)
    peer.set_external_sender(sender)
    package = peer.get_serialized_key_package()
    controller.handle_gateway_payload(
        27, {"binary": b"\0" + proposal(key, 20, package)}
    )
    response = sent.pop()
    assert response.op == 28 and response.data[0] == 28
    controller.handle_gateway_payload(29, {"binary": b"\0\x05invalid"})
    assert [p.op for p in sent] == [31, 26]
    assert sent[0].data == {"transition_id": 5}
    assert not controller.keys.is_set()


async def test_play_files_counts_only_completed_tracks():
    from unittest.mock import AsyncMock, call

    from vaidcord.voice import VoiceConnection

    connection = AsyncMock(spec=VoiceConnection)
    connection.play_file.side_effect = [3, 5, FileNotFoundError]
    assert await VoiceConnection.play_files(connection, "a", "b") == 8
    with pytest.raises(FileNotFoundError):
        await VoiceConnection.play_files(connection, "missing", "never")
    assert connection.play_file.await_args_list == [call("a"), call("b"), call("missing")]


async def test_audio_decorator_and_mute():
    from types import SimpleNamespace
    from unittest.mock import AsyncMock, Mock

    from vaidcord.voice.connection import VoiceConnection

    send = AsyncMock()
    call = SimpleNamespace(
        is_connected=True, guild_id=10, listen=Mock(),
        state=SimpleNamespace(channel_id=20, raw_data={"self_deaf": True}),
        bot=SimpleNamespace(runtime=SimpleNamespace(send_payload=send)),
    )
    for muted in (True, False):
        await VoiceConnection.set_muted(call, muted)
        send.assert_awaited_with({"op": 4, "d": {
            "guild_id": "10", "channel_id": "20", "self_mute": muted, "self_deaf": True,
        }})

    received = []

    @VoiceConnection.on_audio(call, 31)
    def audio(frame):
        received.append(frame.user_id)

    sink = call.listen.call_args.args[0]
    for user in (None, 30, 31):
        sink.write(SimpleNamespace(user_id=user))
    assert received == [31]
