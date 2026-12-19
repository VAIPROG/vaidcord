![Local development](assets/local.webp)

# Run MockCord locally

[Examples](examples.md) · [Server controls](../mockcord/README.md) · [Python migration](../vaidcord-py/docs/MOCK.md)

## Explore in a browser

From the repository root run `cargo run --locked --manifest-path mockcord/Cargo.toml`.
Open http://127.0.0.1:18081. Click **+** beside the text channels and name a channel
`game-night`. Use the channel settings to rename or delete it. Create a guest with
**New profile** and a bot with **New bot**. Use separate bots to check which app
receives a button click. Restarting clears all rooms, identities and messages.

![MockCord workspace](assets/mockcord.png)

Use #general for manual tests and #scenarios for repeatable scripts. Start fresh
when a test expects an empty history. A 404 can mean that the route has no local fixture.
Keep the service on loopback and use synthetic data.

## Let a Python test manage the process

Stop the shared server first. From the repository root run the following commands.

```sh
cargo build --locked --manifest-path mockcord/Cargo.toml
cd vaidcord-py
export MOCKCORD_BIN="$PWD/../mockcord/target/debug/mockcord"
uv run --locked python examples/Two_Bots_One_Room.py
uv run --locked --extra dev --extra voice python -m pytest -q --cov=vaidcord
```

The Python coverage target is 95%. CI fails below 92.5%. Install the voice
dependencies for your platform as described in the [voice guide](voice.md).
If the binary cannot be found, check MOCKCORD_BIN or install MockCord on PATH.
