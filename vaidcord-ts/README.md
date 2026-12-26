![VaidCord SDKs](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/routegen.webp)

[Examples](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-ts/examples) · [Start here](https://github.com/VAIPROG/vaidcord/blob/main/docs/README.md) · [REST lookup](https://github.com/VAIPROG/vaidcord/blob/main/tools/COVERAGE.md#rest-methods) · [MockCord](https://github.com/VAIPROG/vaidcord/blob/main/mockcord/README.md)

# TypeScript on Bun

[![Stable SDK](https://img.shields.io/badge/status-stable-22863a)](https://www.npmjs.com/package/vaidcord) [![typescript](https://img.shields.io/badge/TypeScript-Bun%201.4.4%2B-3178c6?logo=typescript&logoColor=white)](https://github.com/VAIPROG/vaidcord/tree/main/vaidcord-ts/examples) [![CI](https://github.com/VAIPROG/vaidcord/actions/workflows/ci.yml/badge.svg)](https://github.com/VAIPROG/vaidcord/actions/workflows/ci.yml)

Use Bun 1.4.4 or later. Install the stable SDK with `bun add vaidcord@1.0.1`.

To try it from source, run `bun install --frozen-lockfile` in `vaidcord-ts` and follow the [button walkthrough](https://github.com/VAIPROG/vaidcord/blob/main/docs/README.md#send-a-message-and-click-a-button).
It includes REST, JSON Gateway v10 and local test helpers. [DAVE radio playback](https://github.com/VAIPROG/vaidcord/blob/main/docs/voice.md#play-radio-in-multiple-guilds) uses the shared Rust worker.

## Receive a message

Start MockCord and run `bun vaidcord-ts/examples/mock_gateway_ping.ts`. Send `!ping` in
#general and look for `Pong!`. In the inspector, click **Drop Gateway** and
watch the terminal for the resumed sequence. Press Ctrl+C to stop.

[Gateway settings and intents](https://github.com/VAIPROG/vaidcord/blob/main/docs/updates.md) · [OAuth2 and PNG](https://github.com/VAIPROG/vaidcord/blob/main/docs/oauth.md) · [Webhooks and named intents](https://github.com/VAIPROG/vaidcord/blob/main/docs/webhooks.md)

## Try an interaction

Start [MockCord](https://github.com/VAIPROG/vaidcord/blob/main/docs/README.md#send-a-message-and-click-a-button), then run
`bun vaidcord-ts/examples/confirm_a_seat.ts` from the repository root.
Open #general and click a button. The [example](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-ts/examples/confirm_a_seat.ts)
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
Check the [method table](https://github.com/VAIPROG/vaidcord/blob/main/tools/COVERAGE.md#rest-methods) for exact names.

For Discord REST, use `new Client("PROD", token)` with a bot token from your
environment. Keep tokens out of browser code. Bot authentication does not grant
OAuth user scopes or partner access. [Read a stage offline](https://github.com/VAIPROG/vaidcord/blob/main/docs/local.md)
to test a generated method without Discord credentials.

## Run the tests

Start a fresh MockCord server, then run `cd vaidcord-ts && bun test`.
The integration tests write messages and reset local history. The contract
test exercises every generated method against a request recorder.
