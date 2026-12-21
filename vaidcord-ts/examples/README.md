# TypeScript recipes

[All SDKs](../../docs/examples.md) · [Mod Desk walkthrough](../../docs/examples.md#mod-desk) · [Bot Club commands](../../docs/examples.md#bot-club)

Run commands from **vaidcord-ts** in the checkout. For shared examples,
[start MockCord](../../docs/local.md) in another terminal. Offline examples need
no server. The [webhook recorder](../../docs/webhooks.md) launches its own clients.

Use Bun 1.4.4+. The Gateway demos connect to MockCord.

| Source | Try this | Environment | Run |
|---|---|---|---|
| [two_bots_one_room](two_bots_one_room.ts) | Verify two replies from different bots | Shared | `bun examples/two_bots_one_room.ts` |
| [confirm_a_seat](confirm_a_seat.ts) | Click Confirm or Cancel in #general within a minute | Shared | `bun examples/confirm_a_seat.ts` |
| [Shard Cafe](shard_cafe/main.ts) | Try !menu and !order cocoa with modular routers | Shared | `bun examples/shard_cafe/main.ts` |
| [mock_gateway_ping](mock_gateway_ping.ts) | Try !help and !ping in the browser, then disconnect and resume | Shared | `bun examples/mock_gateway_ping.ts` |
| [inspect_stage](inspect_stage.ts) | Read stage 42 and inspect privacy | Shared | `bun examples/inspect_stage.ts` |
| [verify_webhooks](verify_webhooks.ts) | Verify webhook and invite requests | Recorder | `(cd ../vaidcord-py && uv run --extra dev python ../mockcord/tests/webhooks.py)` |
| [mod_desk/main](mod_desk/main.ts) | Replay both sides of a moderation shift | Shared | `bun examples/mod_desk/main.ts` |
| [mod_desk/listen](mod_desk/listen.ts) | Handle reports from #general until Ctrl+C | Shared | `bun examples/mod_desk/listen.ts` |
| [bot_club/main](bot_club/main.ts) | Test six commands with two guest profiles | Shared | `bun examples/bot_club/main.ts` |
