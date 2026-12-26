![VaidCord heroine, robot and project logo](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/vaidcord.png)

# VaidCord Community SDK

[![CI](https://github.com/VAIPROG/vaidcord/actions/workflows/ci.yml/badge.svg)](https://github.com/VAIPROG/vaidcord/actions/workflows/ci.yml)
[![PyPI](https://img.shields.io/pypi/v/vaidcord?label=PyPI&color=3775A9)](https://pypi.org/project/vaidcord/)
[![crates.io](https://img.shields.io/crates/v/vaidcord?label=crates.io&color=E6803E)](https://crates.io/crates/vaidcord)
[![Go Reference](https://pkg.go.dev/badge/github.com/VAIPROG/vaidcord/vaidcord-go.svg)](https://pkg.go.dev/github.com/VAIPROG/vaidcord/vaidcord-go)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](https://github.com/VAIPROG/vaidcord/blob/main/LICENSE)

[![SDK quality](https://github.com/VAIPROG/vaidcord/actions/workflows/quality.yml/badge.svg)](https://github.com/VAIPROG/vaidcord/actions/workflows/quality.yml)
[![MockCord builds](https://github.com/VAIPROG/vaidcord/actions/workflows/mockcord-binaries.yml/badge.svg)](https://github.com/VAIPROG/vaidcord/actions/workflows/mockcord-binaries.yml)
[![TypeScript on Bun](https://img.shields.io/badge/TypeScript-Bun%201.4.4%2B-3178c6?logo=typescript&logoColor=white)](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-ts/README.md)
[![npm staging](https://github.com/VAIPROG/vaidcord/actions/workflows/publish-npm.yml/badge.svg)](https://github.com/VAIPROG/vaidcord/actions/workflows/publish-npm.yml)

Build Discord bots in **Python**, **Rust**, **Go** or **TypeScript on Bun**.
Run them against MockCord to inspect events, switch users and test reconnects
before you give a bot access to your server.

**1.0.0** · [Release notes](https://github.com/VAIPROG/vaidcord/releases) · [Match SDK methods](https://github.com/VAIPROG/vaidcord/blob/main/docs/sdk.md) · [Format a checklist](https://github.com/VAIPROG/vaidcord/blob/main/docs/sdk.md#format-a-checklist)

## Choose an SDK

| SDK | Examples | Gateway and voice |
|---|---|---|
| [Python](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/README.md) | [Commands, FSM and audio](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-py/examples) | Gateway, playback, recording and DAVE |
| [Rust](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/README.md) | [Routers, events and calls](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-rust/examples) | Gateway and full-duplex DAVE with the voice feature |
| [Go](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-go/README.md) | [Modules and transport](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-go/examples) | Gateway, optional RTP helpers and DAVE playback and listening via the Rust worker. |
| [TypeScript](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-ts/README.md) · `bun add vaidcord@1.0.0` | [Bun 1.4.4+ examples](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-ts/examples) | REST, JSON Gateway v10, MockCord and DAVE playback and listening via the Rust worker. |

## Try a button without a Discord token

From the repository root, start the local server with Rust stable.

```sh
cargo run --locked --manifest-path mockcord/Cargo.toml
```

Open [MockCord](http://127.0.0.1:18081), then run one example in another terminal.

| SDK | Command | What to look for |
|---|---|---|
| [Python](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/README.md) | `(cd vaidcord-py && uv run --locked python examples/confirm_a_seat.py)` | A simulated guest confirms in #general. |
| [Rust](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-rust/README.md) | `(cd vaidcord-rust && cargo run --locked --example confirm_a_seat)` | In #scenarios, Luna confirms and the bot replies. |
| [Go](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-go/README.md) | `(cd vaidcord-go && go run ./examples/confirm-a-seat)` | A confirmation in #scenarios and a final message in #general. |
| [TypeScript](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-ts/README.md) | `bun vaidcord-ts/examples/confirm_a_seat.ts` | Click Confirm or Cancel in #general within one minute. |

[Update a status message](https://github.com/VAIPROG/vaidcord/blob/main/docs/examples.md#update-a-status-message) · [Build a moderation bot](https://github.com/VAIPROG/vaidcord/blob/main/docs/examples.md) · [Test audio](https://github.com/VAIPROG/vaidcord/blob/main/docs/voice.md)

![MockCord local chat with channels and bot profiles](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/mockcord.png)

## Documentation

- [Grafana dashboard](https://github.com/VAIPROG/vaidcord/tree/main/docs/grafana) shows Discord REST traffic by status, retries and p10–p99 latency in Python, Rust, Go and TypeScript.
- [Logging](https://github.com/VAIPROG/vaidcord/blob/main/docs/logging.md) covers terminal colors, log levels and custom handlers for all four SDKs.
- [First run and troubleshooting](https://github.com/VAIPROG/vaidcord/blob/main/docs/README.md) walks through a button interaction in all four SDKs.
- [SDK cookbook](https://github.com/VAIPROG/vaidcord/blob/main/docs/sdk.md) compares method names across languages.
- [REST lookup](https://github.com/VAIPROG/vaidcord/blob/main/tools/COVERAGE.md#rest-methods) maps each Discord path to its SDK methods.
- [MockCord](https://github.com/VAIPROG/vaidcord/blob/main/mockcord/README.md) lets you switch test users, inspect events and simulate failures.
- [Gateway](https://github.com/VAIPROG/vaidcord/blob/main/docs/updates.md) covers event handlers, reconnects and command limits.
- [OAuth2 and widgets](https://github.com/VAIPROG/vaidcord/blob/main/docs/oauth.md) covers access tokens, application info, keys and PNG downloads.
- [Voice](https://github.com/VAIPROG/vaidcord/blob/main/docs/voice.md) explains codecs, encryption and live checks.
- [Architecture](https://github.com/VAIPROG/vaidcord/blob/main/UNITED.md) and [code generation](https://github.com/VAIPROG/vaidcord/blob/main/tools/README.md) cover the implementation.

## Contributing

[How to contribute](https://github.com/VAIPROG/vaidcord/blob/main/CONTRIBUTING.md) · [Code of Conduct](https://github.com/VAIPROG/vaidcord/blob/main/CODE_OF_CONDUCT.md) · [Report a security concern](https://github.com/VAIPROG/vaidcord/blob/main/SECURITY.md)
