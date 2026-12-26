# Start offline. Only pass --live with a test channel and a consenting listener.
"""Check the voice path locally. Only --live connects to Discord."""

import argparse
import asyncio
import math
import os
import struct
import tempfile
import wave
from pathlib import Path

from vaidcord import Bot, GatewayIntent
from vaidcord.voice import (
    CallbackSink,
    VoiceConnection,
    VoiceFrame,
    VoiceGatewayConfig,
    create_voice_box,
    iter_opus_frames,
    opus,
)


def write_chime(path: Path) -> None:
    with wave.open(str(path), "wb") as output:
        output.setparams((1, 2, 48000, 0, "NONE", "NONE"))
        for frequency in (523.25, 659.25):
            samples = (
                4500
                * math.sin(2 * math.pi * frequency * i / 48000)
                * math.sin(math.pi * i / 19200) ** 2
                for i in range(19200)
            )
            output.writeframes(b"".join(struct.pack("<h", round(x)) for x in samples))


async def preflight(path: Path) -> None:
    """Encode a known signal and recover it through each preferred RTP mode."""
    import davey

    packets = [frame async for frame in iter_opus_frames(str(path))]
    if len(packets) != 40:
        raise RuntimeError(f"Expected 40 Opus frames, got {len(packets)}")
    print(f"Local codec OK. DAVE library supports v{davey.DAVE_PROTOCOL_VERSION}.")
    for mode in VoiceGatewayConfig().preferred_modes:
        box = create_voice_box(mode, os.urandom(32))
        decoder = opus.Decoder()
        pcm = bytearray()
        try:
            for i, packet in enumerate(packets):
                header = struct.pack(">BBHII", 0x80, 0x78, i, i * 960, 1)
                _, payload = box.open_packet(header + box.seal(header, packet, i))
                pcm.extend(decoder.decode(payload))
        finally:
            decoder.close()
        # Count rising zero crossings in the middle 200 ms of each note.
        left = memoryview(pcm).cast("h")[::2]
        if len(left) != 38400:
            raise RuntimeError(f"Unexpected decoded length for {mode}")
        for offset, expected in ((4800, 523), (24000, 659)):
            samples = left[offset : offset + 9600]
            hz = 5 * sum(
                a <= 0 < b for a, b in zip(samples[:-1], samples[1:], strict=True)
            )
            if abs(hz - expected) > 15 or max(samples) < 500:
                raise RuntimeError(
                    f"Expected {expected} Hz, recovered {hz} Hz for {mode}"
                )
        print(f"{mode}: 40 frames decoded, both notes verified.")


def target_id(key: str) -> int:
    value = os.environ.get(key, "")
    if (
        not value.isascii()
        or not value.isdecimal()
        or len(value) > 20
        or not 0 < int(value) < 2**64
    ):
        raise ValueError(f"Set {key} to a positive Discord ID")
    return int(value)


class NoIncomingAudio(RuntimeError):
    """The receive window closed without a decoded audio frame."""


async def check_inbound(call: VoiceConnection, seconds: float = 5) -> None:
    """Count decoded frames without retaining audio or identifying speakers."""
    decoded = 0

    def count(frame: VoiceFrame) -> None:
        nonlocal decoded
        if frame.pcm:
            decoded += 1

    print(f"Listening for {seconds:g} seconds. Make a short sound now.", flush=True)
    receiver = call.listen(CallbackSink(count))
    try:
        await asyncio.sleep(seconds)
    finally:
        await call.stop_listening()
    print(
        f"Decoded {decoded} incoming frames. Dropped {receiver.dropped_packets} packets."
    )
    if receiver.padded_packets:
        print(
            f"RTP padding: {receiver.padded_packets} packets, {receiver.padding_only_packets} padding-only."
        )
    if receiver.dropped_packets:
        print("Drop reasons:", dict(receiver.drop_reasons))
    print(f"UDP datagrams: {receiver.received_datagrams}. Opus silence: {receiver.silence_packets}.")
    if not decoded:
        if receiver.dropped_packets:
            hint = "Check the packet drop reasons above."
        elif not receiver.received_datagrams:
            hint = "No UDP datagrams reached the receiver. Check Discord speaking activity and UDP."
        elif receiver.silence_packets:
            hint = "Only Opus silence reached the decoder. Check microphone selection and mute."
        else:
            hint = "UDP arrived without decodable audio. Check Discord speaking activity."
        raise NoIncomingAudio(f"No audio decoded. {hint}")


