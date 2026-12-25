"""Read the same typed stage as the Rust, Go and Bun examples."""

import asyncio

from vaidcord import MockCordClient


async def main():
    api = MockCordClient()
    try:
        stage = await api.typed.get_stage_instance(42)
        assert str(stage.channel_id) == "42"
        print(stage.guild_id, "•", stage.topic, "• privacy", stage.privacy_level)
    finally:
        await api.close()


if __name__ == "__main__":
    asyncio.run(main())
