from contextlib import AsyncExitStack, asynccontextmanager


@asynccontextmanager
async def crew(api):
    async with AsyncExitStack() as stack:
        bots = []
        for name in ("Pilot", "Engineer"):
            bot = await api.create_bot(name)
            stack.push_async_callback(bot.close)
            bots.append(bot)
        yield bots
