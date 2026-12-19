"""Read the same typed stage as the Rust, Go and Bun examples."""

import asyncio

from vaidcord import MockCordClient


async def main():
    api = MockCordClient()
    try:
        stage = await api.typed.get_stage_instance(42)
        print(stage.channel_id, stage.topic)
    finally:
        await api.close()


if __name__ == "__main__":
    asyncio.run(main())
