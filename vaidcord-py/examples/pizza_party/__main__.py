import asyncio
import os

from vaidcord import Dispatcher, MockCord

from .commands import router

app = Dispatcher()
app.include_router(router)
CASES = [
    ("!pizza mushroom", "Mushroom 1 • Olive 0"),
    ("!pizza olive", "Mushroom 0 • Olive 1"),
]


async def main():
    async with MockCord(os.getenv("MOCKCORD_BIN", "mockcord")) as api:
        for text, expected in CASES:
            reply = await api.ask(text, dispatcher=app, expected=expected)
            print(text, "→", reply["content"])


if __name__ == "__main__":
    asyncio.run(main())
