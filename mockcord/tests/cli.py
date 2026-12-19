"""Run the checked-in JSON fixture through the Python bot and Bun CLI in CI."""
import asyncio
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "vaidcord-py" / "examples"))

from signup_in_mockcord import build_app, mock  # noqa: E402


async def main():
    async with mock as api:
        app = build_app()
        api.inspect_fsm(app)
        bot = api.bot()
        task = asyncio.create_task(app.start_polling(bot))
        try:
            if not await bot.wait_until_ready(10):
                raise RuntimeError("Local Gateway not ready")
            proc = await asyncio.create_subprocess_exec(
                "bun", "mockcord/run.ts", "mockcord/scenarios/signup.json", cwd=ROOT,
            )
            if await proc.wait():
                raise RuntimeError("Scenario failed")
            assert {s["user_id"]: s["after"] for s in await api.states()} == {
                "2": None, "42": "Signup:confirm",
            }
        finally:
            task.cancel()
            await task


if __name__ == "__main__":
    if not os.getenv("MOCKCORD_BIN"):
        raise RuntimeError("Set MOCKCORD_BIN to the built binary")
    asyncio.run(main())
