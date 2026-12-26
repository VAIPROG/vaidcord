![The VaidCord heroine and robot at a laptop](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/local.webp)

[First run](https://github.com/VAIPROG/vaidcord/blob/main/docs/README.md) · [Examples](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-py/examples) · [API lookup](https://github.com/VAIPROG/vaidcord/blob/main/tools/COVERAGE.md#rest-methods) · [Voice](https://github.com/VAIPROG/vaidcord/blob/main/docs/voice.md)

# VaidCord Python SDK (`vaidcord`)

[![Stable SDK](https://img.shields.io/badge/status-stable-22863a)](https://pypi.org/project/vaidcord/) [![python](https://img.shields.io/badge/Python-3.12%2B-3775A9?logo=python&logoColor=white)](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-py/examples) [![CI](https://github.com/VAIPROG/vaidcord/actions/workflows/ci.yml/badge.svg)](https://github.com/VAIPROG/vaidcord/actions/workflows/ci.yml)

Use VaidCord to build a Discord bot in Python 3.12 or later. Register handlers
on a router and test them against the local mock server without a Discord account.

## Handle text commands

Use `@router.command` on a Router or Bot. For guild messages, enable
Message Content in the Discord developer portal and include
`GatewayIntent.MESSAGE_CONTENT` in your intents.

```python
from vaidcord import CommandObject, Router

router = Router()

@router.command("play", "p", prefixes=("!", "!!"))
async def play(event, command: CommandObject):
    print(command.command, command.args, command.argv)
```

For `!!p "track one" 2`, the handler gets the alias `p`, the raw string
`"track one" 2` and the list `["track one", "2"]`. Reading `argv` raises
`ValueError` for unclosed quotes. Use `args` if you want the original text.
Discord slash commands use `@bot.slash_command`.

To play a local file in a voice channel, see the
[voice guide](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/docs/VOICE_AND_SLASH_COMMANDS.md).

## Read channel history

To catch up after a restart, pass the ID of the last message you processed.
The bot skips that message and yields newer messages in chronological order.

```python
async for message in bot.iter_messages(channel_id, after=last_id, limit=None):
    await process(message)
    await save_checkpoint(message.id)
```

Save the ID after processing succeeds. If the bot stops between those two
calls, it can process the same message again. Use the message ID to detect repeats.

Without `after`, the bot starts with the newest message. Use `before` to
start earlier. Both cursors exclude the given ID. Choose one per call.

```python
async for message in bot.iter_messages(channel_id, limit=10):
    print(message.id, message.content)
```

The default limit is 100 messages in total. With `limit=None`, the bot
requests up to 100 messages at a time until it runs out of history or you
break out of the loop. Use `await bot.list_messages(channel_id, around=message_id)`
for a single page near a specific message.

## Installation

```bash
uv add vaidcord
uv add "vaidcord[redis]"
uv add "vaidcord[mongo]"
uv add "vaidcord[postgres]"
uv add "vaidcord[voice]"
```

## Recommended entry points

1. Start with [examples/Your_First_ECHO_bot.py](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/examples/Your_First_ECHO_bot.py) after [installing MockCord](https://github.com/VAIPROG/vaidcord/blob/main/docs/examples.md).
2. Read [docs/PYTHON_DRIVER.md](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/docs/PYTHON_DRIVER.md) for the architecture and runtime model.
3. Browse [examples/README.md](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/examples/README.md) for feature-focused examples.
4. Use [docs/OAUTH2.md](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/docs/OAUTH2.md) and [docs/APPLICATION_API.md](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/docs/APPLICATION_API.md) when you need auth or application resources.
5. Use [docs/VOICE_AND_SLASH_COMMANDS.md](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/docs/VOICE_AND_SLASH_COMMANDS.md) for voice + slash command workflows.

## Mental model

- `Bot` is a facade/orchestrator that wires runtime + REST client + routers.
- `GatewayRuntime` owns websocket lifecycle (`connect/identify/heartbeat/dispatch loop`).
- `APIClient` owns Discord REST calls and delegates HTTP details to `HTTPClient`.
- `Dispatcher` is the root router and runtime coordinator.
- `Router` groups features into reusable modules.
- `Middleware` wraps event handling.
- `Filters` decide whether a handler runs and can inject data.
- `FSM` stores scoped state for conversations and workflows.

## Core patterns

- Use `dispatcher.provide("name", value)` for global services.
- Use `router.provide("name", value)` for feature-local services.
- Use `F` for expressive filters like `F.message.content.startswith("/start")`.
- Use `@router.on_message_state(...)` when a flow depends on FSM state.
- Use `MockCord` or `MockCordClient` for deterministic tests.

## Sending messages

Use message-bound helpers inside message handlers:

```python
@router.on_message()
async def echo(message: Message) -> None:
    await message.answer("pong")
    await message.reply("reply pong", mention_author=False)
```

Use `Bot.send_message(channel_id, content, **kwargs)` when you only have a
channel id or when sending from service code outside a message handler.

## Send DM to a user

`Bot.send_dm(user_id, content, **kwargs)` opens or reuses the DM channel via
`POST /users/@me/channels`, then sends the message with the same payload options
as `send_message` (`embeds`, `components`, etc.).

There is also an alias: `send_message_to_user(...)`.

```python
message = await bot.send_dm(
    user_id=123456789012345678,
    content="Hi from VaidCord!",
    embeds=[{"title": "DM"}],
)
```

See runnable example: [examples/send_a_dm.py](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/examples/send_a_dm.py).

## Filter composition semantics

- Filter may return `bool` or `dict`.
- `dict` means: filter passed and payload is injected into `event.context["filter_data"]` and handler kwargs (by parameter name).
- `A & B`: both filters must pass; dict payloads from both sides are merged left-to-right.
- `A | B`: first passing filter wins; payload from that branch is used.

```python
@router.on_message((F.message.content.startswith("!admin")) & my_role_filter)
async def admin_handler(message: Message, role: str | None = None):
    ...
```

## Runtime modes

```python
await dp.start_polling(bot)
await dp.start_websocket(bot)
await dp.start_webhook(bot, drop_pending_updates=True)
await dp.start_polling_many([bot_a, bot_b])
await dp.start_webhook_many([bot_a, bot_b], drop_pending_updates=True)
```

`Dispatcher()` auto-registers FSM middleware. If you do not pass storage, it uses in-memory storage by default.

## Support status

| Area | Status | Notes |
| --- | --- | --- |
| Gateway lifecycle | supported | Identify, heartbeat, reconnect-oriented runtime, typed common events. |
| Messages | supported | Send, reply, edit, delete, reactions, pins, polls, and typed message events. |
| Channels and threads | partial | Core channel, invite, permission overwrite, and thread helpers exist; keep checking Discord parity as new fields/routes land. |
| Guilds and users | partial | Common fetch/update/list helpers exist; advanced administration is still expanding. |
| Interactions | partial | Decorator-based slash/user/message command registration and command sync are available; continue validating edge-cases for large command trees. |
| OAuth2 | supported | URL, token, refresh, revoke, and userinfo helpers. |
| FSM | supported | Scoped storage with memory, SQLite, Redis, Mongo, and Postgres backends. |
| Mock server/testing | supported | MockCord process management, profiles and test helpers. |
| Multi-bot startup | experimental | `start_polling_many` and `start_webhook_many` are covered by regression tests, but large deployments should load-test their router/middleware mix. |
| Voice | partial | Voice gateway + UDP + speaking state + transport-level frame/file streaming helpers are available; full media pipeline/e2ee/codec tooling is still expanding. |

## Performance and memory notes

- Prefer one `Dispatcher` with feature routers over duplicating large router trees per bot.
- Use external FSM storage for long-lived or multi-process state; in-memory storage is fastest but process-local.
- Keep filters cheap on high-volume routes. Expensive I/O belongs in handlers or middleware after narrow filters pass.
- Avoid storing large Discord payloads in `event.context`; pass IDs or compact service objects instead.
- For benchmarks, measure event propagation with representative middleware/filter counts and HTTP concurrency with real route mixes.
- Contributors should avoid per-event introspection and avoid unnecessary object copies in parser, filter, and router hot paths.

## Feature map

- [docs/PYTHON_DRIVER.md](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/docs/PYTHON_DRIVER.md) - architecture, DI, filters, middleware, FSM, lifecycle
- [docs/FILTERS.md](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/docs/FILTERS.md) - class filters, MagicFilter, MagicData, BotFilter, composition examples
- [docs/MIDDLEWARE.md](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/docs/MIDDLEWARE.md) - outer/inner middleware model and FSM as system middleware
- [docs/APPLICATION_API.md](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/docs/APPLICATION_API.md) - Discord application resources and role connection metadata
- [docs/OAUTH2.md](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/docs/OAUTH2.md) - OAuth2 helpers and token workflows
- [docs/VOICE_AND_SLASH_COMMANDS.md](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/docs/VOICE_AND_SLASH_COMMANDS.md) - voice lifecycle, file streaming, slash commands, and dev guild sync
- [examples/README.md](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/examples/README.md) - quick index of runnable examples

## Typing guide

`Router` handlers and middleware are typed via `vaidcord.typing` protocols:

- `EventHandler`: `async def handler(event: Event, **kwargs: Any) -> object | None`
- `Middleware`: `async def middleware(event: Event, next_handler: NextHandler) -> object | None`
- `FilterDataMap`: alias for filter payload (`dict[str, Any]`) injected into handler kwargs.
- `AbstractEventHandler` / `AbstractMiddleware`: ABC-based option for class-style architecture.
- `DIEventCallable` / `DIWrapper`: generic helpers (`TypeVar`, `ParamSpec`, `Concatenate`) for advanced wrappers.

```python
from vaidcord.router import Router
from vaidcord.types import Message

router = Router()

@router.on_message()
async def echo(message: Message) -> None:
    await message.answer("pong")
```

```python
from vaidcord.filters import F
from vaidcord.router import Router
from vaidcord.types import Message

router = Router()

@router.on_message(F.message.content.startswith("/set "))
async def set_value(message: Message, matched_text: str) -> None:
    # `matched_text` comes from filter-return payload
    await message.answer(f"Got: {matched_text}")
```

```python
from vaidcord.router import Router
from vaidcord.typing import NextHandler
from vaidcord.types import Event

router = Router()

@router.middleware()
async def trace(event: Event, next_handler: NextHandler):
    print("before", event.type)
    result = await next_handler(event)
    print("after", event.type)
    return result
```

```python
from vaidcord.typing import AbstractEventHandler
from vaidcord.types import Message

class PingHandler(AbstractEventHandler[Message]):
    async def __call__(self, message: Message, **kwargs: object) -> None:
        await message.answer("pong")
```
