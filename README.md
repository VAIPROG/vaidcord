![VaidCord heroine, robot and project logo](docs/assets/vaidcord.png)

# VaidCord Community SDK

[![CI](https://github.com/VAIPROG/vaidcord/actions/workflows/ci.yml/badge.svg)](https://github.com/VAIPROG/vaidcord/actions/workflows/ci.yml)
[![PyPI](https://img.shields.io/pypi/v/vaidcord?label=PyPI&color=3775A9)](https://pypi.org/project/vaidcord/)
[![crates.io](https://img.shields.io/crates/v/vaidcord?label=crates.io&color=E6803E)](https://crates.io/crates/vaidcord)
[![Go Reference](https://pkg.go.dev/badge/github.com/VAIPROG/vaidcord/vaidcord-go.svg)](https://pkg.go.dev/github.com/VAIPROG/vaidcord/vaidcord-go)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

Build Discord bots with Python, Rust, Go or TypeScript on Bun. This checkout targets
**1.0.0**. Try a command locally before setting up a Discord application.

[Update a status message in all four SDKs](docs/examples.md#update-a-status-message) · [Release checklist](docs/release-1.0.md)

## Your first echo

Install Rust and uv, then run these commands from the repository root.

```sh
cargo install --locked --path mockcord
cd vaidcord-py
uv run --locked python examples/Your_First_ECHO_bot.py
```

The bot receives `!echo hello`, checks its own reply and prints `hello`.
[Try Mod Desk, Bot Club or a two-bot test](docs/examples.md) · [Open the browser chat](docs/local.md)

![MockCord local chat with channels and bot profiles](docs/assets/mockcord.png)

## Choose an SDK

| SDK | Examples | Gateway and voice |
|---|---|---|
| [Python](vaidcord-py/README.md) | [Commands, FSM and audio](vaidcord-py/examples) | Gateway, playback, recording and DAVE |
| [Rust](vaidcord-rust/README.md) | [Routers, events and calls](vaidcord-rust/examples) | Gateway and full-duplex DAVE with the voice feature |
| [Go](vaidcord-go/README.md) | [Modules and transport](vaidcord-go/examples) | Gateway, optional RTP helpers and DAVE playback and listening via the Rust worker. |
| [TypeScript](vaidcord-ts/README.md) | [Bun 1.4.4+ examples](vaidcord-ts/examples) | REST, JSON Gateway v10, MockCord and DAVE playback and listening via the Rust worker. |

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
