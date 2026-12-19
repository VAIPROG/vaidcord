import asyncio
import json
from pathlib import Path

from vaidcord import Dispatcher, MockCordClient

from .desk import Desk

app = Dispatcher()
desk = Desk()


@app.command("report")
@app.command("close")
@app.command("queue")
async def handle(message):
    await message.answer(desk.reply(int(message.author.id), message.content))


async def main(cases):
    api = MockCordClient()
    try:
        room = await api.create_channel("mod-desk")
        try:
            for user, command, expected in cases:
                sent = await api.ask(
                    command, channel_id=room, user_id=int(user), dispatcher=app
                )
                print(user, command, "→", sent["content"])
                assert sent["content"] == expected
        finally:
            await api.delete_channel(room)
    finally:
        await api.close()


if __name__ == "__main__":
    fixture = Path(__file__).resolve().parents[3] / "tools/mod-desk.json"
    asyncio.run(main(json.loads(fixture.read_text())))
