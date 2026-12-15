"""Run with a fresh MockCord process. The example never opens a Gateway."""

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
        await fsm.update_data(name=message.content)
        await fsm.advance(Signup)
        await message.answer("Type yes to confirm or back to change your name.")

    @app.on_message_state(Signup.confirm)
    async def confirm(message: Message, fsm: FSMContext) -> None:
        match message.content.casefold():
            case "back":
                await fsm.rewind(Signup)
                await message.answer("Your name?")
            case "yes":
                data = await fsm.get_data()
                await message.answer(f"Welcome {data['name']}")
                await fsm.clear()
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


if __name__ == "__main__":
    asyncio.run(demo())
