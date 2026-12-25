![VaidCord heroine, robot and project logo](docs/assets/vaidcord.png)

# VaidCord Community SDK

[![CI](https://github.com/VAIPROG/vaidcord/actions/workflows/ci.yml/badge.svg)](https://github.com/VAIPROG/vaidcord/actions/workflows/ci.yml)
[![PyPI](https://img.shields.io/pypi/v/vaidcord?label=PyPI&color=3775A9)](https://pypi.org/project/vaidcord/)
[![crates.io](https://img.shields.io/crates/v/vaidcord?label=crates.io&color=E6803E)](https://crates.io/crates/vaidcord)
[![Go Reference](https://pkg.go.dev/badge/github.com/VAIPROG/vaidcord/vaidcord-go.svg)](https://pkg.go.dev/github.com/VAIPROG/vaidcord/vaidcord-go)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

[![SDK quality](https://github.com/VAIPROG/vaidcord/actions/workflows/quality.yml/badge.svg)](https://github.com/VAIPROG/vaidcord/actions/workflows/quality.yml)
[![MockCord builds](https://github.com/VAIPROG/vaidcord/actions/workflows/mockcord-binaries.yml/badge.svg)](https://github.com/VAIPROG/vaidcord/actions/workflows/mockcord-binaries.yml)
[![TypeScript on Bun](https://img.shields.io/badge/TypeScript-Bun%201.4.4%2B-3178c6?logo=typescript&logoColor=white)](vaidcord-ts/README.md)
[![npm staging](https://github.com/VAIPROG/vaidcord/actions/workflows/publish-npm.yml/badge.svg)](https://github.com/VAIPROG/vaidcord/actions/workflows/publish-npm.yml)

Build Discord bots in **Python**, **Rust**, **Go** or **TypeScript on Bun**.
Run them against MockCord to inspect events, switch users and test reconnects
before you give a bot access to your server.

**1.0.0 RC1** · [Release notes](https://github.com/VAIPROG/vaidcord/releases) · [Match SDK methods](docs/sdk.md) · [Format a checklist](docs/sdk.md#format-a-checklist)

## Choose an SDK

| SDK | Examples | Gateway and voice |
|---|---|---|
| [Python](vaidcord-py/README.md) | [Commands, FSM and audio](vaidcord-py/examples) | Gateway, playback, recording and DAVE |
| [Rust](vaidcord-rust/README.md) | [Routers, events and calls](vaidcord-rust/examples) | Gateway and full-duplex DAVE with the voice feature |
| [Go](vaidcord-go/README.md) | [Modules and transport](vaidcord-go/examples) | Gateway, optional RTP helpers and DAVE playback and listening via the Rust worker. |
| [TypeScript](vaidcord-ts/README.md) | [Bun 1.4.4+ examples](vaidcord-ts/examples) | REST, JSON Gateway v10, MockCord and DAVE playback and listening via the Rust worker. |

## Try a button without a Discord token

From the repository root, start the local server with Rust stable.

```sh
cargo run --locked --manifest-path mockcord/Cargo.toml
```

Open [MockCord](http://127.0.0.1:18081), then run one example in another terminal.

| SDK | Command | What to look for |
|---|---|---|
| [Python](vaidcord-py/README.md) | `(cd vaidcord-py && uv run --locked python examples/confirm_a_seat.py)` | A simulated guest confirms in #general. |
| [Rust](vaidcord-rust/README.md) | `(cd vaidcord-rust && cargo run --locked --example confirm_a_seat)` | In #scenarios, Luna confirms and the bot replies. |
| [Go](vaidcord-go/README.md) | `(cd vaidcord-go && go run ./examples/confirm-a-seat)` | A confirmation in #scenarios and a final message in #general. |
| [TypeScript](vaidcord-ts/README.md) | `bun vaidcord-ts/examples/confirm_a_seat.ts` | Click Confirm or Cancel in #general within one minute. |

[Update a status message](docs/examples.md#update-a-status-message) · [Build a moderation bot](docs/examples.md) · [Test audio](docs/voice.md)

![MockCord local chat with channels and bot profiles](docs/assets/mockcord.png)

## Documentation

- [First run and troubleshooting](docs/README.md) walks through a button interaction in all four SDKs.
- [SDK cookbook](docs/sdk.md) compares method names across languages.
- [REST lookup](tools/COVERAGE.md#rest-methods) maps each Discord path to its SDK methods.
- [MockCord](mockcord/README.md) lets you switch test users, inspect events and simulate failures.
- [Gateway](docs/updates.md) covers event handlers, reconnects and command limits.
- [OAuth2 and widgets](docs/oauth.md) covers access tokens, application info, keys and PNG downloads.
- [Voice](docs/voice.md) explains codecs, encryption and live checks.
- [Architecture](UNITED.md) and [code generation](tools/README.md) cover the implementation.

## Contributing

[How to contribute](CONTRIBUTING.md) · [Code of Conduct](CODE_OF_CONDUCT.md) · [Report a security concern](SECURITY.md)
