"""Run against a local MockCord instance."""

import asyncio

from vaidcord import MockCordClient


async def main() -> None:
    mock = MockCordClient()
    bot = mock.bot()
    chat = bot.chat(123)
    try:
        await chat.typing()
        post = await chat.say("Checking voice…")
        await chat.pin(post.id)
        await chat.edit(post.id, "Ready")
        assert (await chat.get(post.id)).content == "Ready"
        await chat.react(post.id, "🎧")
        await chat.super_react(post.id, "🎧")
        assert await mock.list_reactions(123, post.id, "🎧", type=1)
        await mock.super_react(123, post.id, 42, "dance:123456789012345678")
        voters = await mock.list_reactions(123, post.id, "dance:123456789012345678", type=1)
        assert [user["id"] for user in voters] == ["42"]
        await mock.super_react(123, post.id, 42, "dance:123456789012345678", present=False)
        answer = await chat.reply(post.id, "Room open")
        await chat.unreact(post.id, "🎧")
        await chat.unpin(post.id)
        await chat.delete(answer.id)
        await chat.delete(post.id)
    finally:
        await asyncio.gather(mock.close(), bot.api_client.close())


if __name__ == "__main__":
    asyncio.run(main())
