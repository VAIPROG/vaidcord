"""Serve one stage to the Python, Go and Rust examples on loopback."""

import asyncio
import sys

from vaidcord.api_client import APIClient
from vaidcord.mock import MockDiscordServer


async def main(serve: bool) -> None:
    server = MockDiscordServer(port=18080 if serve else 0)
    await server.start()
    api = APIClient("local", base_url=server.base_url)
    try:
        stage = await api.typed.get_stage_instance(42)
        print(f"{stage.channel_id} {stage.topic}", flush=True)
        with server.override_resource("list_voice_regions"):
            assert await api.typed.list_voice_regions() == []
        print([r.name for r in await api.typed.list_voice_regions()])
        if serve:
            print(server.base_url, flush=True)
            await asyncio.Event().wait()
    finally:
        await api.close()
        await server.stop()


if __name__ == "__main__":
    try:
        asyncio.run(main("--serve" in sys.argv))
    except KeyboardInterrupt:
        pass
