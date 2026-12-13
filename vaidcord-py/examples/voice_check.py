"""Join the configured test channel, play a two-note chime and leave."""

import asyncio
import math
import os
import struct
import tempfile
import wave
from pathlib import Path

from vaidcord import Bot


def write_chime(path: Path) -> None:
    with wave.open(str(path), "wb") as output:
        output.setparams((1, 2, 48000, 0, "NONE", "NONE"))
        for frequency in (523.25, 659.25):
            samples = (
                4500 * math.sin(2 * math.pi * frequency * i / 48000)
                * math.sin(math.pi * i / 19200) ** 2
                for i in range(19200)
            )
            output.writeframes(b"".join(struct.pack("<h", round(x)) for x in samples))


async def main() -> None:
    guild = int(os.environ["VAIDCORD_VOICE_GUILD_ID"])
    channel = int(os.environ["VAIDCORD_VOICE_CHANNEL_ID"])
    bot = Bot(token=os.environ["DISCORD_BOT_TOKEN"])
    async with asyncio.TaskGroup() as tasks:
        tasks.create_task(bot.start())
        try:
            if not await bot.wait_until_ready(wait_timeout=30):
                raise TimeoutError("Discord did not send READY")
            with tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / "chime.wav"
                write_chime(path)
                count = await bot.play_sound(guild, channel, str(path))
                print(f"Sent {count} audio frames. Did you hear two notes?")
        finally:
            await bot.stop()


if __name__ == "__main__":
    asyncio.run(main())
