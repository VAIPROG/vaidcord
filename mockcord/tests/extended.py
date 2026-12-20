"""Check 20 REST operations across the four clients. No real credentials."""

import asyncio
import json
import os
import sys
from pathlib import Path

from aiohttp import web

ROOT = Path(__file__).resolve().parents[2]
# Verb, path, authorization, JSON body (null for multipart/absent), status, response.
CASES = json.loads(Path(__file__).with_suffix(".json").read_text())


async def main():
    seen = []

    async def record(req):
        method, path, auth, payload, status, result = CASES[len(seen)]
        assert (req.method, req.match_info["path"]) == (method, path)
        assert req.headers.getall("Authorization", []) == [auth]
        if path.endswith(("/attachment", "/stickers")):
            form = await req.post()
            assert form["file"].filename == "fixture.bin"
            assert form["file"].file.read() == b"abc"
            if path.endswith("/stickers"):
                assert [form[k] for k in ("name", "description", "tags")] == [
                    "Star",
                    "Blue",
                    "star",
                ]
        elif payload is None:
            assert not await req.read()
        else:
            assert await req.json() == payload
        seen.append((method, path))
        if status == 204:
            return web.Response(status=204)
        return web.json_response(result, status=status)

    app = web.Application()
    app.router.add_route("*", "/api/v10{path:/.*}", record)
    runner = web.AppRunner(app)
    await runner.setup()
    await web.TCPSite(runner, "127.0.0.1", 18081).start()
    try:
        for sdk, cmd in [
            ("py", [sys.executable, "../mockcord/tests/extended_client.py"]),
            ("ts", ["bun", "../mockcord/tests/extended_client.ts"]),
            ("go", ["go", "test", "-count=1", "-run", "^TestExtendedREST$", "."]),
            ("rust", ["cargo", "test", "--locked", "--test", "extended"]),
        ]:
            seen.clear()
            proc = await asyncio.create_subprocess_exec(
                *cmd,
                cwd=ROOT / f"vaidcord-{sdk}",
                env={**os.environ, "VAIDCORD_RECORDER": "1"},
            )
            code = await proc.wait()
            if code or len(seen) != len(CASES) or len(set(seen)) != 20:
                raise RuntimeError(f"{sdk} stopped after {len(seen)} requests")
            print(
                sdk,
                len(set(seen)),
                "operations,",
                len(seen),
                "responses OK",
                flush=True,
            )
    finally:
        await runner.cleanup()


if __name__ == "__main__":
    asyncio.run(main())
