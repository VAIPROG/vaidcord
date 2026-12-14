"""Compare normal and super votes without a Discord account."""

import asyncio

from vaidcord.api_client import APIClient
from vaidcord.mock import MockDiscordServer


async def main() -> None:
    server = MockDiscordServer(port=0)
    await server.start()
    api = APIClient("local", base_url=server.base_url)
    try:
        message = await api.send_message(123, {"content": "Pick a track"})
        mid = int(message["id"])
        await api.create_reaction(123, mid, "💜")
        await server.inject_reaction(mid, "💜", burst=True, colors=("#a477ff",))
        normal = await api.list_reactions(123, mid, "💜")
        burst = await api.list_reactions(123, mid, "💜", type=1)
        assert len(normal) == len(burst) == 1
        assert normal[0]["id"] != burst[0]["id"]
        print("Normal", normal[0]["username"], "Super", burst[0]["username"])
        await api.clear_emoji(123, mid, "💜")
        assert not await api.list_reactions(123, mid, "💜", type=1)
    finally:
        await api.close()
        await server.stop()


if __name__ == "__main__":
    asyncio.run(main())
