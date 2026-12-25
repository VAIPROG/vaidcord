"""Check 62 REST operations across the four clients. No real credentials."""

import asyncio
from instrument import instrument
import json
import os
import re
import sys
from pathlib import Path

from aiohttp import web
from webhooks import EXPECTED as WEBHOOK_CASES

ROOT = Path(__file__).resolve().parents[2]
# Verb, path, authorization, JSON body (null for multipart/absent), status, response.
CASES = json.loads(Path(__file__).with_suffix(".json").read_text())
CASES += json.loads(Path(__file__).with_name("core.json").read_text())


def check_inventory(requests):
    """Count each verb/path once even when several suites exercise it."""
    inventory = (ROOT / "tools/discord-v10.txt").read_text().splitlines()[1:]
    routes = (ROOT / "tools/routes.txt").read_text().splitlines()

    def normalize(path):
        return re.sub(r"\{[^}]+\}", "{}", path)

    pinned = {(verb, normalize(path)) for verb, path, *_ in map(str.split, inventory)}
    shared = {(verb, normalize(path)) for _, verb, path, *_ in map(str.split, routes)}
    covered = pinned & shared
    for verb, path in set(requests) | WEBHOOK_CASES:
        # Static segments like @me take precedence over a snowflake parameter.
        candidates = []
        for method, template in pinned:
            if method != verb:
                continue
            pattern = "/".join(
                "[^/]+" if part == "{}" else re.escape(part)
                for part in template.split("/")
            )
            if re.fullmatch(pattern, path):
                candidates.append(template)
        if not candidates:
            raise ValueError(f"Unknown fixture {verb} {path}")
        matched = min(candidates, key=lambda item: item.count("{}"))
        covered.add((verb, matched))
    if pinned - covered:
        raise ValueError(f"Missing REST contracts: {sorted(pinned - covered)}")
    print(
        f"Local contract inventory: {len(covered)}/{len(pinned)} distinct method/path pairs"
    )


async def main():
    seen = []

    async def record(req):
        method, path, auth, payload, status, result = CASES[len(seen)]
        assert (req.method, req.match_info["path"]) == (method, path)
        assert req.headers.getall("Authorization", []) == [auth]
        if path in {"/channels/1/messages", "/guilds/1/members"} and method == "GET":
            assert req.query.get("limit") == "10"
        if path.endswith("/widget.png"):
            assert req.query.get("style") == "shield"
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
            body = await req.json()
            # Some SDKs add a safe allowed_mentions default to message payloads.
            if isinstance(body, dict) and "content" in body:
                body.pop("allowed_mentions", None)
            if path.endswith("/callback"):
                body["data"].pop("allowed_mentions", None)
            assert body == payload, (path, body, payload)
        seen.append((method, path))
        if path.endswith("/widget.png"):
            return web.Response(body=b"\x89PNG\r\n\x1a\n", content_type="image/png")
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
            cmd = instrument(sdk, cmd, "extended")
            if cmd is None:
                continue
            seen.clear()
            proc = await asyncio.create_subprocess_exec(
                *cmd,
                cwd=ROOT / f"vaidcord-{sdk}",
                env={**os.environ, "VAIDCORD_RECORDER": "1"},
            )
            code = await proc.wait()
            if code or len(seen) != len(CASES) or len(set(seen)) != 62:
                raise RuntimeError(f"{sdk} stopped after {len(seen)} requests")
            print(
                sdk,
                len(set(seen)),
                "operations,",
                len(seen),
                "responses OK",
                flush=True,
            )
        check_inventory(seen)
    finally:
        await runner.cleanup()


if __name__ == "__main__":
    asyncio.run(main())
