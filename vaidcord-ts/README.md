![VaidCord SDKs](../docs/assets/routegen.webp)

[Examples](examples/) · [Start here](../docs/README.md) · [REST lookup](../tools/COVERAGE.md#rest-methods) · [MockCord](../mockcord/README.md)

# TypeScript on Bun

[![typescript](https://img.shields.io/badge/TypeScript-Bun%201.4.4%2B-3178c6?logo=typescript&logoColor=white)](examples/) [![CI](https://github.com/VAIPROG/vaidcord/actions/workflows/ci.yml/badge.svg)](https://github.com/VAIPROG/vaidcord/actions/workflows/ci.yml)

Use Bun 1.4.4 or later. Once RC1 is public on npm, install it with `bun add vaidcord@1.0.0-rc.1`.
To try it from source, run `bun install --frozen-lockfile` in `vaidcord-ts` and follow the [button walkthrough](../docs/README.md#send-a-message-and-click-a-button).
It includes REST, JSON Gateway v10 and local test helpers. [DAVE radio playback](../docs/voice.md#play-radio-in-multiple-guilds) uses the shared Rust worker.

## Receive a message

Start MockCord and run `bun vaidcord-ts/examples/mock_gateway_ping.ts`. Send `!ping` in
#general and look for `Pong!`. In the inspector, click **Drop Gateway** and
watch the terminal for the resumed sequence. Press Ctrl+C to stop.

[Gateway settings and intents](../docs/updates.md) · [OAuth2 and PNG](../docs/oauth.md) · [Webhooks and named intents](../docs/webhooks.md)

## Try an interaction

Start [MockCord](../docs/README.md#send-a-message-and-click-a-button), then run
`bun vaidcord-ts/examples/confirm_a_seat.ts` from the repository root.
Open #general and click a button. The [example](examples/confirm_a_seat.ts)
waits for a local event, replies and removes the buttons.

## Choose a method

Use the short message methods for everyday sends. They disable mention parsing.
Use `client.rest` for generated requests. It sends the payload you supply,
including mention settings. Pass snowflakes as strings to preserve all digits.

```ts
import { Client } from "./vaidcord-ts/index";

const client = new Client("MOCK");
const user = await client.rest.fetchUser("2");
const name = user?.global_name ?? user?.username ?? "guest";
const sent = await client.sendMessage("123", "Hello, " + name);
await client.editMessage("123", sent.id, "Hello again, " + name);
```

Generated methods take path values in URL order, then a JSON body when needed,
then a query object for endpoints that accept one. Query keys use Discord's
spelling. Pass raw emoji and invite codes. The client escapes path segments.
Results are JSON objects or arrays. A 204 response returns `undefined`.
Check the [method table](../tools/COVERAGE.md#rest-methods) for exact names.

For Discord REST, use `new Client("PROD", token)` with a bot token from your
environment. Keep tokens out of browser code. Bot authentication does not grant
OAuth user scopes or partner access. [Read a stage offline](../docs/local.md)
to test a generated method without Discord credentials.

## Run the tests

Start a fresh MockCord server, then run `cd vaidcord-ts && bun test`.
The integration tests write messages and reset local history. The contract
test exercises every generated method against a request recorder.
