"""Shortcuts for one text channel. Text never enables mentions."""

from __future__ import annotations

from dataclasses import dataclass
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from vaidcord.bot import Bot
    from vaidcord.types import Message


def _id(value: int) -> int:
    if type(value) is not int or not 0 < value < 2**64:
        raise ValueError("Expected a positive Discord snowflake")
    return value


@dataclass(frozen=True, slots=True)
class Chat:
    bot: Bot
    channel_id: int

    def __post_init__(self) -> None:
        _id(self.channel_id)

    async def say(self, text: str) -> Message:
        data = await self.bot.send_message(
            self.channel_id, text, allowed_mentions={"parse": []}
        )
        return self.bot.parser.parse_message(data)

    async def reply(self, message_id: int, text: str) -> Message:
        data = await self.bot.reply(
            self.channel_id,
            _id(message_id),
            text,
            allowed_mentions={"parse": []},
            mention_author=False,
        )
        return self.bot.parser.parse_message(data)

    async def edit(self, message_id: int, text: str) -> Message:
        return await self.bot.edit_message(
            self.channel_id,
            _id(message_id),
            content=text,
            allowed_mentions={"parse": []},
        )

    async def get(self, message_id: int) -> Message:
        return await self.bot.fetch_message(self.channel_id, _id(message_id))

    async def delete(self, message_id: int) -> None:
        await self.bot.delete_message(self.channel_id, _id(message_id))

    async def typing(self) -> None:
        await self.bot.trigger_typing(self.channel_id)

    async def react(self, message_id: int, emoji: str) -> None:
        await self.bot.add_reaction(self.channel_id, _id(message_id), emoji)

    async def super_react(self, message_id: int, emoji: str) -> None:
        """Send a burst reaction using Discord's undocumented burst flag."""
        await self.bot.add_reaction(self.channel_id, _id(message_id), emoji, burst=True)

    async def unreact(self, message_id: int, emoji: str) -> None:
        await self.bot.delete_own_reaction(self.channel_id, _id(message_id), emoji)

    async def pin(self, message_id: int) -> None:
        await self.bot.pin_channel_message(self.channel_id, _id(message_id))

    async def unpin(self, message_id: int) -> None:
        await self.bot.unpin_channel_message(self.channel_id, _id(message_id))
