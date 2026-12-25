"""Try !echo hello locally. Pass --live only to connect to Discord."""

import argparse
import asyncio
import os

from vaidcord import Bot, Dispatcher, Intents, MessageGuard, MockCord

app = Dispatcher()
app.add_middleware(MessageGuard())


@app.command("echo")
async def echo(message):
    text = message.content.partition(" ")[2].strip()
    await message.answer(text or "Try !echo hello", allowed_mentions={"parse": []})


async def main(live):
    if live:
        bot = Bot(
            token=os.environ["DISCORD_BOT_TOKEN"], intents=Intents.text_commands()
        )
        await app.start_polling(bot)
        return
    async with MockCord(os.getenv("MOCKCORD_BIN", "mockcord")) as api:
        reply = await api.ask("!echo hello", dispatcher=app, expected="hello")
        print(reply["content"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--live", action="store_true")
    asyncio.run(main(parser.parse_args().live))
