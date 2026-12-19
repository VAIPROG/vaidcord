# Contributing to VaidCord

A working example, a typo fix, a reproducible bug and a new SDK feature are
all welcome. You can open a small PR directly. For a new dependency, a public
API redesign or a change to the wire protocol, an issue with one concrete
use case helps us agree on the direction before you spend time implementing it.

We build Discord bot SDKs. Changes should respect Discord's rules, protect
user privacy and keep existing applications working. A maintainer may decline
a change that conflicts with these goals. Explain the trade-off so we can
look for another way to solve the original problem.

## From a checkout to a PR

1. Branch from `dev` and target `dev` in your PR. Releases come from `main`. Pick one problem and describe what a user sees.
2. For a bug, add the smallest failing case you can. Use the [local server](docs/local.md)
   where possible. You do not need a production bot or access to our guild.
3. Compare [the SDK names](docs/sdk.md). Preserve existing calls when adding
   aliases. For generated endpoints, edit the [generator inputs](tools/README.md)
   and include the regenerated files.
4. Run the relevant checks below. Tell reviewers about any checks you skipped.
5. Open a PR with a short example or a before-and-after result. Respond to
   review questions and update the example if behavior changes.

Run each command from the directory in the first column.

| Directory | Check |
| --- | --- |
| `vaidcord-py` | `uv run --locked --extra dev --extra voice pytest -q` and `uv run --extra dev ruff check src tests examples` |
| `vaidcord-go` | `go test -race ./...` and `go vet ./...` |
| `vaidcord-rust` | `cargo test --locked` and `cargo clippy --all-targets --all-features -- -D warnings` |
| `vaidcord-rust` | `cargo run --locked --features voice-test --example simulate_voice_call` with libopus installed |
| `tools/routegen` | `cargo test --locked` and `cargo run --locked -- --check` |

## AI and other development tools

Linus Torvalds described his preference for a “just a tool” approach in
[a Linux kernel mailing list discussion](https://lkml.iu.edu/hypermail/linux/kernel/2601.0/04650.html).
Here is how we apply that idea to VaidCord.

Use tools that help you. You own the contribution. Read the diff, verify the
APIs exist, run the relevant examples and be ready to explain the choices.
If a tool helped uncover a bug, include the reproducer. If you could only
test on a mock, say so. Never send secrets or other people's audio to a tool.
Reviewers should point to concrete issues in the work and explain how to
resolve them. Speculation about who typed a line does not help review it.

## Labels and licensing

[labels.json](.github/labels.json) lists issue and PR labels. Use an area
such as VOICE alongside a language when helpful. Maintainers assign P0–P3.
The file is a catalog. Editing it does not modify GitHub settings.

By contributing, you agree that your work can be distributed under the
[MIT license](LICENSE). Respect the [Code of Conduct](CODE_OF_CONDUCT.md)
and use the [private reporting route](SECURITY.md) for security problems.
