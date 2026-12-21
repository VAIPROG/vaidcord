# Go recipes

[All SDKs](../../docs/examples.md) · [Mod Desk walkthrough](../../docs/examples.md#mod-desk) · [Bot Club commands](../../docs/examples.md#bot-club)

Run commands from **vaidcord-go** in the checkout. For shared examples,
[start MockCord](../../docs/local.md) in another terminal. Offline examples need
no server. The [webhook recorder](../../docs/webhooks.md) launches its own clients.

Live examples read DISCORD_BOT_TOKEN. Use a test guild.

| Source | Try this | Environment | Run |
|---|---|---|---|
| [show-bot-profile](show-bot-profile/) | Fetch the current bot with a ten-second timeout | Live Discord | `go run ./examples/show-bot-profile` |
| [run-gateway-bot](run-gateway-bot/) | Reply to text and slash ping events | Live Discord | `go run ./examples/run-gateway-bot` |
| [inspect-stage](inspect-stage/) | Read a stage and check its channel ID | Shared | `go run ./examples/inspect-stage` |
| [build-message-card](build-message-card/) | Compare formatting with Rust and Python | Offline | `go run ./examples/build-message-card` |
| [launch-a-room](launch-a-room/) | Send a message as Pilot and clean up | Shared | `go run ./examples/launch-a-room` |
| [confirm-a-seat](confirm-a-seat/) | Process a confirmation click | Shared | `go run ./examples/confirm-a-seat` |
| [split-command-modules](split-command-modules/) | Include a hello router in a dispatcher | Offline | `go run ./examples/split-command-modules` |
| [owner-only-command](owner-only-command/) | Inject the owner ID into an admin router | Offline | `go run ./examples/owner-only-command` |
| [route-chat-commands](route-chat-commands/) | Filter messages by prefix | Offline | `go run ./examples/route-chat-commands` |
| [trace-middleware](trace-middleware/) | Inspect middleware execution order | Offline | `go run ./examples/trace-middleware` |
| [inspect-voice-transport](inspect-voice-transport/) | Inspect transport and packet encryption | Offline | `go run -tags voice ./examples/inspect-voice-transport` |
| [verify-webhooks](verify-webhooks/) | Verify webhook and invite requests | Recorder | `(cd ../vaidcord-py && uv run --extra dev python ../mockcord/tests/webhooks.py)` |
| [mod-desk](mod-desk/) | Open reports and enforce staff checks | Shared | `go run ./examples/mod-desk` |
| [bot-club](bot-club/) | Track per-user scores, loans, votes and tasks | Shared | `go run ./examples/bot-club` |
