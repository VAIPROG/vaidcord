# MockCord preview

![Local chat with two participants and the test tone control](../docs/assets/mockcord.png)

From the repository root, run `cargo run --locked --manifest-path mockcord/Cargo.toml`.
Open http://127.0.0.1:18081 in two tabs. Join the lounge in both, then
send a test tone from one tab. Only the other tab plays the two notes.
The page never requests microphone access.

Send a message from the composer or try a client from another terminal.

```sh
(cd vaidcord-rust && cargo run --locked --example mockcord)
(cd vaidcord-go && go run ./examples/mockcord)
(cd vaidcord-ts && bun test)
```

Bun 1.4.4+ runs the [TypeScript preview](../vaidcord-ts/index.ts) directly.

```ts
import { Client } from "./vaidcord-ts/index";
const api = new Client("MOCK");
await api.sendMessage("123", "**Hello** from Bun");
console.log(await api.listMessages("123"));
```

## Choose a REST target

| SDK | Local client or configuration |
|---|---|
| Python | `client_for_mode("MOCK", token)` from `vaidcord.mock` |
| Rust | `Config::for_mode("MOCK", token)?` |
| Go | `config, err := vaidcord.ConfigForMode("MOCK", token)` |
| TypeScript | `new Client("MOCK", token)` |

Change the mode to `PROD` only when you intend to use Discord with a
real bot token and real channel IDs. Check errors before building a client.
MOCK discards the supplied token and uses a fixed loopback address.
This switch applies to REST only. Do not start Gateway polling with this
preview. Keep using the Python mock for Gateway, templates and reactions.

## One server per Python test

Stop the standalone server first. With Cargo on PATH, run this once from
the repository root in a Python environment containing VaidCord.

```python
import asyncio
from pathlib import Path
from vaidcord.mock import MockCord

asyncio.run(MockCord.install(Path("mockcord")))
```

Put Cargo's binary directory on PATH or pass the executable path to
`MockCord(...)`. Run scenarios sequentially because the port is fixed.

```python
import asyncio
from vaidcord.mock import MockCord

mock = MockCord()

@mock.dispatch
async def check(api):
    sent = await api.send_message(123, {"content": "Hello"})
    assert await api.list_messages(123) == [sent]

asyncio.run(check())
```

The decorator controls process lifetime and injects a REST client.
Use `async with mock as api` for the same lifecycle inside a larger test.

## Protocol limits

- One guild (999), channels 123 and 124 and a shared voice room. The last 100 messages per channel
  live in memory, newest first. GET and POST use `/api/v10/channels/{id}/messages`. Append `/{message_id}` for GET, PATCH or DELETE.
  No pagination, attachments or authentication. Keep sensitive data out.
- The page supports simple bold, inline code and strikethrough. It polls
  history. Restarting the server clears it.
- Connect to `ws://127.0.0.1:18081/voice` and send 20 ms binary frames of
  mono PCM, 48 kHz, signed 16-bit little-endian (1,920 bytes). The relay
  excludes the sender. Slow peers may miss frames. There is no recording,
  mixing, Discord voice handshake, UDP, Opus or DAVE here.

## Test a conversation

Open `#general` (123) for manual checks. Use `#scenarios` (124) for
fixtures. The Bun test expects an empty scenarios channel. Use a fresh
server for tests. Resetting a channel removes all messages there, including
any you sent from the browser. It leaves the other channel, the shared
voice room and application FSM storage alone.

| SDK | Connect to an existing server | Write a guest message | Clear history |
|---|---|---|---|
| Python | `api = MockCordClient()` | `await api.inject_message(124, 42, "!join")` | `await api.reset_channel(124)` |
| Rust | `let mock = MockCord::new();` | `mock.inject_message(124, 42, "!join").await?` | `mock.reset_channel(124).await?` |
| Go | `mock := vaidcord.NewMockCord()` | `mock.InjectMessage(ctx, "124", "42", "!join")` | `mock.ResetChannel(ctx, "124")` |
| TypeScript | `const mock = new MockCord();` | `await mock.injectMessage("124", "42", "!join")` | `await mock.resetChannel("124")` |

The returned message contains the assigned ID. User 1 is reserved for the
bot. A bot cannot edit a guest's message. Reset returns the number of removed
messages. Close standalone Python clients with `await api.close()`.

### Drive the Python dispatcher

Stop the standalone server. From the repository root, run the
[signup example](../vaidcord-py/examples/mockcord_signup.py) with the debug binary.

```sh
cargo build --locked --manifest-path mockcord/Cargo.toml
cd vaidcord-py
MOCKCORD_BIN=../mockcord/target/debug/mockcord uv run python examples/mockcord_signup.py
```

`await api.feed_message(app, 124, 42, "!join")` writes a guest message,
parses it as MESSAGE_CREATE and dispatches it once in the Python process.
The handler's replies go back into MockCord. Plain injection only writes
history. Neither operation broadcasts Gateway events.

```python
Signup = StatesGroup.create("Signup", "name", "confirm")
await fsm.advance(Signup)  # Signup:name
await fsm.update_data(name="Luna")
await fsm.advance(Signup)  # Signup:confirm
await fsm.rewind(Signup)   # Signup:name, with data preserved
```

Both methods also accept declarative groups. A boundary returns `None`
and leaves the current state unchanged. A state outside the group raises
`ValueError`. Finish with `await fsm.clear()`. Keep group and step names
stable when persisting state. Serialize updates for the same conversation
because transitions read and write storage separately.
