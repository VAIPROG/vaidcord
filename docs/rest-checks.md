![VaidCord routes](assets/routegen.webp)

[SDK cookbook](sdk.md) · [Route inventory](../tools/COVERAGE.md#rest-methods) · [OAuth2](oauth.md)

# What does 250/250 mean?

The inventory counts an SDK method once per HTTP verb and path in a pinned
Discord v10 preview. A single method can accept several payloads or return
different responses. The count stays the same if you add a query parameter,
a permission check or a new response type. Discord can also change after the snapshot.

## Check requests locally

Stop any server on port 18081. Install uv, Go, Rust and Bun 1.4.4+, then run
these commands from the checkout.

```sh
cd vaidcord-py
uv run --locked --extra dev python ../mockcord/tests/extended.py
uv run --locked --extra dev python ../mockcord/tests/webhooks.py
```

Each script starts its own loopback HTTP recorder and runs all four clients.
The [extended fixtures](../mockcord/tests/extended.json) exercise 20 routes in
23 requests per client. Each row gives the verb, path, expected authorization,
JSON body, status and response. The recorder inspects multipart file bytes and
sticker fields separately. Three routes also exercise an empty response.

| Area | Requests to look for |
|---|---|
| Applications | Upload an attachment, edit command permissions, update role metadata |
| Group DMs | Add a recipient, with a channel response or 204 |
| Guilds | Reorder channels and roles, add a member, read welcome settings, upload a sticker |
| Lobbies | Send an array of member updates |
| User OAuth2 | Read connections and guild membership, read, update and delete a role connection |
| Partner SDK | Attach moderation metadata, request provisional tokens and unmerge provisional accounts using both variants |

The separate [webhook recorder](../mockcord/tests/webhooks.py) covers 17 webhook
and invite operations. Both suites use synthetic credentials and small response
samples. They cannot verify live access, Discord's validation rules or the
availability of restricted partner operations. Never use real partner tokens
or accounts with these fixtures.

## Call a user endpoint

For a role connection, request the user's `role_connections.write` grant.
For connections use `connections`, for membership use `guilds.members.read`,
and for command permissions use `applications.commands.permissions.update`.
Pass the access token as a raw string for this call. Keep the bot token on the client.

| SDK | Read the user's role connection |
|---|---|
| Python | `await api.get_current_user_application_role_connection(app_id, access_token=token)` |
| Rust | `api.get_current_user_application_role_connection(app_id, &token).await?` |
| Go | `api.GetCurrentUserApplicationRoleConnection(ctx, appID, token)` |
| TypeScript | `await api.getCurrentUserApplicationRoleConnection(appId, token)` |

Use numeric IDs in Rust and Python and decimal strings in Go and TypeScript.
For adding a guild member, the user's grant goes in the JSON field `access_token`.
That request still uses bot authorization.

## Handle empty results and rate limits

A successful add-member call can return 201 with a member or 204 when the
member is already present. A welcome lookup can return 204 too. Check for
an empty dictionary in Python, `Value::Null` in Rust, a nil map with a nil
error in Go or `undefined` in TypeScript before reading fields.

The Bun REST client retries explicit HTTP 429 responses up to twice with a
combined wait budget of ten seconds. It reads Discord's `retry_after` in seconds
and falls back to the numeric Retry-After header. It reports an error if the
delay is invalid or exceeds the budget. Treat an interrupted non-idempotent
request as uncertain and check its outcome before reissuing it.
