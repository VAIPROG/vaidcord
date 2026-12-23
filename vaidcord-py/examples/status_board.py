"""Run against a local MockCord instance."""

import asyncio

from vaidcord import MockCordClient


async def main() -> None:
    bot = MockCordClient().bot()
    chat = bot.chat(123)
    try:
        await chat.typing()
        post = await chat.say("Checking voice…")
        await chat.pin(post.id)
        await chat.edit(post.id, "Ready")
        assert (await chat.get(post.id)).content == "Ready"
        await chat.react(post.id, "🎧")
        answer = await chat.reply(post.id, "Room open")
        await chat.unreact(post.id, "🎧")
        await chat.unpin(post.id)
        await chat.delete(answer.id)
        await chat.delete(post.id)
    finally:
        await bot.api_client.close()


if __name__ == "__main__":
    asyncio.run(main())
