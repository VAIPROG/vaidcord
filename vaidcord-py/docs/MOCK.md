# Move Python tests to MockCord

The embedded Python server was removed for 1.0.0rc1. Imports of MockBot and
MockDiscordServer now show migration instructions. MockCord runs a Rust process
that all four SDKs can share. [Build it once](../../docs/local.md).

| Previous workflow | Replacement |
|---|---|
| Start a Python fixture | `async with MockCord("mockcord") as api:` |
| Connect to an existing workspace | Use MockCordClient and close it after the test |
| Test a command | `await api.ask("!echo hello", dispatcher=app, expected="hello")` |
| Simulate a user | `await api.inject_message(channel, 42, "!party")` |
| Separate bot identities | `other = await api.create_bot("Orbit")`, then `await other.close()` in cleanup |

```python
import asyncio
from vaidcord import MockCord

async def main():
    async with MockCord("mockcord") as api:
        room = await api.create_channel("launch")
        await api.send_message(room, {"content": "Ready"})
        assert len(await api.list_messages(room)) == 1

asyncio.run(main())
```

[Two bots](../examples/Two_Bots_One_Room.py) shows explicit cleanup.
[Signup](../examples/signup_in_mockcord.py) tests a form. Use
`uv run --locked python examples/signup_in_mockcord.py --serve` from vaidcord-py to try the UI.

Old Python state exports, custom server subclasses and all invite/template fixtures
have no automatic migration. Recreate needed data in test setup and check the
[protocol limits](../../mockcord/README.md#protocol-limits) before porting a suite.