async def live_check(
    path: Path,
    *,
    receive: bool = False,
    record: Path | None = None,
    speakers: tuple[int, ...] = (),
    seconds: int = 10,
) -> None:
    guild = target_id("VAIDCORD_VOICE_GUILD_ID")
    channel = target_id("VAIDCORD_VOICE_CHANNEL_ID")
    token = os.environ.get("DISCORD_BOT_TOKEN", "").strip()
    if not token:
        raise ValueError("Set DISCORD_BOT_TOKEN for --live")
    bot = Bot(
        token=token,
        intents=GatewayIntent.GUILDS | GatewayIntent.GUILD_VOICE_STATES,
        auto_sync_commands=False,
        trust_env=os.getenv("VAIDCORD_TRUST_ENV") == "1",
    )
    async with asyncio.TaskGroup() as tasks:
        tasks.create_task(bot.start())
        try:
            if not await bot.wait_until_ready(wait_timeout=30):
                raise TimeoutError("Discord did not send READY")
            print("Gateway READY. Checking target channel.")
            target = await bot.api_client.fetch_channel(channel)
            if (
                target.get("type") != 2
                or str(target.get("guild_id")) != str(guild)
                or str(target.get("id")) != str(channel)
            ):
                raise ValueError(
                    "Expected a regular voice channel in the configured guild"
                )
            async with bot.voice_channel(
                guild, channel, self_deaf=not receive and record is None
            ) as call:
                session = call.session_description
                if session is None:
                    raise RuntimeError("No voice session description")
                print(
                    f"Voice joined. Transport {session.mode}, DAVE v{session.dave_protocol_version}."
                )
                count = await call.play_file(str(path))
                if count != 40:
                    raise RuntimeError(f"Expected 40 sent frames, got {count}")
                print(
                    "Sent 40 frames. Ask the listener whether both notes were audible."
                )
                if record is not None:
                    print(
                        f"Recording selected speakers for {seconds} seconds. Speak now.",
                        flush=True,
                    )
                    files = await call.record_wav(
                        record, user_ids=speakers, seconds=seconds
                    )
                    if not files:
                        raise RuntimeError(
                            "No selected speaker decoded. Check user IDs and microphone."
                        )
                    for file in files:
                        print(f"Saved {file}")
                elif receive:
                    await check_inbound(call, seconds=seconds)
            print("Voice disconnected locally.")
        finally:
            await bot.stop()


async def main(
    live: bool = False,
    *,
    receive: bool = False,
    record: Path | None = None,
    speakers: tuple[int, ...] = (),
    seconds: int = 10,
) -> None:
    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / "chime.wav"
        write_chime(path)
        async with asyncio.timeout(15):
            await preflight(path)
        if live:
            async with asyncio.timeout(90):
                try:
                    await live_check(
                        path,
                        receive=receive,
                        record=record,
                        speakers=speakers,
                        seconds=seconds,
                    )
                except* NoIncomingAudio as errors:
                    raise SystemExit(str(errors.exceptions[0])) from None
                except* ConnectionRefusedError as errors:
                    raise SystemExit(
                        "Connection refused. Check the network path to Discord. "
                        "Voice needs outbound UDP even when HTTPS and WSS work."
                    ) from errors
        else:
            print("Offline check complete. No Discord connection.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--live", action="store_true", help="Join the configured voice channel once"
    )
    parser.add_argument(
        "--receive",
        action="store_true",
        help="Count decoded frames (default 5 seconds) with participants' consent",
    )
    parser.add_argument(
        "--record", type=Path, help="Save WAV files under this directory"
    )
    parser.add_argument(
        "--speaker", type=int, action="append", help="Consenting user ID (repeatable)"
    )
    parser.add_argument(
        "--seconds", type=int, help="Receive or recording duration in seconds (1 to 60)"
    )
    args = parser.parse_args()
    if args.record is not None:
        if (
            not args.live
            or args.receive
            or not args.speaker
            or any(uid <= 0 for uid in args.speaker)
        ):
            parser.error(
                "--record requires --live and at least one positive --speaker ID, without --receive"
            )
    elif args.speaker:
        parser.error("--speaker requires --record")
    if args.seconds is not None:
        if not args.receive and args.record is None:
            parser.error("--seconds requires --receive or --record")
        if not 1 <= args.seconds <= 60:
            parser.error("--seconds must be between 1 and 60")
    if args.receive and not args.live:
        parser.error("--receive requires --live")
    asyncio.run(
        main(
            args.live,
            receive=args.receive,
            record=args.record,
            speakers=tuple(args.speaker or ()),
            seconds=args.seconds or (5 if args.receive else 10),
        )
    )
