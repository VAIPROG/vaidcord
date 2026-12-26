![VaidCord local development](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/local.webp)

[Project](https://github.com/VAIPROG/vaidcord/blob/main/README.md) · [REST lookup](https://github.com/VAIPROG/vaidcord/blob/main/tools/COVERAGE.md#rest-methods) · [REST tests](https://github.com/VAIPROG/vaidcord/blob/main/docs/rest-checks.md) · [Grafana dashboard](https://github.com/VAIPROG/vaidcord/tree/main/docs/grafana) · [Logging](https://github.com/VAIPROG/vaidcord/blob/main/docs/logging.md) · [SDK quality](https://github.com/VAIPROG/vaidcord/blob/main/docs/quality.md) · [MockCord](https://github.com/VAIPROG/vaidcord/blob/main/mockcord/README.md) · [Intents, webhooks and invites](https://github.com/VAIPROG/vaidcord/blob/main/docs/webhooks.md) · [Middleware and forms](https://github.com/VAIPROG/vaidcord/blob/main/docs/conversations.md) · [REST proxies](https://github.com/VAIPROG/vaidcord/blob/main/docs/proxies.md)

# Build your first bot

Start with a local message. You can try the examples in this checkout without a bot token.
Run each command from the repository root. The examples use current source, which can
include methods missing from older releases.

## Send a message and click a button

Start MockCord in one terminal and leave it running.

```sh
cargo run --locked --manifest-path mockcord/Cargo.toml
```

Open http://127.0.0.1:18081. Pick one command for a second terminal.

| SDK | Command | What to look for |
|---|---|---|
| [Python](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/README.md) | `(cd vaidcord-py && uv run --locked python examples/confirm_a_seat.py)` | A simulated guest confirms in #general. |
| [Rust](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/README.md) | `(cd vaidcord-rust && cargo run --locked --example confirm_a_seat)` | In #scenarios, Luna confirms and the bot replies. |
| [Go](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-go/README.md) | `(cd vaidcord-go && go run ./examples/confirm-a-seat)` | A confirmation in #scenarios and a final message in #general. |
| [TypeScript](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-ts/README.md) | `bun vaidcord-ts/examples/confirm_a_seat.ts` | Click Confirm or Cancel in #general within one minute. |

Select **Event inspector → INTERACTION**. Look for `data.custom_id` and
`member.user.id` in the payload. [Change the buttons or the test user](https://github.com/VAIPROG/vaidcord/blob/main/docs/sdk.md#ask-for-confirmation).

## Find a guide by task

| I want to… | Open | SDK support |
|---|---|---|
| Find a method from a Discord URL | [REST operations by verb and path](https://github.com/VAIPROG/vaidcord/blob/main/tools/COVERAGE.md#rest-methods) | Four SDKs. A dash means no reviewed mapping. |
| Read a real response shape offline | [Stage walkthrough](https://github.com/VAIPROG/vaidcord/blob/main/docs/local.md) and [response models](https://github.com/VAIPROG/vaidcord/blob/main/tools/RESOURCES.md) | All four. Bun returns JSON. |
| Send, edit or search messages | [SDK methods](https://github.com/VAIPROG/vaidcord/blob/main/docs/sdk.md#manage-messages-and-reactions) and [search](https://github.com/VAIPROG/vaidcord/blob/main/docs/sdk.md#search-messages-and-threads) | All four |
| Simulate different people | [Profiles, avatars and local bios](https://github.com/VAIPROG/vaidcord/blob/main/mockcord/README.md#profiles-and-appearance) | All four |
| Organize commands into modules | [Meetup example](https://github.com/VAIPROG/vaidcord/blob/main/docs/sdk.md#split-a-bot-into-feature-modules) | Python, Rust, Go |
| Handle a vote or a partial update | [Reactions](https://github.com/VAIPROG/vaidcord/blob/main/docs/reactions.md) and [Gateway updates](https://github.com/VAIPROG/vaidcord/blob/main/docs/updates.md) | REST and Gateway in four SDKs. |
| Read identity claims or download a widget | [OAuth2 and PNG](https://github.com/VAIPROG/vaidcord/blob/main/docs/oauth.md) | All four SDKs |
| Test a call | [Voice capabilities and examples](https://github.com/VAIPROG/vaidcord/blob/main/docs/voice.md) | Python and Rust support DAVE. Go and Bun share the Rust DAVE radio worker. |
| Add a missing REST method | [Generator guide](https://github.com/VAIPROG/vaidcord/blob/main/tools/README.md) | Rust CLI, four SDK outputs |

## Which server do I need?

**MockCord on 18081** handles the browser chat, profiles, interactive buttons,
event inspection, fault injection and a local audio relay. Restarting clears server data.
If the port is busy, check whether you already have a running instance.

[Browse the examples](https://github.com/VAIPROG/vaidcord/blob/main/docs/examples.md) to choose a managed test or a shared server.

**Discord** needs a real bot token, IDs and channel permissions. Switch only
after the example works locally. [Choose the REST target](https://github.com/VAIPROG/vaidcord/blob/main/mockcord/README.md#choose-a-rest-target).
A generated method can exist even when a local server has no matching endpoint.
