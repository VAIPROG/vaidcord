# Set DISCORD_GUILD_ID and DISCORD_BOT_TOKEN. Try /echo with times set to 2.
from __future__ import annotations

import os

from vaidcord import Bot, BotConfig, GatewayIntent

bot = Bot(
    config=BotConfig(
        token=os.environ["DISCORD_BOT_TOKEN"],
        intents=GatewayIntent.default(),
        command_dev_guild_id=int(os.environ["DISCORD_GUILD_ID"]),
    )
)


@bot.slash_command(
    name="echo",
    description="Echo text back",
    options=[
        {"name": "text", "description": "Message text", "type": 3, "required": True},
        {"name": "times", "description": "Repeat count", "type": 4, "required": False},
    ],
)
async def echo(ctx) -> None:
    text = ctx.require_str("text")
    times = ctx.option_int("times", 1) or 1
    content = "\n".join([text] * max(1, min(times, 5)))
    if len(content.encode("utf-16-le")) // 2 > 2000:
        content = "That reply would exceed 2,000 characters. Try a shorter message."
    await bot.create_interaction_response(
        int(ctx["id"]),
        ctx["token"],
        type=4,
        data={"content": content, "allowed_mentions": {"parse": []}},
    )


if __name__ == "__main__":
    bot.run()
