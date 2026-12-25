from vaidcord import Router
from vaidcord.types import Message

from .state import GuestList


def router() -> Router:
    feature = Router(name="attendance")

    @feature.command("join", "rsvp")
    async def join(message: Message, guests: GuestList) -> None:
        added = guests.join(message.channel_id, message.author.id)
        await message.reply("You're in!" if added else "Already on the list.")

    @feature.command("leave")
    async def leave(message: Message, guests: GuestList) -> None:
        removed = guests.leave(message.channel_id, message.author.id)
        await message.reply(
            "See you next time!" if removed else "You're not on the list."
        )

    return feature
