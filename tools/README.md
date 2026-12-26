![The VaidCord heroine and robot trace three API routes](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/routegen.webp)

[VaidCord](https://github.com/VAIPROG/vaidcord/blob/main/README.md) · [Local setup](https://github.com/VAIPROG/vaidcord/blob/main/docs/local.md) · [Reactions](https://github.com/VAIPROG/vaidcord/blob/main/docs/reactions.md) · [REST models](https://github.com/VAIPROG/vaidcord/blob/main/tools/RESOURCES.md)

# Generate Discord REST clients

The Rust CLI reads [routes.txt](https://github.com/VAIPROG/vaidcord/blob/main/tools/routes.txt) and [models.json](https://github.com/VAIPROG/vaidcord/blob/main/tools/models.json).
It generates Go, Rust and TypeScript methods, Rust test calls, Python adapters and
mock responses, and the [typed endpoint reference](https://github.com/VAIPROG/vaidcord/blob/main/tools/RESOURCES.md). SDK users can use the checked-in files
without installing the generator.

## Measure API coverage

[The report](https://github.com/VAIPROG/vaidcord/blob/main/tools/COVERAGE.md) lists one REST method per SDK for each operation
in a pinned Discord API v10 snapshot. The first line of [the inventory](https://github.com/VAIPROG/vaidcord/blob/main/tools/discord-v10.txt)
is the upstream commit. Subsequent rows contain a verb, a path and three
manual method names in Python, Rust and Go order. An optional sixth column names a direct TypeScript client method. A dash leaves a slot
empty. A matching shared route fills all four SDK columns at generation time.
[go-extra.txt](https://github.com/VAIPROG/vaidcord/blob/main/tools/go-extra.txt) adds operations for Go and Bun where Rust and
Python already have hand-written methods. [typescript-extra.txt](https://github.com/VAIPROG/vaidcord/blob/main/tools/typescript-extra.txt)
adds Bun methods for existing operations in the other clients.
Bun exposes these helpers under `client.rest` and the report also counts
the hand-written callback, Bearer and widget helpers on `client`. The contract test in
[rest.test.ts](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-ts/rest.test.ts) checks generated calls against
all three input files. The shared OpenAPI export covers `routes.txt` only.
For example, the SKU list is implemented but absent from the snapshot,
so it does not increase the score.

When updating the snapshot, compare the method and path pairs in
`specs/openapi.json` from [discord-api-spec](https://github.com/discord/discord-api-spec)
with the first two columns. Preserve reviewed manual bindings on unchanged
paths. Check the HTTP verb and URL in each client before adding a binding.
The generator verifies that named methods exist. It does not infer their
behavior. The four SDK contract suites check shared routes with mock requests.

[Gateway dispatch names](https://github.com/VAIPROG/vaidcord/blob/main/tools/gateway-events.txt) come from the Discord
[Receive Events table](https://docs.discord.com/developers/events/gateway-events#receive-events).
Refresh this list independently of REST. The report scans Python event
constants, Rust parser arms, Go dispatch cases and TypeScript dispatch types. It excludes raw fallback
handlers from the Rust and Go model counts.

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
| `--target go`, `--target rust`, `--target typescript` or `--target python` | Generate or check one client. The default includes all four and the reference. |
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

For Python, the generator supplies JSON methods in `routes_gen.py` for rows
without an explicit async method on `APIClient`. Handwritten methods take
precedence for multipart uploads and other specialized calls. Keep the
method name and indentation consistent with existing APIClient methods.

Use `_id` for snowflakes and `_code` for invite and template codes.
Pass the raw code. Each SDK escapes it as one URL segment and rejects
empty strings, `.` and `..` before sending the request. Use `body` for a JSON
object and `-` for no body. Responses can be `object`, `list` or `empty`.
Query fields use `str`, `uint`, `id`, `bool`, `ids` or `strings`.
The two list types repeat the key for each item, preserving order. For
example, `author_id:ids` sends `author_id=42&author_id=43`. An empty
list contributes no query pairs. Append `!` to make a field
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

## Read a typed response

With an existing client, fetch the stage by its channel ID.

- Python uses `stage = await api.typed.get_stage_instance(channel_id)`.
- Go uses `stage, err := client.GetStageInstanceTyped(ctx, channelID)`.
- Rust uses `let stage = client.get_stage_instance_typed(channel_id).await?;`.

The typed methods expose the fields listed in the [reference](https://github.com/VAIPROG/vaidcord/blob/main/tools/RESOURCES.md).
Use the original JSON method when you need other fields.

To add a model, use the name of a Python resource with a `from_payload`
constructor. Declare its fields with `id`, `ids` (an array of snowflake strings), `str`, `uint`, `float` or `bool`.
Append `?` for optional or nullable fields. Supply one example object and
map each GET operation to its path bindings. For example, `{"id":"sticker_id"}`
copies the requested sticker ID into the response. The mock starts each
request from a fresh example and wraps it in an array for list routes.
These fixtures do not store changes from writes.

Typed GET methods accept the same query options as their JSON counterparts.
Python exposes keyword-only arguments. Go and Rust reuse the existing query
structs. Omitted options stay off the wire, including optional booleans whose
explicit false value would change the result.
A custom `--schema` uses the models.json file next to it if present.
The route comparison checks routes.txt only.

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

## Check the resource pages against the schema

Save Discord's official Markdown pages in a directory. The [documentation
index](https://docs.discord.com/llms.txt) lists the available resources.
For example, from the repository root:

```bash
pages=$(mktemp -d)
for page in reference resources/channel resources/message resources/application-identity-profile; do
  curl -fsSL "https://docs.discord.com/developers/$page.md" -o "$pages/${page##*/}.md"
done
cargo run --locked --manifest-path tools/routegen/Cargo.toml --example doc_diff -- "$pages"
```

The comparison runs offline on the saved files. It ignores fenced examples
and normalizes linked path parameters. A shared route already has bindings
in all four SDKs. Review other entries for manual bindings, deprecation and
authorization requirements. This checks verbs and paths only. Compare
query parameters and request bodies separately.
