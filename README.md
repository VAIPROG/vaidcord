![VaidCord heroine, robot and project logo](docs/assets/vaidcord.png)

# VaidCord Community SDK

[![CI](https://github.com/VAIPROG/vaidcord/actions/workflows/ci.yml/badge.svg)](https://github.com/VAIPROG/vaidcord/actions/workflows/ci.yml)
[![PyPI](https://img.shields.io/pypi/v/vaidcord?label=PyPI&color=3775A9)](https://pypi.org/project/vaidcord/)
[![crates.io](https://img.shields.io/crates/v/vaidcord?label=crates.io&color=E6803E)](https://crates.io/crates/vaidcord)
[![Go Reference](https://pkg.go.dev/badge/github.com/VAIPROG/vaidcord/vaidcord-go.svg)](https://pkg.go.dev/github.com/VAIPROG/vaidcord/vaidcord-go)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

Build Discord bots in Python, Go or Rust. Start with a local HTTP request.
You can run the example without a Discord account or bot token.

```sh
cd vaidcord-py
uv run --locked python examples/local_stage.py
```

You should see `42 Sound check` and `['US West']`. The example starts a
mock server, reads a stage, tests an empty region list and shuts down.

[MockCord and TypeScript preview](mockcord/README.md) ·
[API coverage](tools/COVERAGE.md) · [SDK names](docs/sdk.md) · [Voice guide](docs/voice.md) · [Run all three clients locally](docs/local.md) · [Rust reactions](docs/reactions.md) · [Typed REST methods](tools/RESOURCES.md) · [Generate clients](tools/README.md)

## Choose an SDK

| SDK | Start here | Voice support |
| --- | --- | --- |
| [Python](vaidcord-py/README.md) | [Examples](vaidcord-py/examples) and the [mock server](docs/local.md) | Playback, receive and a DAVE adapter |
| [Go](vaidcord-go/) | [Examples](vaidcord-go/examples) | RTP transport and playback helpers |
| [Rust](vaidcord-rust/) | [Examples](vaidcord-rust/examples) | [DAVE v1 and full-duplex PCM/Opus](docs/voice.md) |

Go and Rust still need separate DAVE support for encrypted calls.
The local stage example reads metadata over HTTP. It never joins a call.

## Documentation

- [`UNITED.md`](UNITED.md) — single, cross-language description of the
  framework's architecture and conventions. Start here.
- `vaidcord-py/docs/` — Python-specific reference (filters, middleware,
  voice, OAuth2, DAVE).
- `vaidcord-rust/` — inline rustdoc; run `cargo doc --open --no-deps` from
  inside the directory.
- `vaidcord-go/` — inline godoc; run `go doc ./...` from inside the
  directory.

## Getting started (Python)

```bash
cd vaidcord-py
uv sync --locked --extra dev --extra voice
uv run --no-sync python -m pytest -q
uv run python examples/mock_server_ui.py   # then open http://127.0.0.1:18080
```

Then read [`vaidcord-py/README.md`](vaidcord-py/README.md) and the docs in
[`vaidcord-py/docs/`](vaidcord-py/docs/).

## Getting started (Rust)

```bash
cd vaidcord-rust
cargo test
cargo run --example decorator_router
```

## Getting started (Go)

```bash
cd vaidcord-go
go test ./...
go run ./examples/router-middleware
```

## Contributing

[How to contribute](CONTRIBUTING.md) · [Code of Conduct](CODE_OF_CONDUCT.md) · [Report a security concern](SECURITY.md)
