![The VaidCord heroine and robot at a laptop](assets/local.webp)

[Guides](README.md) · [SDK cookbook](sdk.md) · [MockCord](../mockcord/README.md) · [REST lookup](../tools/COVERAGE.md#rest-methods)

# Read a stage from four local clients

All four examples ask for channel 42. The server listens on loopback
and returns the stage from [models.json](../tools/models.json). The string
`local` fills the token argument. Leave it as written.

## Start with Python

From the repository root, run the [Python example](../vaidcord-py/examples/local_stage.py)
with [uv](https://docs.astral.sh/uv/).

```sh
cd vaidcord-py
uv run --locked python examples/local_stage.py --serve
```

Wait for these lines and leave the terminal open.

```text
42 Sound check
['US West']
http://127.0.0.1:18080/api
```

Without `--serve`, Python picks a free port, runs the checks and exits.
Use that mode for a quick check or when another server owns port 18080.

## Try Go, Rust or TypeScript

Open a second terminal at the repository root. Pick a command. TypeScript requires Bun 1.4.4+.

```sh
(cd vaidcord-go && go run ./examples/local-stage)
(cd vaidcord-rust && cargo run --locked --example local_stage)
bun vaidcord-ts/examples/local-stage.ts
```

Each prints `42 Sound check`. Press Ctrl+C in the first terminal when
you finish. The first build may download dependencies.

| Client | Channel argument | How to read the topic |
| --- | --- | --- |
| [Python](../vaidcord-py/examples/local_stage.py) | `42` | `stage.topic` |
| [Go](../vaidcord-go/examples/local-stage/main.go) | `"42"` | `stage.Topic` |
| [TypeScript](../vaidcord-ts/examples/local-stage.ts) | `"42"` | `stage.topic` |
| [Rust](../vaidcord-rust/examples/local_stage.rs) | `42` | `stage.topic` |

To see the wire format, run this while the server is up.

```sh
curl -fsS http://127.0.0.1:18080/api/v10/stage-instances/73
```

Look for `"channel_id": "73"`. The mock copies this value from the path.
The stage's own `id` stays the same. The clients append `/v10` themselves,
so pass a base URL ending in `/api`. If the connection fails, check that
the first terminal printed the URL and is still running.

## Test an empty result and restore the previous response

Insert this block after the stage request inside the Python example's
`try` block. The outer scope supplies a custom region. The inner one
returns an empty list.

```python
operation = "list_voice_regions"
region = dict(id="studio", name="Studio", optimal=True, deprecated=False, custom=True)
with server.override_resource(operation, region):
    with server.override_resource(operation):
        assert await api.typed.list_voice_regions() == []
    assert (await api.typed.list_voice_regions())[0].name == "Studio"
assert (await api.typed.list_voice_regions())[0].name == "US West"
```

Use the Python operation name from the [reference](../tools/RESOURCES.md)
without the `typed.` prefix. For a list, pass one dictionary per item.
For a single object, supply exactly one dictionary. Each dictionary replaces
the entire example. Path bindings still take precedence over supplied IDs.

Every client connected to that server sees the override. Use a separate
`MockDiscordServer(port=0)` for each concurrent test. Leaving the block
restores the previous response even when an assertion fails.

These checks exercise HTTP paths and decoding. They cannot confirm permissions,
audio delivery or live Discord behavior. See the [integration tests](../vaidcord-py/tests/test_typed_resources.py)
for more cases and [RouteGen](../tools/README.md) to add an endpoint.

## Page through entitlements

An entitlement records access to a SKU. A bot might use these records to
list purchases for a user. In the Python example, try this inside the
`try` block with the existing `api` and `server`.

```python
rows = [
    {"id": str(i), "sku_id": "22", "user_id": "77", "deleted": False}
    for i in range(101, 106)
]
with server.override_resource("list_entitlements", *rows):
    async for purchase in api.iter_entitlements(42, user_id=77, sku_ids=[22], page_size=2):
        print(purchase.id)
```

The mock returns 105 and 104, then 103 and 102, then 101. The iterator
requests the next page only when you need it. Use a page size from 1 to 100.
To resume after processing ID 103, pass `before=103`. An empty `sku_ids=[]`
matches nothing and skips the request. Omit the argument to include every SKU.

For a single page, use `api.typed.list_entitlements(42, sku_ids="21,22", limit=2)`.
The raw and typed single-page methods take a comma-separated string.
Go and Rust use the same query structures as their raw methods.

```go
rows, err := client.ListEntitlementsTyped(ctx, "42", vc.ListEntitlementsQuery{
    SKUIDs: vc.QueryParam("21,22"),
    ExcludeDeleted: vc.QueryParam(false),
})
```

```rust
use vaidcord::resources::ListEntitlementsQuery;

let rows = client.list_entitlements_typed(42, &ListEntitlementsQuery {
    sku_ids: Some("21,22".into()),
    exclude_deleted: Some(false),
    ..Default::default()
}).await?;
```

The mock filters by user, guild, SKU and deletion status. It sorts numeric
IDs before applying the page limit. It does not calculate expiry from
`ends_at` or simulate billing. A returned record alone does not establish
that a user still has access.
