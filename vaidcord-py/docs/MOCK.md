![The VaidCord heroine and robot at a laptop](../../docs/assets/local.webp)

[VaidCord](../../README.md) · [Local setup](../../docs/local.md) · [Rust reactions](../../docs/reactions.md) · [REST models](../../tools/RESOURCES.md)

# Mock Discord Server

`vaidcord.mock.MockDiscordServer` is a self-hosted, network-free Discord
simulator with a browser ops console. Use it to develop and test bots
end-to-end — REST **and** gateway — without touching Discord.

```bash
uv run python examples/mock_server_ui.py
# open http://127.0.0.1:18080
```

## What it simulates

| Layer | Details |
|---|---|
| REST API | `/api/v10/...` routes for users, guilds, channels, messages (with paging), typing, DMs — with Discord-shaped error bodies and proper snowflakes (timestamp-encoded). |
| **Gateway (WebSocket)** | A real `/gateway` endpoint speaking the actual protocol: op 10 HELLO → op 2 IDENTIFY → READY, op 1 heartbeat → op 11 ACK, op 6 RESUME with buffered-event replay, op 7 reconnect and op 9 invalid-session test hooks. `GET /api/v10/gateway/bot` returns the mock's own ws URL, so a real `Bot` connects end-to-end. Messages created via REST or the control plane are broadcast as `MESSAGE_CREATE` with correct sequence numbers. |
| Rate limits | Opt-in per-route buckets + global limit with `X-RateLimit-*` headers and Discord-shaped `429` bodies (`retry_after`). |
| Chaos | Latency/jitter injection and probabilistic error injection for resilience testing. |
| Scenarios | A timed script runner that injects messages/typing/events on a schedule. |

## Control plane (`/api/mock/*`)

| Endpoint | Purpose |
|---|---|
| `GET /api/mock/state` | Full simulator state (stats, guilds, channels, messages, requests). |
| `POST /api/mock/messages` | Inject an inbound message (as any user). |
| `POST /api/mock/profiles`, `PATCH /api/mock/profiles/{id}` | Create/update user profiles. |
| `PATCH /api/mock/current-user` | Switch the acting bot identity. |
| `POST /api/mock/reset` | Reset all state. |
| `GET /api/mock/events` | Live server-sent event feed (drives the UI). |
| `GET/POST/PATCH /api/mock/chaos` | Latency/error injection settings. |
| `GET/POST/PATCH /api/mock/ratelimit` | Rate-limit simulation settings. |
| `GET/POST /api/mock/permissions` | Simple permission-denial toggles. |
| `GET /api/mock/state/export`, `POST /api/mock/state/import` | Snapshot/restore the whole simulation as JSON. |
| `GET/POST /api/mock/scenario`, `DELETE /api/mock/scenario/{id}` | Run/cancel timed scenario scripts. |
| `GET /api/mock/gateway` | Connected gateway sessions + dispatch stats. |
| `POST /api/mock/gateway/reconnect` / `.../invalidate` | Force op 7 / op 9 onto connected clients to exercise reconnect logic. |

## Ops console UI

A single self-contained page (no external assets): header with live stat
tiles (requests / messages / gateway sessions / dispatches) and
export/import/reset controls; guild & channel sidebar; message timeline
with a composer that can inject as a user or send as the bot; and a tabbed
right panel — request **Inspector** (method/status color coding), **Gateway**
(live sessions + dispatched events), **Chaos**, **Limits**, and **Scenario**
runner.

## In-process test doubles

Unrelated to the network server, `vaidcord.mock` also ships
`MockHTTPClient`, `MockGateway`, `MockBot`, and payload builders for fast
unit tests — see `tests/test_mock.py` for usage patterns.

## Test normal and super reactions

The mock starts with a bot (user 1), a second user (2) and channel 123.
This example puts both kinds of reaction on the same emoji.

```python
import asyncio

from vaidcord import Bot
from vaidcord.mock import MockDiscordServer


async def main():
    server = MockDiscordServer(port=0)
    await server.start()
    bot = Bot(token="local", base_url=server.base_url)
    try:
        message = await bot.send_message(123, "Pick a color")
        mid = int(message["id"])
        await bot.add_reaction(123, mid, "💜")
        await server.inject_reaction(mid, "💜", user_id=2, burst=True, colors=("#9966ff",))
        result = await bot.fetch_message(123, mid)
        assert result.reactions[0]["count_details"] == {"normal": 1, "burst": 1}
        assert [u.id for u in await bot.list_reactions(123, mid, "💜", type=1)] == [2]
        await bot.clear_reactions(123, mid)
    finally:
        await bot.stop()
        await server.stop()


asyncio.run(main())
```

Omit `type` or use `type=0` to list ordinary reactions. Use `after` and
`limit` to page through users by ID. Repeating a reaction from the same
profile leaves the count unchanged. Use `remove=True` with the same
`burst` value to simulate removal.

Gateway handlers can inspect `event.reaction.is_super`, `burst_colors` and
`message_author_id` even when raw payload storage is disabled. Removal events
can omit the author and colors. Only the mock can inject a super reaction
on behalf of another profile.

## Catch reactions in a router

Enable the reaction intent before connecting the bot. Include the router
before starting the gateway.

```python
import os
from vaidcord import Bot, GatewayIntent, Reaction, Router

bot = Bot(
    token=os.environ["DISCORD_BOT_TOKEN"],
    intents=GatewayIntent.default() | GatewayIntent.GUILD_MESSAGE_REACTIONS,
)
router = Router()


@router.reaction("💜", "🧪", burst=False)
async def on_normal(reaction: Reaction):
    print("Ordinary reaction on", reaction.message_id)


@router.super_reaction("💜")
async def on_super(reaction: Reaction):
    print("Palette", reaction.burst_colors)


@router.reaction(removed=True)
async def on_remove(reaction: Reaction):
    print("Removed", reaction.emoji.get("name"))


bot.include_router(router)
```

Use `@router.reaction()` for any addition, including super reactions.
For a custom emoji, supply its numeric ID, for example
`@router.super_reaction(123456789012345678)`. Multiple selectors match
any one of them. For DMs, add `GatewayIntent.DIRECT_MESSAGE_REACTIONS`.
The default bot intents do not subscribe to reaction events.

To get the first page of people who sent a super reaction, use
`await bot.list_super_reactions(channel_id, message_id, "💜")`.
The next page accepts `after=users[-1].id` when the previous page was nonempty.
