import argparse
import asyncio
import os

from vaidcord import Bot, MockCord
from vaidcord.bot import GatewayIntent

from . import build_app


async def main(live: bool) -> None:
    app = build_app()
    if live:
        intents = GatewayIntent.default() | GatewayIntent.MESSAGE_CONTENT
        bot = Bot(token=os.environ["DISCORD_BOT_TOKEN"], intents=int(intents))
        await app.start_polling(bot)
        return

    async with MockCord(os.getenv("MOCKCORD_BIN", "mockcord")) as api:
        for text, expected in [
            ("!join", "You're in!"),
            ("!rsvp", "Already on the list."),
            ("!count", "Attending: 1"),
            ("!leave", "See you next time!"),
            ("!count", "Attending: 0"),
        ]:
            reply = await api.ask(text, dispatcher=app, expected=expected)
            print(text, "→", reply["content"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--live", action="store_true")
    asyncio.run(main(parser.parse_args().live))
