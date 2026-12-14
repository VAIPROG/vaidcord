# Generate Discord REST clients

The Rust CLI reads [routes.txt](routes.txt) and writes the Go and Rust
clients plus the Rust test calls. SDK users can use the checked-in files
without installing the generator.

## Regenerate and check a change

Run these commands from the repository root. Use stable Rust with the
2024 edition, rustfmt and gofmt. Each target needs only its own formatter.

```sh
cd tools/routegen
cargo run --locked -- --validate
cargo run --locked
cargo run --locked -- --check
cargo test --locked
```

The generator validates the whole table and runs the selected formatters
in memory before writing. It replaces each changed file with a rename
and leaves identical files alone. Commit the table and generated files together.

| Option | Effect |
| --- | --- |
| `--check` | Exit with an error and list stale or missing files. Write nothing. |
| `--validate` | Check names, verbs, path templates, duplicate routes, parameters and shapes. |
| `--list` | Print method names, verbs and paths. |
| `--compare FILE` | Report changed or removed operations relative to an older table. New operations pass. |
| `--openapi` | Print the shared REST contract as OpenAPI 3.1 JSON. |
| `--target go` or `--target rust` | Generate or check just one client. The default is both. |
| `--root DIR` | Read and write in a different repository checkout. |
| `--schema FILE` | Read a different table. Use with `--validate` to try a draft. |

To inspect a change without writing generated files, run the following
from the repository root. Choose a baseline commit that includes the table.

```sh
git show HEAD:tools/routes.txt > /tmp/previous-routes.txt
cargo run --quiet --locked --manifest-path tools/routegen/Cargo.toml -- --compare /tmp/previous-routes.txt
cargo run --quiet --locked --manifest-path tools/routegen/Cargo.toml -- --openapi > /tmp/vaidcord.json
```

Comparison ignores row order but flags any edit to an existing definition,
including new optional fields. It compares the contract only. OpenAPI
describes the HTTP paths, required fields and query types. Request bodies
and responses use generic JSON objects because the table does not define
each Discord resource's properties.

## Add a route

Use one operation per line. Each row starts with the Python APIClient
method name, HTTP verb, path, request shape and response shape. Append
query fields in declaration order.

```text
search_guild_members GET /guilds/{guild_id}/members/search - list query:str! limit:uint
create_scheduled_event POST /guilds/{guild_id}/scheduled-events body object
trigger_typing POST /channels/{channel_id}/typing - empty
```

Path placeholders are snowflakes ending in `_id`. Use `body` for a JSON
object and `-` for no body. Responses can be `object`, `list` or `empty`.
Query fields use `str`, `uint`, `id` or `bool`. Append `!` to make a field
non-optional. Callers must provide a meaningful value for a required string.
Go still allows a struct with zero values.

## Search for members

Go takes snowflakes as strings. Use `QueryParam` for optional values,
including an explicit false or zero. Nil fields stay out of the URL.

```go
members, err := client.SearchGuildMembers(ctx, guildID, vaidcord.SearchGuildMembersQuery{
    Query: "Alice & Bob",
    Limit: vaidcord.QueryParam(uint64(10)),
})
```

Rust takes snowflakes as `u64`. Optional fields use `Option`. A query
struct with no required fields implements `Default`.

```rust
use vaidcord::resources::{ListThreadMembersQuery, SearchGuildMembersQuery};

let members = client.search_guild_members(guild_id, &SearchGuildMembersQuery {
    query: "Alice & Bob".into(),
    limit: Some(10),
}).await?;

let page = client.list_thread_members(channel_id, &ListThreadMembersQuery {
    after: Some(last_user_id),
    ..Default::default()
}).await?;
```

Both clients encode the query string and share rate limits across pages
of the same route. For JSON bodies use `map[string]any` in Go and
`&serde_json::Value` in Rust. The caller supplies Discord's JSON fields.
Generated methods do not set optional audit reasons.

## What the tests measure

Python checks each row against its existing APIClient. Go inspects the HTTP
request with a test RoundTripper. Rust sends requests to a loopback server.
These checks cover verbs, paths, bodies, query encoding and response shapes.
They cannot verify Discord permissions or whether Discord accepts a payload.

The shared percentage counts public async APIClient endpoint helpers,
excluding request, get, post, put, patch, delete and close. The table must
cover at least 30% of them. Handwritten Go and Rust methods outside the
table are additional. This metric covers REST only.

Run the suites from their respective SDK directories.

- Python uses `uv run --extra dev --extra voice pytest --cov=vaidcord --cov-precision=2 --cov-fail-under=90`.
- Go uses `go test -race -cover ./...`.
- Rust uses `cargo test --locked` and `cargo clippy --all-targets -- -D warnings`.
