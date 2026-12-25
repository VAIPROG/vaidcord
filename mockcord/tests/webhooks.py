"""Exercise the four SDK examples against an isolated HTTP recorder."""
import asyncio
from instrument import instrument
import sys
from pathlib import Path

from aiohttp import web

ROOT = Path(__file__).resolve().parents[2]
CSV = "user_id\n9007199254740993\n42\n"
EXPECTED = {
    (verb, path.format(webhook_id=7, webhook_token="mock-hook", message_id=42, code="team"))
    for line in (ROOT / "tools/discord-v10.txt").read_text().splitlines()[1:]
    for verb, path, *_ in [line.split()]
    if path.startswith("/webhooks/") or path == "/invites/{code}/target-users"
}


async def main():
    seen = set()

    async def record(req):
        verb = req.method
        path = req.match_info["path"]
        assert (verb, path) in EXPECTED, (verb, path)
        token = "/mock-hook" in path
        if token:
            assert "Authorization" not in req.headers
        else:
            assert req.headers["Authorization"].startswith("Bot ")
        if path.startswith("/invites/"):
            if verb == "PUT":
                form = await req.post()
                assert form["target_users_file"].file.read().decode().splitlines() == CSV.splitlines()
                response = web.Response(status=204)
            else:
                response = web.Response(text=CSV, content_type="text/csv")
        else:
            if verb == "POST" or "/messages/" in path:
                assert req.query["thread_id"] == "8"
            if verb == "POST":
                assert req.query["wait"] == "true"
            if verb in ("POST", "PATCH"):
                body = await req.json()
                if path.endswith("/github"):
                    assert req.headers["X-GitHub-Event"] == "push" and body["ref"] == "main"
                elif path.endswith("/slack"):
                    assert body["text"] == "hello"
                elif verb == "POST" or "/messages/" in path:
                    assert body["allowed_mentions"]["parse"] == []
                    assert body["content"] == ("hello" if verb == "POST" else "updated")
                else:
                    assert body["name"] == "News"
            response = (web.Response(status=204) if verb == "DELETE" or path.endswith("/github")
                        else web.json_response({"id": "42", "channel_id": "8", "content": "hello"}))
        seen.add((verb, path))
        return response

    app = web.Application()
    app.router.add_route("*", "/api/v10{path:/.*}", record)
    runner = web.AppRunner(app)
    await runner.setup()
    await web.TCPSite(runner, "127.0.0.1", 18081).start()
    try:
        for sdk, cmd in [
            ("py", [sys.executable, "examples/verify_webhooks.py"]),
            ("go", ["go", "run", "./examples/verify-webhooks"]),
            ("rust", ["cargo", "run", "--locked", "--example", "verify_webhooks"]),
            ("ts", ["bun", "examples/verify_webhooks.ts"]),
        ]:
            cmd = instrument(sdk, cmd, "webhooks")
            if cmd is None:
                continue
            seen.clear()
            proc = await asyncio.create_subprocess_exec(*cmd, cwd=ROOT / f"vaidcord-{sdk}")
            assert await proc.wait() == 0 and seen == EXPECTED, (sdk, EXPECTED - seen)
            print(sdk, len(seen), "operations OK", flush=True)
    finally:
        await runner.cleanup()


if __name__ == "__main__":
    asyncio.run(main())
