import asyncio
import os

from vaidcord import MockCord

from .crew import crew


async def main():
    async with (
        MockCord(os.getenv("MOCKCORD_BIN", "mockcord")) as api,
        crew(api) as bots,
    ):
        for bot, name in zip(bots, ("flight", "engines"), strict=True):
            channel = await api.create_channel(name)
            prompt = await api.inject_message(channel, 42, "!check")
            await bot.send_message(channel, {"content": "Ready"})
            answer = await bot.wait_for_reply(prompt, content="Ready")
            assert len(await api.list_messages(channel)) == 2
            print(name, answer["author"]["username"], answer["content"])
            await api.delete_channel(channel)
        events = await api.events()
        assert sum(e["type"] == "CHANNEL_DELETE" for e in events) == 2


if __name__ == "__main__":
    asyncio.run(main())
