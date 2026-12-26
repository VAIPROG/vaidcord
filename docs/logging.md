[Guides](README.md) · [Gateway](updates.md) · [Voice](voice.md)

# Follow a bot across reconnects

A bot can lose its WebSocket and resume without losing a Discord session.
Watch the module and the level to tell a retry from a failed login.

```text
27/12/2026 14:08:02:007 :: [      12.500 ms ] :: [ SUCCESS  ] :: [ radio                    ] :: [ vaidcord.voice           ] :: [ Connected ] :: [ abc ]
```

The UTC timestamp ends in milliseconds. Set the date pattern with DD, MM and YYYY.
A dash marks missing context, including an unknown duration. The banner is off by
default. Enable it once on your startup logger. Attach measured elapsed time to
the individual log call. Python HTTP events already carry attempt durations when available.
[Grafana](grafana/README.md) measures the full REST operation independently of logs.

| SDK | Startup options | Per-operation context |
|---|---|---|
| Python | `LogConfig(banner=True, date_format="MM/DD/YYYY", user_module="radio")` | `get_logger("vaidcord.voice", request_id="abc").info({"message": "Connected", "duration_ms": 12.5})` |
| Rust | `Logger::new("radio").with_banner(true).with_date_format("DD.MM.YYYY")` | `log.clone().with_library("vaidcord.voice").with_request_id("abc").with_duration(elapsed).info("Connected")` |
| Go | `vc.NewLogger("radio", vc.LogConfig{Banner: true, DateFormat: "DD.MM.YYYY", Library: "vaidcord.voice"})` | `log.WithRequestID("abc").WithDuration(time.Since(start)).Info("Connected")` |
| Bun | `new Logger("radio", { banner: true, dateFormat: "DD.MM.YYYY", library: "vaidcord.voice" })` | `log.withRequestId("abc").withDuration(performance.now() - start).info("Connected")` |

The examples below use the same palette. Index 15 is white and 196 is bright red
in the xterm 256-color palette. Each style takes the foreground first.
Console logs use standard error by default. Redirecting it to a file, setting
`TERM=dumb` or setting a nonempty `NO_COLOR` disables automatic colors.
Colors reset after the badge.

## Python

```python
from vaidcord import LogConfig, LogStyle, configure_logging, get_logger

configure_logging(LogConfig(
    compact=True,
    styles={"ERR": LogStyle(fg=15, bg=196)},
))
log = get_logger("vaidcord.voice")
log.success("Connected")
log.err("Microphone unavailable")
```

Use the `vaidcord.` prefix to inherit SDK handlers. Set `compact=False`
to retain bot, event and request IDs. Standard `warning`, `error` and `critical`
map to WARN, ERR and CRASH in compact output. Set `file=LogFileConfig()`
to keep a separate plain log. Configure once at startup.

## Rust

```rust
use vaidcord::{Bot, Logger, LogLevel};

let log = Logger::new("gateway").with_style(LogLevel::Err, 15, 196);
log.err("Microphone unavailable");
let builder = Bot::builder().logger(log);
```

Use `GatewayClient::new(client).with_logger(log)` for a standalone connection.
With the voice feature, the connection also reports the outcome of voice joins.

## Go

```go
import vc "github.com/VAIPROG/vaidcord/vaidcord-go"

func bot(config vc.BotConfig) *vc.Bot {
    log := vc.NewLogger("gateway", vc.LogConfig{
        Styles: map[vc.LogLevel]vc.LogStyle{vc.LogErr: {FG: 15, BG: 196}},
    })
    log.Err("Microphone unavailable")
    return vc.NewBot(config, vc.WithBotLogger(log))
}
```

For a standalone Gateway pass `vc.WithGatewayLogger(log)`.
Use `Radio.Logger` for worker events. `Radio.Log` still receives worker output.

## TypeScript on Bun

```ts
import { Gateway, Logger } from "vaidcord";

const logger = new Logger("gateway", {
  styles: { ERR: { fg: 15, bg: 196 } },
});
logger.err("Microphone unavailable");
const gateway = new Gateway({ intents: ["guilds"], logger });
```

The same option works with `client.gateway`, `client.shards`, `playRadio`
and `listenRadio`. These examples require VaidCord 1.0.0 or later.

## Handle events in your application

The default threshold is INFO. A threshold includes every level in its row
and every row below it. CRASH labels an event without terminating the bot.

| Threshold | Meaning |
|---|---|
| DEBUG | Details for diagnosis |
| INFO | Normal activity |
| SUCCESS | Operation completed |
| WARN, RETRYING | A warning or another attempt |
| ERR, FAILED | An error or a failed operation |
| CRASH | A critical failure |

A sink replaces console output and receives the level, module and message
before styling. Keep it fast, avoid raising errors and enqueue slow work.
Go and Rust sinks may run concurrently. Never include credentials in messages.

| SDK | Receive errors and critical events |
|---|---|
| Python | `configure_logging(LogConfig(level="ERR", sink=events.append))` |
| Rust | `Logger::new("voice").with_level(LogLevel::Err).with_sink(\|e\| eprintln!("{} {}", e.module, e.message))` |
| Go | `vc.NewLogger("voice", vc.LogConfig{Level: vc.LogErr, Sink: handleEvent})` |
| TypeScript | `new Logger("voice", { level: "ERR", sink: event => events.push(event) })` |

Use an event handler for bot behavior. A log sink only observes diagnostics.
The Debian test script prints its own checklist. CLI examples and native radio
workers also print status lines independently of SDK log settings.

## Locate an error

Compact output uses eight positions for the level and 24 for the module.
Long names keep their last 23 characters after an ellipsis. Sinks receive the full module.
ANSI badges use the same spacing as plain output.

```text
27/12/2026 14:09:00:101 :: [              - ] :: [ FAILED   ] :: [ radio                    ] :: [ vaidcord.voice           ] :: [ Could not join ] :: [ abc ]
    at APP commands.py:42 join
    at SDK voice/connection.py:213 connect
```

ERR, FAILED and CRASH include available locations. APP means outside VaidCord
and can include third-party code. SDK marks library code. No arguments, source
lines or locals are copied into these locations. A new task may have no caller
from the application on its stack.

- **Python** uses the logging call site. Inside an exception handler use
  `log.exception("Could not join")` or `log.failed("Could not join", exc_info=True)`
  to include the exception traceback locations.
- **Bun** accepts the original Error as a second argument, for example
  `logger.failed("Could not join", error)`. Without it the logger uses the current stack.
- **Go** inspects the current goroutine at the log call. It cannot reconstruct
  the creation site of a returned error.
- **Rust** tracks the calling file and line. For internal failures it also marks
  the logger creation site separately. This is configuration context, not an exception stack.

Callbacks expose these details as `trace` (`Trace` in Go). A trace can be empty.
