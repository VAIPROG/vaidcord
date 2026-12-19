"""Two independent local bots, one temporary text channel, zero Discord tokens."""

import asyncio
import os

from vaidcord import MockCord


async def main():
    async with MockCord(os.getenv("MOCKCORD_BIN", "mockcord")) as api:
        channel = await api.create_channel("game-night")
        host = await api.create_bot("Orbit")
        music = await api.create_bot("Tempo")
        try:
            prompt = await api.inject_message(channel, 42, "!party")
            for bot, text in [(host, "Two spots left"), (music, "Playlist ready")]:
                await bot.send_message(channel, {"content": text})
                reply = await bot.wait_for_reply(prompt, timeout_ms=0)
                assert reply["author"]["id"] == str(bot.bot_id)
                print(reply["author"]["username"], "→", reply["content"])
            await api.modify_channel(channel, {"name": "after-party"})
            assert len(await api.list_messages(channel)) == 3
        finally:
            await music.close()
            await host.close()
            await api.delete_channel(channel)


if __name__ == "__main__":
    asyncio.run(main())
