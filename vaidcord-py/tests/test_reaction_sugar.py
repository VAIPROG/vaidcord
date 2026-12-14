import pytest

from vaidcord import Bot, Reaction, Router
from vaidcord.types import EventType


@pytest.mark.asyncio
async def test_reaction_selectors_and_injection() -> None:
    bot = Bot(token="mock", keep_raw_data=False)
    router = Router()
    seen = []

    @router.reaction("💜", "🧪", burst=False)
    async def normal(reaction: Reaction):
        seen.append(("normal", reaction.message_id))

    @router.super_reaction("💜", 55, filters=[lambda e: e.reaction.channel_id == 123])
    async def special(reaction: Reaction):
        seen.append(("super", reaction.message_id))

    @router.reaction(removed=True)
    async def removed(reaction: Reaction):
        seen.append(("removed", reaction.message_id))

    for mid, name, custom, kind, channel, delete in [
        (1, "💜", None, 0, 123, False),
        (2, "🧪", None, 0, 123, False),
        (3, "💜", None, 1, 123, False),
        (4, "wave", "55", 1, 123, False),
        (5, "💜", "99", 1, 123, False),
        (6, "💜", None, 1, 124, False),
        (7, "🎵", None, 0, 123, True),
    ]:
        event = await bot.parser.parse_event(
            EventType.MESSAGE_REACTION_REMOVE
            if delete
            else EventType.MESSAGE_REACTION_ADD,
            {
                "message_id": str(mid),
                "channel_id": str(channel),
                "user_id": "2",
                "emoji": {"id": custom, "name": name},
                "type": kind,
            },
        )
        await router.propagate_event(event)
    assert seen == [
        ("normal", 1),
        ("normal", 2),
        ("super", 3),
        ("super", 4),
        ("removed", 7),
    ]


@pytest.mark.parametrize("selector", ["", "  ", True, -1, 0])
def test_bad_reaction_selector(selector):
    with pytest.raises(ValueError):
        Router().reaction(selector)
