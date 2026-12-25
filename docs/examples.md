![VaidCord local development](assets/local.webp)

[Home](../README.md) · [Python](../vaidcord-py/examples/) · [Rust](../vaidcord-rust/examples/) · [Go](../vaidcord-go/examples/) · [TypeScript](../vaidcord-ts/examples/)

# Pick a bot to build

Use the checkout for 1.0.0 RC1. Start in the repository root with a current Rust toolchain.
For Python install uv and Python 3.12+. The other clients use Cargo, Go 1.26.12+ or Bun 1.4.4+.

## Update a status message

Start MockCord with `cargo run --locked --manifest-path mockcord/Cargo.toml`.
In another terminal, run one example from the repository root.

| SDK | Bind the channel | Run the example |
|---|---|---|
| [Python](../vaidcord-py/examples/status_board.py) | `chat = bot.chat(123)` | `(cd vaidcord-py && uv run --locked python examples/status_board.py)` |
| [Rust](../vaidcord-rust/examples/status_board.rs) | `let chat = api.chat(123);` | `(cd vaidcord-rust && cargo run --locked --example status_board)` |
| [Go](../vaidcord-go/examples/status-board/main.go) | `chat := client.Chat("123")` | `(cd vaidcord-go && go run ./examples/status-board)` |
| [TypeScript](../vaidcord-ts/examples/status_board.ts) | `const chat = api.chat("123");` | `(cd vaidcord-ts && bun examples/status_board.ts)` |

Each example calls `typing`, posts with `say`, then uses `pin`, `edit` and `get`
to check the update. It adds a 🎧 with `react`, checks a [simulated super reaction](reactions.md#send-a-super-reaction), sends a `reply` and cleans up
with `unreact`, `unpin` and `delete`. Go uses capitalized names and takes
a context first. The examples exit silently on success.

These text helpers suppress mentions, including the reply ping. Use the
underlying message API for embeds and components. On a real server, check
the bot's Pin Messages permission before pinning.

## Start with a shared server

From the repository root run `cargo run --locked --manifest-path mockcord/Cargo.toml`.
Leave it running and open a second terminal in the same directory. Pick one column.
These examples run locally with synthetic users. Each creates a temporary room,
prints the exchange, checks every reply and removes the room.

| SDK | Mod Desk | Bot Club |
|---|---|---|
| Python | [Source](../vaidcord-py/examples/mod_desk/) · `(cd vaidcord-py && uv run --locked python -m examples.mod_desk)` | [Five individual Python modules](#split-commands-from-business-logic) plus [Echo](#make-a-command-answer) |
| Rust | [Source](../vaidcord-rust/examples/mod_desk/) · `(cd vaidcord-rust && cargo run --locked --example mod_desk)` | [Source](../vaidcord-rust/examples/bot_club/) · `(cd vaidcord-rust && cargo run --locked --example bot_club)` |
| Go | [Source](../vaidcord-go/examples/mod-desk/) · `(cd vaidcord-go && go run ./examples/mod-desk)` | [Source](../vaidcord-go/examples/bot-club/) · `(cd vaidcord-go && go run ./examples/bot-club)` |
| TypeScript | [Source](../vaidcord-ts/examples/mod_desk/) · `bun vaidcord-ts/examples/mod_desk/main.ts` | [Source](../vaidcord-ts/examples/bot_club/) · `bun vaidcord-ts/examples/bot_club/main.ts` |

### Mod Desk

A member sends `!report spam` or `!report abuse`. The desk creates a numbered case
and accepts one open case per member. Only test user 77 can run `!queue` to count
open cases or `!close 1` to resolve one. A second close must fail.

Run [the interactive listener](../vaidcord-ts/examples/mod_desk/listen.ts) with
`bun vaidcord-ts/examples/mod_desk/listen.ts`. Open http://127.0.0.1:18081 and type
`!report spam` in #general. Try `!close 1` as a guest. Expect `Staff only`.
Press Ctrl+C to stop. The four scripted demos also play the staff role.

The [11-step conversation](../tools/mod-desk.json) contains user ID, input and expected reply.
Change a row and rerun to test a rule. Python feeds its dispatcher. The other
runners call their handler with the message returned by MockCord and post the result.

This teaching example has one in-memory queue. Reports contain only a category.
Use fictional data in the shared channel. Before deploying, move reports to a
private channel, check guild permissions on every staff command, scope storage by
guild and persist a case history. MockCord IDs can be simulated by any local client.

### Bot Club

[19 checks](../tools/bot-club.json) exercise six commands across two guests in Rust, Go and TypeScript.
Start with the entry point, then open the club module to change a rule.

| Command | What to observe |
|---|---|
| `!echo hello` | The reply contains just the argument |
| `!play`, `!play reset` | Resetting one score leaves the other player alone |
| `!book borrow Dune`, `!book return Dune` | Only the borrower can return a title |
| `!pizza mushroom`, `!pizza olive` | Changing a vote removes the previous choice |
| `!todo add Tea`, `!todo done` | Each member gets a queue |
| `!help jion` | An adjacent letter swap suggests !join. Python uses RapidFuzz for broader matching |

## Make a command answer

Stop the shared server first. The following Python examples manage their own process.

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
| Python | `(cd vaidcord-py && uv run --locked python examples/confirm_a_seat.py)` | Confirm a button as a guest |
| Rust | `(cd vaidcord-rust && cargo run --locked --example host_a_party)` | Create a room with Orbit |
| Go | `(cd vaidcord-go && go run ./examples/launch-a-room)` | Send a launch message as Pilot |
| TypeScript | `bun vaidcord-ts/examples/two_bots_one_room.ts` | Check replies from two bots |

Temporary rooms can disappear before the browser refreshes. Check the terminal for results.
For manual interaction run `bun vaidcord-ts/examples/confirm_a_seat.ts` and click a button in #general within a minute.

## Next steps

- [Keep your local server running or let Python manage it](local.md)
- [Compare button handlers and routers](sdk.md)
- [Run the four webhook clients against a local recorder](webhooks.md)
- [Test the voice codec before joining a real call](voice.md)

Only use real credentials with examples marked live. Echo accepts `--live` and
reads `DISCORD_BOT_TOKEN`. Enable Message Content in the Developer Portal for text commands.
