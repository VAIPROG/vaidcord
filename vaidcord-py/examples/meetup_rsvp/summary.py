from vaidcord import Router
from vaidcord.types import Message

from .state import GuestList


def router() -> Router:
    feature = Router(name="summary")

    @feature.command("count", "guests")
    async def count(message: Message, guests: GuestList) -> None:
        await message.reply(f"Attending: {guests.count(message.channel_id)}")

    return feature
