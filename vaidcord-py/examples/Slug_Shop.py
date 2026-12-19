"""Run locally with uv run --extra examples python examples/Slug_Shop.py."""

import asyncio
import os

import slugify

from vaidcord import Dispatcher, MockCord

app = Dispatcher()
CASES = [("!slug Game Night!", "game-night")]


@app.command("slug")
async def convert(message):
    value = message.content.partition(" ")[2].strip()
    result = slugify.slugify(value)
    await message.answer(
        result or "Try !slug Game Night!", allowed_mentions={"parse": []}
    )


async def main():
    async with MockCord(os.getenv("MOCKCORD_BIN", "mockcord")) as api:
        for text, expected in CASES:
            reply = await api.ask(text, dispatcher=app, expected=expected)
            print(text, "→", reply["content"])


if __name__ == "__main__":
    asyncio.run(main())
