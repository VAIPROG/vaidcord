![VaidCord local development](assets/local.webp)

[Home](../README.md) · [Python](../vaidcord-py/examples/) · [Rust](../vaidcord-rust/examples/) · [Go](../vaidcord-go/examples/) · [TypeScript](../vaidcord-ts/examples/)

# Pick a bot to build

Use the checkout for 1.0.0rc1. Start in the repository root with a current Rust toolchain.
For Python install uv and Python 3.12+. The other clients use Cargo, Go 1.26.2+ or Bun 1.4.4+.

## Make a command answer

```sh
cargo install --locked --path mockcord
cd vaidcord-py
uv run --locked python examples/Your_First_ECHO_bot.py
```

Expect `hello`. [Echo](../vaidcord-py/examples/Your_First_ECHO_bot.py) registers a command,
sends it a simulated message and checks the reply. Change the command name in both
the decorator and the test input. Leave the expected reply unchanged to catch regressions.

Each Python example below starts and stops a private MockCord process. Leave port 18081 free.
Run the next commands from **vaidcord-py**. None needs a Discord token.

## Add a library in one file

```sh
uv run --locked --extra examples python examples/Byte_Bistro.py
```

Replace the filename to try another command. The examples extra installs all four optional libraries.

| Source | Input | Lesson |
|---|---|---|
| [Byte_Bistro.py](../vaidcord-py/examples/Byte_Bistro.py) | `!size 1500` | Format byte counts with humanize |
| [Emoji_Translator.py](../vaidcord-py/examples/Emoji_Translator.py) | `!emoji :rocket:` | Resolve emoji aliases with emoji |
| [Slug_Shop.py](../vaidcord-py/examples/Slug_Shop.py) | `!slug Game Night!` | Make a URL slug with python-slugify |

## Split commands from business logic

```sh
uv run --locked --extra examples python -m examples.typo_detective
```

Replace the module after `examples.` with any name below. Start in `__main__.py`
for the test conversation, follow the handler in `commands.py` and change the rules
in `logic.py`. The first four bots also work without `--extra examples`.

| Module | Try | What to change |
|---|---|---|
| [pocket_arcade](../vaidcord-py/examples/pocket_arcade/) | `!play`, then `!play reset` | Scoring |
| [quiet_library](../vaidcord-py/examples/quiet_library/) | `!book borrow Dune` | Lending rules |
| [pizza_party](../vaidcord-py/examples/pizza_party/) | `!pizza olive` | How a guest changes a vote |
| [tiny_todos](../vaidcord-py/examples/tiny_todos/) | `!todo add Tea` | Per-user queues |
| [typo_detective](../vaidcord-py/examples/typo_detective/) | `!help jion` | RapidFuzz suggestions for misspelled commands |

## Test two bots together

```sh
uv run --locked python examples/Two_Bots_One_Room.py
uv run --locked python -m examples.moon_base
```

[One file](../vaidcord-py/examples/Two_Bots_One_Room.py) checks who replied,
renames the room and deletes it. [Moon Base](../vaidcord-py/examples/moon_base/)
moves crew setup and cleanup into a separate module. Use that pattern to share test fixtures.

## Watch a shared server

Return to the repository root. Start `cargo run --locked --manifest-path mockcord/Cargo.toml`
and open http://127.0.0.1:18081. Run one command at a time from a second terminal at the root.

| Client | Command | Scenario |
|---|---|---|
| Python | `(cd vaidcord-py && uv run --locked python examples/confirm_local.py)` | Confirm a button as a guest |
| Rust | `(cd vaidcord-rust && cargo run --locked --example party_room)` | Create a room with Orbit |
| Go | `(cd vaidcord-go && go run ./examples/mission-control)` | Send a launch message as Pilot |
| TypeScript | `bun vaidcord-ts/examples/Orbit_and_Tempo.ts` | Check replies from two bots |

Temporary rooms can disappear before the browser refreshes. Check the terminal for results.
For manual interaction run `bun vaidcord-ts/examples/confirm.ts` and click a button in #general within a minute.

## Next steps

- [Keep your local server running or let Python manage it](local.md)
- [Compare button handlers and routers](sdk.md)
- [Run the four webhook clients against a local recorder](webhooks.md)
- [Test the voice codec before joining a real call](voice.md)

Only use real credentials with examples marked live. Echo accepts `--live` and
reads `DISCORD_BOT_TOKEN`. Enable Message Content in the Developer Portal for text commands.
