![The VaidCord heroine and robot exchange messages at a laptop](assets/local.webp)

# Read a stage from three local clients

All three examples ask for channel 42. The server listens on loopback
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

## Try Go and Rust

Open a second terminal at the repository root. Run either command or both.

```sh
(cd vaidcord-go && go run ./examples/local-stage)
(cd vaidcord-rust && cargo run --locked --example local_stage)
```

Each prints `42 Sound check`. Press Ctrl+C in the first terminal when
you finish. The first build may download dependencies.

| Client | Channel argument | How to read the topic |
| --- | --- | --- |
| [Python](../vaidcord-py/examples/local_stage.py) | `42` | `stage.topic` |
| [Go](../vaidcord-go/examples/local-stage/main.go) | `"42"` | `stage.Topic` |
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
