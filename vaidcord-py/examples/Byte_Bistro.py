"""Run locally with uv run --extra examples python examples/Byte_Bistro.py."""

import asyncio
import os

import humanize

from vaidcord import Dispatcher, MockCord

app = Dispatcher()
CASES = [("!size 1500", "1.5 kB")]


@app.command("size")
async def convert(message):
    value = message.content.partition(" ")[2].strip()
    result = (
        humanize.naturalsize(int(value))
        if value.isdecimal() and len(value) < 16
        else "Send a byte count"
    )
    await message.answer(result or "Try !size 1500", allowed_mentions={"parse": []})


async def main():
    async with MockCord(os.getenv("MOCKCORD_BIN", "mockcord")) as api:
        for text, expected in CASES:
            reply = await api.ask(text, dispatcher=app, expected=expected)
            print(text, "→", reply["content"])


if __name__ == "__main__":
    asyncio.run(main())
