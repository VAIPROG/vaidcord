"""Opt-in Discord smoke test. Run from a checkout with the Python SDK installed."""

import argparse
import asyncio
import os
import secrets
from contextlib import AsyncExitStack
from pathlib import Path

from vaidcord.api_client import APIClient

ROOT = Path(__file__).resolve().parents[2]
SAFE = {"allowed_mentions": {"parse": []}}


def check(ok, action):
    if not ok:
        raise RuntimeError(action)


async def exercise(api, guild, name, child):
    """Never discover cleanup targets by name. Only delete IDs returned by creates."""
    bot_id = (await api.get_current_user())["id"]
    async with AsyncExitStack() as cleanup:
        role = await api.create_guild_role(guild, {"name": name, "permissions": "0"})
        rid = int(role["id"])
        cleanup.push_async_callback(api.delete_guild_role, guild, rid)
        print("Created temporary role", rid, flush=True)
        await api.modify_guild_role(guild, rid, {"color": 0x7861ED})
        check((await api.get_guild_role(guild, rid))["color"] == 0x7861ED, "role edit")

        room = await api.create_guild_channel(
            guild,
            {
                "name": name,
                "type": 0,
                "permission_overwrites": [
                    {"id": str(guild), "type": 0, "deny": "1024", "allow": "0"},
                    {"id": bot_id, "type": 1, "allow": "1024", "deny": "0"},
                ],
            },
        )
        cid = int(room["id"])
        cleanup.push_async_callback(api.delete_channel, cid)
        print("Created temporary channel", cid, flush=True)
        await api.modify_channel(cid, {"topic": "Temporary VaidCord integration test"})
        current = await api.fetch_channel(cid)
        check(
            current["name"] == name
            and current["guild_id"] == str(guild)
            and any(
                row["id"] == str(guild) and int(row["deny"]) & 1024
                for row in current["permission_overwrites"]
            ),
            "channel privacy",
        )

        sent = await api.send_message(cid, {**SAFE, "content": "Python"})
        mid = int(sent["id"])
        await api.edit_message(cid, mid, {**SAFE, "content": "Python OK"})
        check(
            (await api.fetch_message(cid, mid))["content"] == "Python OK",
            "message edit",
        )
        await api.add_reaction(cid, mid, "✅")
        await api.delete_own_reaction(cid, mid, "✅")
        await api.delete_message(cid, mid)
        print("Python messages OK", flush=True)

        hook = await api.create_webhook(cid, {"name": name})
        hid = int(hook["id"])
        cleanup.push_async_callback(api.delete_webhook_resource, hid)
        print("Created temporary webhook", hid, flush=True)
        check(
            (await api.fetch_webhook(hid))["channel_id"] == str(cid), "webhook location"
        )
        edited = await api.modify_webhook(hid, {"name": name + "-updated"})
        check(edited["name"] == name + "-updated", "webhook edit")
        token = hook["token"]
        post = await api.execute_webhook(
            hid, token, {**SAFE, "content": "Webhook"}, wait="true"
        )
        wid = int(post["id"])
        await api.edit_webhook_message(
            hid, token, wid, {**SAFE, "content": "Webhook OK"}
        )
        check(
            (await api.fetch_webhook_message(hid, token, wid))["content"]
            == "Webhook OK",
            "webhook message",
        )
        await api.delete_webhook_message(hid, token, wid)
        print("Webhook round trip OK", flush=True)
        await child(cid)
    for items, key in [
        (await api.list_guild_channels(guild), cid),
        (await api.list_guild_roles(guild), rid),
        (await api.list_guild_webhooks(guild), hid),
    ]:
        check(all(int(row["id"]) != key for row in items), "cleanup")
    print("Cleanup verified")


async def main(guild, expected, proxy):
    name = "vc-check-" + secrets.token_hex(5)
    api = APIClient(os.environ["DISCORD_BOT_TOKEN"], proxy=proxy, max_attempts=1)

    async def clients(cid):
        for sdk, cmd in [
            ("ts", ["bun", "../tools/live/messages.ts"]),
            ("go", ["go", "test", "-count=1", "-run", "^TestLiveMessages$", "."]),
            (
                "rust",
                [
                    "cargo",
                    "test",
                    "--locked",
                    "--test",
                    "live_messages",
                    "--",
                    "--ignored",
                ],
            ),
        ]:
            env = {
                **os.environ,
                "VAIDCORD_LIVE_ROOM": str(cid),
                "VAIDCORD_LIVE_GUILD": str(guild),
                "VAIDCORD_LIVE_NAME": name,
            }
            process = await asyncio.create_subprocess_exec(
                *cmd, cwd=ROOT / ("vaidcord-" + sdk), env=env
            )
            try:
                code = await asyncio.wait_for(process.wait(), timeout=240)
            finally:
                if process.returncode is None:
                    process.kill()
                    await process.wait()
            check(code == 0, sdk + " failed")
            print(sdk, "messages OK", flush=True)

    try:
        target = await api.fetch_guild(guild)
        check(target["name"] == expected and int(target["id"]) == guild, "wrong guild")
        await exercise(api, guild, name, clients)
    finally:
        await api.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--guild", required=True, type=int)
    parser.add_argument("--confirm-name", required=True)
    parser.add_argument("--use-env-proxy", action="store_true")
    args = parser.parse_args()
    try:
        asyncio.run(
            main(
                args.guild,
                args.confirm_name,
                os.getenv("HTTPS_PROXY") if args.use_env_proxy else None,
            )
        )
    except Exception as exc:
        # HTTP exceptions can contain a webhook URL. Keep tokens out of logs.
        print(
            "Live test failed",
            type(exc).__name__,
            getattr(exc, "status", None),
            getattr(exc, "code", None),
        )
        raise SystemExit(1) from None
