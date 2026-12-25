![VaidCord](assets/routegen.webp)

[Guides](README.md) · [Gateway](updates.md) · [REST lookup](../tools/COVERAGE.md#rest-methods)

# Read OAuth2 identity and download a guild widget

Choose the credential by endpoint. Pass a raw token to the SDK, without a
`Bot` or `Bearer` prefix. Never put client secrets or access tokens in logs,
query parameters, front-end code or screenshots.

| Endpoint | Credential | What to read |
|---|---|---|
| `GET /oauth2/@me` | OAuth2 access token | The authorizing application, granted scopes and expiration |
| `GET /oauth2/applications/@me` | Bot token on the API client | The bot's application |
| `GET /oauth2/keys` | Public endpoint | JSON Web Key Set for signature verification |
| `GET /oauth2/userinfo` | OAuth2 access token with `openid` | The subject in `sub` and the identity claims Discord supplied |
| `GET /guilds/{guild_id}/widget.png` | Public widget | PNG bytes for a server with the widget enabled |

Use the access token from the user's grant for UserInfo. An ID token is a separate
credential. When using OpenID Connect for login, validate the ID token's signature,
issuer, audience, expiration and nonce. Match the UserInfo subject against its
`sub`. Downloading keys alone does not authenticate a user.

## Try all five requests locally

[Start MockCord](README.md#send-a-message-and-click-a-button). Use an existing
MockCord client in the examples below. The fixture accepts `mock-user` for the two
Bearer requests and the default local bot credential for application info.
It returns a synthetic subject, an empty key set and the same one-pixel PNG for
each style. It does not issue or verify real tokens.

### Python

```python
from vaidcord.mock import MockCordClient

api = MockCordClient()
try:
    grant = await api.get_current_authorization("mock-user")
    claims = await api.get_user_info("mock-user")
    app = await api.get_bot_application_info()
    keys = await api.get_public_keys()
    image = await api.get_guild_widget_png(999, "banner2")
finally:
    await api.close()
```

Run this inside an async function. For authorization URLs, code exchange,
refresh and revocation, see the [Python OAuth2 guide](../vaidcord-py/docs/OAUTH2.md).

### Rust

```rust
let mock = vaidcord::MockCord::new();
let api = mock.api();
let grant = api.get_current_authorization("mock-user").await?;
let claims = api.get_user_info("mock-user").await?;
let app = api.get_bot_application_info().await?;
let keys = api.get_public_keys().await?;
let image = api.get_guild_widget_png(999, "banner2").await?;
```

### Go

```go
api := vaidcord.NewMockCord().API()
grant, err := api.GetCurrentAuthorization(ctx, "mock-user")
if err != nil { return err }
claims, err := api.GetUserInfo(ctx, "mock-user")
if err != nil { return err }
app, err := api.GetBotApplicationInfo(ctx)
if err != nil { return err }
keys, err := api.GetPublicKeys(ctx)
if err != nil { return err }
image, err := api.GetGuildWidgetPNG(ctx, "999", "banner2")
if err != nil { return err }
```

Use the results in your handler. The [Go integration test](../vaidcord-go/identity_test.go)
shows how to check the returned values.

### TypeScript

```ts
import { MockCord } from "./vaidcord-ts/index";
const { api } = new MockCord();
const grant = await api.getCurrentAuthorization("mock-user");
const claims = await api.getUserInfo("mock-user");
const app = await api.rest.getBotApplicationInfo();
const keys = await api.rest.getPublicKeys();
const image = await api.getGuildWidgetPng("999", "banner2");
await Bun.write("widget.png", image);
```

## Troubleshooting

- **401 on application info** — check that the API client has a bot token. Older
  Python OAuth2 clients sent Bearer authentication here. The helper now sends Bot.
- **Missing claims** — check the granted scopes and handle optional fields.
- **Widget errors** — verify the guild ID, the server widget setting and the style.
  Choose `shield`, `banner1`, `banner2`, `banner3` or `banner4`. The SDK rejects
  responses without the PNG signature and reports HTTP errors separately.

[Discord OAuth2](https://docs.discord.com/developers/topics/oauth2) ·
[Guild widget image](https://docs.discord.com/developers/resources/guild#get-guild-widget-image)
