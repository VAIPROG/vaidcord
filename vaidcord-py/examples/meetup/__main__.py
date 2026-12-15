import argparse
import asyncio
import os
from dataclasses import replace
from unittest.mock import AsyncMock

from vaidcord import Bot, create_mock_event
from vaidcord.bot import GatewayIntent

from . import build_app


async def main(live: bool) -> None:
    app = build_app()
    if live:
        intents = GatewayIntent.default() | GatewayIntent.MESSAGE_CONTENT
        bot = Bot(token=os.environ["DISCORD_BOT_TOKEN"], intents=int(intents))
        await app.start_polling(bot)
        return

    for text in ("!join", "!rsvp", "!count", "!leave", "!count"):
        event = create_mock_event(content=text)
        bot = AsyncMock(spec=Bot)
        event.message = replace(event.message, bot=bot)
        await app.feed_event(event)
        print(text, "→", bot.reply.await_args.args[2])


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--live", action="store_true")
    asyncio.run(main(parser.parse_args().live))
