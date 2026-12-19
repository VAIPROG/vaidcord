# Use --serve to inspect the signup in a browser instead of exiting after the test.
"""Run with a fresh MockCord process. Use --serve for the local Gateway and inspector."""

import argparse
import asyncio
import os

from vaidcord import Dispatcher, StatesGroup
from vaidcord.fsm import FSMContext
from vaidcord.mock import MockCord, MockCordClient
from vaidcord.types import Message

Signup = StatesGroup.create("Signup", "name", "confirm")
mock = MockCord(os.getenv("MOCKCORD_BIN", "mockcord"))


def build_app() -> Dispatcher:
    app = Dispatcher()

    @app.command("join")
    async def start(message: Message, fsm: FSMContext) -> None:
        await fsm.clear()
        await fsm.advance(Signup)
        await message.reply("Your name?")

    @app.on_message_state(Signup.name)
    async def name(message: Message, fsm: FSMContext) -> None:
        await fsm.capture(Signup, message.content)
        await message.answer("Type yes to confirm or back to change your name.")

    @app.on_message_state(Signup.confirm)
    async def confirm(message: Message, fsm: FSMContext) -> None:
        match message.content.casefold():
            case "back":
                await fsm.rewind(Signup)
                await message.answer("Your name?")
            case "yes":
                data = await fsm.finish()
                await message.answer(f"Welcome {data['name']}")
            case _:
                await message.answer("Choose yes or back.")

    return app


@mock.dispatch
async def demo(api: MockCordClient) -> None:
    app = build_app()
    for text in ("!join", "Lu", "back", "Luna", "yes"):
        await api.feed_message(app, 124, 42, text)
    rows = await api.list_messages(124)
    for row in reversed(rows):
        print(row["author"]["username"], "→", row["content"])
    assert rows[0]["content"] == "Welcome Luna"


@mock.dispatch
async def serve(api: MockCordClient) -> None:
    app = build_app()
    api.inspect_fsm(app)
    await api.set_profile(2, username="Luna")
    await api.set_profile(42, username="Kai")
    print("Open http://127.0.0.1:18081 and select Scenario", flush=True)
    await app.start_polling(api.bot())


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--serve", action="store_true")
    asyncio.run(serve() if parser.parse_args().serve else demo())
