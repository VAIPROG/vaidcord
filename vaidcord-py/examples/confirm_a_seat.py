# Use a fresh MockCord workspace. Follow the lounge:yes button ID through the callback.
"""Run against an existing MockCord server on port 18081."""

import asyncio

from vaidcord import confirm
from vaidcord.mock import MockCordClient


async def main() -> None:
    api = MockCordClient()
    try:
        await api.set_profile(42, username="Luna", bio="Local voice check")
        sent = await api.send_message(123, confirm("Join the lounge?", "lounge"))
        click = await api.click_button(123, int(sent["id"]), "lounge:yes", user_id=42)
        await api.create_interaction_response(
            int(click["id"]),
            click["token"],
            {"type": 4, "data": {"content": "Welcome, Luna!"}},
        )
        print(click["data"]["custom_id"])
    finally:
        await api.close()


if __name__ == "__main__":
    asyncio.run(main())
