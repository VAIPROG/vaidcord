"""Run locally with uv run --extra examples python examples/Emoji_Translator.py."""

import asyncio
import os

import emoji

from vaidcord import Dispatcher, MockCord

app = Dispatcher()
CASES = [("!emoji :rocket:", "🚀")]


@app.command("emoji")
async def convert(message):
    value = message.content.partition(" ")[2].strip()
    result = emoji.emojize(value)
    await message.answer(
        result or "Try !emoji :rocket:", allowed_mentions={"parse": []}
    )


async def main():
    async with MockCord(os.getenv("MOCKCORD_BIN", "mockcord")) as api:
        for text, expected in CASES:
            reply = await api.ask(text, dispatcher=app, expected=expected)
            print(text, "→", reply["content"])


if __name__ == "__main__":
    asyncio.run(main())
