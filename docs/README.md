![VaidCord local development](assets/local.webp)

[Project](../README.md) · [REST lookup](../tools/COVERAGE.md#rest-methods) · [MockCord](../mockcord/README.md) · [Intents, webhooks and invites](webhooks.md) · [Middleware and forms](conversations.md)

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
| [Python](../vaidcord-py/README.md) | `(cd vaidcord-py && uv run --locked python examples/confirm_local.py)` | A simulated guest confirms in #general. |
| [Rust](../vaidcord-rust/README.md) | `(cd vaidcord-rust && cargo run --locked --example mockcord)` | In #scenarios, Luna confirms and the bot replies. |
| [Go](../vaidcord-go/README.md) | `(cd vaidcord-go && go run ./examples/mockcord)` | A confirmation in #scenarios and a final message in #general. |
| [TypeScript](../vaidcord-ts/README.md) | `bun vaidcord-ts/examples/confirm.ts` | Click Confirm or Cancel in #general within one minute. |

Select **Event inspector → INTERACTION**. Look for `data.custom_id` and
`member.user.id` in the payload. [Change the buttons or the test user](sdk.md#ask-for-confirmation).

## Find a guide by task

| I want to… | Open | SDK support |
|---|---|---|
| Find a method from a Discord URL | [REST operations by verb and path](../tools/COVERAGE.md#rest-methods) | Four SDKs. A dash means no reviewed mapping. |
| Read a real response shape offline | [Stage walkthrough](local.md) and [response models](../tools/RESOURCES.md) | All four. Bun returns JSON. |
| Send, edit or search messages | [SDK methods](sdk.md#manage-messages-and-reactions) and [search](sdk.md#search-messages-and-threads) | All four |
| Simulate different people | [Profiles, avatars and local bios](../mockcord/README.md#profiles-and-appearance) | All four |
| Organize commands into modules | [Meetup example](sdk.md#split-a-bot-into-feature-modules) | Python, Rust, Go |
| Handle a vote or a partial update | [Reactions](reactions.md) and [Gateway updates](updates.md) | REST and Gateway in four SDKs. |
| Read identity claims or download a widget | [OAuth2 and PNG](oauth.md) | All four SDKs |
| Test a call | [Voice capabilities and examples](voice.md) | Python and Rust support DAVE. Go has transport helpers. Bun tests the local PCM relay. |
| Add a missing REST method | [Generator guide](../tools/README.md) | Rust CLI, four SDK outputs |

## Which server do I need?

**MockCord on 18081** handles the browser chat, profiles, interactive buttons,
event inspection, fault injection and a local audio relay. Restarting clears server data.
If the port is busy, check whether you already have a running instance.

**The Python fixture on 18080** serves sample REST responses for stages,
templates and reactions. [Start it here](local.md#start-with-python).
A 404 from one local server can mean the example needs the other one.

**Discord** needs a real bot token, IDs and channel permissions. Switch only
after the example works locally. [Choose the REST target](../mockcord/README.md#choose-a-rest-target).
A generated method can exist even when a local server has no matching endpoint.
