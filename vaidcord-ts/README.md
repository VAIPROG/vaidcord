![VaidCord SDKs](../docs/assets/routegen.webp)

[Start here](../docs/README.md) · [REST lookup](../tools/COVERAGE.md#rest-methods) · [MockCord](../mockcord/README.md)

# TypeScript on Bun

Use Bun 1.4.4 or later. The SDK runs directly from this checkout.
It has a REST client and local test helpers. It does not yet connect to
Discord's Gateway or handle production voice.

## Try an interaction

Start [MockCord](../docs/README.md#send-a-message-and-click-a-button), then run
`bun vaidcord-ts/examples/confirm.ts` from the repository root.
Open #general and click a button. The [example](examples/confirm.ts)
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
