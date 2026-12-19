# Expect two voters on one emoji, then an empty list after clearing it.
"""Vote on the same message with two local bot identities."""

import asyncio
import os

from vaidcord import MockCord


async def main():
    async with MockCord(os.getenv("MOCKCORD_BIN", "mockcord")) as api:
        guest = await api.create_bot("Orbit")
        try:
            sent = await api.send_message(123, {"content": "Game night?"})
            mid = int(sent["id"])
            for voter in (api, guest):
                await voter.add_reaction(123, mid, "💜")
            votes = await api.list_reactions(123, mid, "💜")
            assert len(votes) == 2
            print([user["username"] for user in votes])
            await api.clear_reaction(123, mid, "💜")
            assert not await api.list_reactions(123, mid, "💜")
        finally:
            await guest.close()


if __name__ == "__main__":
    asyncio.run(main())
