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

- One guild (999), text channel (123) and voice room. The last 100 messages
  live in memory, newest first. GET and POST use `/api/v10/channels/123/messages`.
  No pagination, attachments or authentication. Keep sensitive data out.
- The page supports simple bold, inline code and strikethrough. It polls
  history. Restarting the server clears it.
- Connect to `ws://127.0.0.1:18081/voice` and send 20 ms binary frames of
  mono PCM, 48 kHz, signed 16-bit little-endian (1,920 bytes). The relay
  excludes the sender. Slow peers may miss frames. There is no recording,
  mixing, Discord voice handshake, UDP, Opus or DAVE here.
