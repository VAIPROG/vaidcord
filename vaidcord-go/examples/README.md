# Go recipes

[All SDKs](https://github.com/VAIPROG/vaidcord/blob/main/docs/examples.md) · [Mod Desk walkthrough](https://github.com/VAIPROG/vaidcord/blob/main/docs/examples.md#mod-desk) · [Bot Club commands](https://github.com/VAIPROG/vaidcord/blob/main/docs/examples.md#bot-club)

Run commands from **vaidcord-go** in the checkout. For shared examples,
[start MockCord](https://github.com/VAIPROG/vaidcord/blob/main/docs/local.md) in another terminal. Offline examples need
no server. The [webhook recorder](https://github.com/VAIPROG/vaidcord/blob/main/docs/webhooks.md) launches its own clients.

Live examples read DISCORD_BOT_TOKEN. Use a test guild.

| Source | Try this | Environment | Run |
|---|---|---|---|
| [show-bot-profile](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-go/examples/show-bot-profile) | Fetch the current bot with a ten-second timeout | Live Discord | `go run ./examples/show-bot-profile` |
| [run-gateway-bot](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-go/examples/run-gateway-bot) | Reply to text and slash ping events | Live Discord | `go run ./examples/run-gateway-bot` |
| [inspect-stage](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-go/examples/inspect-stage) | Read a stage and check its channel ID | Shared | `go run ./examples/inspect-stage` |
| [build-message-card](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-go/examples/build-message-card) | Compare formatting with Rust and Python | Offline | `go run ./examples/build-message-card` |
| [launch-a-room](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-go/examples/launch-a-room) | Send a message as Pilot and clean up | Shared | `go run ./examples/launch-a-room` |
| [confirm-a-seat](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-go/examples/confirm-a-seat) | Process a confirmation click | Shared | `go run ./examples/confirm-a-seat` |
| [split-command-modules](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-go/examples/split-command-modules) | Include a hello router in a dispatcher | Offline | `go run ./examples/split-command-modules` |
| [owner-only-command](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-go/examples/owner-only-command) | Inject the owner ID into an admin router | Offline | `go run ./examples/owner-only-command` |
| [route-chat-commands](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-go/examples/route-chat-commands) | Filter messages by prefix | Offline | `go run ./examples/route-chat-commands` |
| [trace-middleware](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-go/examples/trace-middleware) | Inspect middleware execution order | Offline | `go run ./examples/trace-middleware` |
| [inspect-voice-transport](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-go/examples/inspect-voice-transport) | Inspect transport and packet encryption | Offline | `go run -tags voice ./examples/inspect-voice-transport` |
| [verify-webhooks](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-go/examples/verify-webhooks) | Verify webhook and invite requests | Recorder | `(cd ../vaidcord-py && uv run --extra dev python ../mockcord/tests/webhooks.py)` |
| [mod-desk](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-go/examples/mod-desk) | Open reports and enforce staff checks | Shared | `go run ./examples/mod-desk` |
| [bot-club](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-go/examples/bot-club) | Track per-user scores, loans, votes and tasks | Shared | `go run ./examples/bot-club` |
