# Run a Discord integration test

This command writes to a real Discord guild. Use a dedicated test server and a trusted checkout.
For local tests without a bot token, use the [HTTP recorders](https://github.com/VAIPROG/vaidcord/blob/main/docs/rest-checks.md).

Install uv, Go, Cargo and Bun 1.4.4 or newer. Set `DISCORD_BOT_TOKEN` using your secret manager.
Give the test bot Manage Roles, Manage Channels, Manage Webhooks, View Channel, Read Message
History, Send Messages and Add Reactions. It must retain access when @everyone is denied
View Channel in a new channel. The test role has no permissions and is never assigned.

From the repository root, supply the exact server ID and name. Both must match.

```sh
cd vaidcord-py
uv run --locked python ../tools/live/run.py --guild "$TEST_GUILD_ID" --confirm-name "$TEST_GUILD_NAME"
```

Pass `--use-env-proxy` for Python REST and webhook requests if the host requires HTTPS_PROXY.
The other runtimes use their own HTTP settings. The Python runner makes one attempt per
request to avoid replaying a create after a lost response.

1. Python creates a temporary role and a private text channel named `vc-check-<random>`,
   then verifies the role color and the channel permission override.
2. Each SDK sends, edits, reads and deletes its own message and adds and removes a reaction.
   Python also creates a webhook and checks a message round trip through its token.
3. The runner removes the webhook, channel and role in reverse order, including on exceptions.
   On success it reads all three lists again and prints `Cleanup verified`.

Discord retains audit log entries. A killed process, network outage or missing delete
permission can leave resources behind. Check the printed IDs against the server audit
log before removing leftovers. Never post a webhook URL or token in a bug report.

The default CI jobs run local checks only. For live audio use the separate
[voice probe](https://github.com/VAIPROG/vaidcord/blob/main/docs/voice.md#probe-a-rust-call-without-playback).
