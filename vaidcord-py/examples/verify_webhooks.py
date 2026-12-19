# Run the four clients through mockcord/tests/webhooks.py with port 18081 free.
"""Run with mockcord/tests/webhooks.py."""

import asyncio

from vaidcord.mock import MockCordClient


async def main():
    api = MockCordClient()
    try:
        await api.fetch_webhook(7)
        await api.modify_webhook(7, {"name": "News"})
        hook = api.webhook(7, "mock-hook").thread(8)
        await hook.fetch()
        await hook.modify(name="News")
        await hook.send("hello")
        await hook.get_message(42)
        await hook.edit(42, "updated")
        await hook.delete_message(42)
        await hook.github("push", {"ref": "main"})
        await hook.slack({"text": "hello"})
        await hook.original()
        await hook.edit_original("updated")
        await hook.delete_original()
        await hook.delete()
        await api.delete_webhook_resource(7)
        ids = await api.get_invite_target_users("team")
        await api.update_invite_target_users("team", ids)
    finally:
        await api.close()


asyncio.run(main())
