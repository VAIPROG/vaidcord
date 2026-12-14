# Shared Discord REST routes

`routes.txt` lists the JSON routes shared by the Python, Go and Rust contract
tests. Each line gives the Python method name, HTTP verb, path template,
request shape (`body` or `-`) and response shape (`object`, `list` or `empty`).
Use one placeholder per snowflake, in argument order.

Run `python3 tools/generate_routes.py` from the repository root after editing
the table. The script uses Python 3.12, gofmt and rustfmt. Commit both
generated clients and the Rust test calls with the table. SDK users do not
need the generator.

## Call a method

In Go, pass snowflakes as strings. A method that expects a JSON body takes
a final `map[string]any`. Empty responses return only an error.

```go
event, err := client.CreateScheduledEvent(ctx, guildID, payload)
regions, err := client.ListGuildVoiceRegions(ctx, guildID)
err = client.TriggerTyping(ctx, channelID)
```

In Rust, pass snowflakes as `u64` and JSON bodies as `&serde_json::Value`.
Responses contain a JSON value, a vector of values or the unit type.

```rust
let event = client.create_scheduled_event(guild_id, &payload).await?;
let regions = client.list_guild_voice_regions(guild_id).await?;
client.trigger_typing(channel_id).await?;
```

Both clients use the same HTTP transport and rate limiter as their existing
methods. Supply Discord's wire fields in the body. For example, the
soundboard endpoint takes a string `sound_id` and an optional
`source_guild_id`. The generated methods do not add optional audit reasons
or validate resource-specific fields.

## What the checks measure

The shared route count is a lower bound. Each listed method must exist on
Python's APIClient and send the expected request. Go checks its HTTP
transport with a test RoundTripper. Rust sends requests to a loopback HTTP
server. The tests check paths, bodies and response shapes offline. They
cannot verify Discord permissions or whether Discord accepts a payload.

The denominator is the number of public async APIClient endpoint helpers.
It excludes request, get, post, put, patch, delete and close. The Python
suite requires the shared table to cover at least 30% of those helpers.
Handwritten Go and Rust methods outside the table are additional.
The percentage measures REST methods only. Voice, Gateway, middleware,
storage and other subsystems need their own tests.

Run the suites from their respective SDK directories.

- Python uses `uv run --extra dev --extra voice pytest --cov=vaidcord --cov-precision=2 --cov-fail-under=90`.
- Go uses `go test -race -cover ./...`.
- Rust uses `cargo test --locked` and `cargo clippy --all-targets -- -D warnings`.
