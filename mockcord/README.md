# MockCord local test server

[First run](https://github.com/VAIPROG/vaidcord/blob/main/docs/README.md) · [Ask a bot](https://github.com/VAIPROG/vaidcord/blob/main/mockcord/README.md#ask-a-bot-and-check-its-reply) · [Profiles](https://github.com/VAIPROG/vaidcord/blob/main/mockcord/README.md#profiles-and-appearance) · [Buttons](https://github.com/VAIPROG/vaidcord/blob/main/mockcord/README.md#try-a-button-in-the-browser) · [Faults](https://github.com/VAIPROG/vaidcord/blob/main/mockcord/README.md#break-a-connection-on-purpose)

![Chat with an embed and clickable buttons](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/mockcord.png)

From the repository root, run `cargo run --locked --manifest-path mockcord/Cargo.toml`.
Open http://127.0.0.1:18081 in two tabs. Click the same voice channel in
each. The microphone starts muted. Use headphones, click the microphone in
one tab and grant browser access to speak. Anyone connected to that local
room can hear you. Deafen stops capture and silences playback. Leaving
the room releases the input device. No audio is saved by MockCord.

Send a message from the composer or try a client from another terminal.

```sh
(cd vaidcord-rust && cargo run --locked --example confirm_a_seat)
(cd vaidcord-go && go run ./examples/confirm-a-seat)
(cd vaidcord-ts && bun test)
```

Bun 1.4.4+ runs the [TypeScript preview](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-ts/index.ts) directly.

```ts
import { Client } from "./vaidcord-ts/index";
const api = new Client("MOCK");
await api.sendMessage("123", "**Hello** from Bun");
console.log(await api.listMessages("123"));
```

## Choose a REST target

| SDK | Local client or configuration |
|---|---|
| Python | `client_for_mode("MOCK", token)` from `vaidcord.mock` |
| Rust | `Config::for_mode("MOCK", token)?` |
| Go | `config, err := vaidcord.ConfigForMode("MOCK", token)` |
| TypeScript | `new Client("MOCK", token)` |

Change the mode to `PROD` only when you intend to use Discord with a
real bot token and real channel IDs. Check errors before building a client.
MOCK discards the supplied token and uses a fixed loopback address.
This switch applies to REST only. Use `api.bot()` on a Python MockCordClient
for local Gateway polling.

## Channels and multiple bots

Click **+** beside the text channels to create a room. Use the settings in the
channel header to rename or delete it. **Create New User or Bot** opens the guest and bot picker.
Choose **Bot** for a local app. Use its ID to distinguish replies in the inspector.

| SDK | Channel | Second client |
|---|---|---|
| Python | `await api.create_channel("launch")` | `await api.create_bot("Orbit")` |
| Rust | `mock.create_channel("launch").await?` | `mock.create_bot("Orbit").await?` |
| Go | `mock.CreateChannel(ctx, "launch")` | `mock.CreateBot(ctx, "Orbit")` |
| TypeScript | `await mock.createChannel("launch")` | `await mock.createBot("Orbit")` |

The client uses a synthetic local identity for its own messages, Gateway READY
and button interactions. These identities provide no access control.
[Run the shared room examples](https://github.com/VAIPROG/vaidcord/blob/main/docs/examples.md) or [migrate Python tests](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/docs/MOCK.md).

## One server per Python test

Stop the standalone server first. With Cargo on PATH, run this once from
the repository root in a Python environment containing VaidCord.

```python
import asyncio
from pathlib import Path
from vaidcord.mock import MockCord

asyncio.run(MockCord.install(Path("mockcord")))
```

Put Cargo's binary directory on PATH or pass the executable path to
`MockCord(...)`. Run scenarios sequentially because the port is fixed.

```python
import asyncio
from vaidcord.mock import MockCord

mock = MockCord()

@mock.dispatch
async def check(api):
    sent = await api.send_message(123, {"content": "Hello"})
    assert await api.list_messages(123) == [sent]

asyncio.run(check())
```

The decorator controls process lifetime and injects a REST client.
Use `async with mock as api` for the same lifecycle inside a larger test.

## Ask a bot and check its reply

With a bot connected to MockCord, send a guest command and wait for its
first reply in the same channel. These calls use channel 123 and guest 42.

| SDK | Command | Local webhook |
|---|---|---|
| Python | `await api.ask("!ping", user_id=42)` | `await api.local_webhook().send("Build passed")` |
| Rust | `mock.ask(123, 42, "!ping").await?` | `mock.webhook().send("Build passed").await?` |
| Go | `mock.Ask(ctx, "123", "42", "!ping")` | `mock.Webhook().Send(ctx, "Build passed")` |
| TypeScript | `await mock.ask("!ping", { user: "42" })` | `await mock.webhook().send("Build passed")` |

In Python you can also run a handler in process without starting a Gateway client.

```python
from vaidcord import Dispatcher
from vaidcord.mock import MockCord

app = Dispatcher()

@app.command("ping")
async def ping(message):
    await message.answer("Pong!")

async def test_ping():
    async with MockCord() as api:
        reply = await api.ask("!ping", dispatcher=app, expected="Pong!")
        assert reply["author"]["bot"]
```

Use `wait_for_reply(prompt)` (`WaitForReply(ctx, prompt)` in Go,
`waitForReply(prompt)` in TypeScript) when you already have a guest message.
MockCord checks recent history, then waits for a new message from bot ID 1
for up to five seconds. A timeout returns HTTP 404. Python and TypeScript
accept an exact `expected` string on `ask`. The match uses channel, author
and a newer message ID. Concurrent commands in one channel can match the same
response, so use separate channels or distinct expected text.

The local webhook uses synthetic credentials and posts to channel 123.
Select 124 as the thread ID to test routing to the second channel. Fetch,
send, edit and delete JSON messages through the handle and watch the events
in the inspector. The fixture has no external delivery, attachment uploads,
webhook administration or interaction-token support.

## Try a button in the browser

Start MockCord, then run `bun vaidcord-ts/examples/confirm_a_seat.ts` from the repository root.
Open **#general** and press **Confirm** or **Cancel** within a minute.
The example replies in the same channel and removes the buttons. Open **Event inspector**
and select **INTERACTION** to see the custom ID and the user who clicked.

A click on a stored, enabled bot button emits `INTERACTION_CREATE` (type 3).
The mock accepts a single public type 4 response per click. It retains the last
100 interaction IDs in memory and does not enforce Discord's response deadline.
The token in this local event is synthetic. There are no private replies, deferred
callbacks, link buttons or select menus in this path.

You can send up to ten embeds and five rows of up to five labeled buttons (styles 1–4).
The chat renders titles, descriptions, colors and fields. To remove buttons,
edit the message with `components: []` and keep some content or an embed.
See [confirmation helpers in four SDKs](https://github.com/VAIPROG/vaidcord/blob/main/docs/sdk.md#ask-for-confirmation).

## Profiles and appearance

Click your avatar at the bottom left to edit a profile, copy its ID, switch
senders or set a presence. Invisible appears as offline to Gateway listeners.
Use the top left arrows to revisit channels across servers.

![Account and presence](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/mockcord-account.png)

![Choosing an identity](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/mockcord-create.png)

### Roles and channels

Set the owner under **Server Hub**. Open **Channels & Roles** to create a
role and check it for a member. Removing the role deletes all its assignments
in this guild. Role assignments are fixtures. They do not enforce Discord
permission checks. Channel type 4 creates a category. Set a text channel's
`parent_id` to its category when creating it.

![Role assignments](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/mockcord-roles.png)

### Message actions and expressions

![Copy message ID, copy link, bookmark, pin, reply, react, edit, forward and delete](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/mockcord-shift.png)

![Shift toolbar](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/mockcord-actions.png)

Use the smiley in a message toolbar to react. Only reactions with votes
appear below the message. In the composer, the face inserts emoji, and the
sticker picker sends an image immediately. Use **Add Emoji** or **Add Sticker**
to upload an image for the current server. GIFs come from local uploads.

![Emoji search](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/mockcord-emoji.png)

![Local stickers](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/mockcord-stickers.png)

Under `/api/v10`, GET or POST `/guilds/{id}/emojis` or
`/guilds/{id}/stickers`. The upload fixture accepts JSON with `name` and
`image` (data URL). Discord's multipart sticker upload is a separate format.
Use PNG or GIF for either, JPEG or WebP for emoji only. Limits are 256 KiB
per emoji, 512 KiB per sticker and 512 images per process. Restarting clears
the local collection. To send stickers, pass up to three IDs in `sticker_ids`.

### Directory and avatars

Click the people icon above the server to search profiles, switch senders or view
recent messages and clicks. The channel search filters loaded messages only.

Click a name in the member list or select your own profile beside the gear.
Set **Username**, an optional **Display name**, and **About me**. Upload a PNG,
JPEG or WebP of up to 128 KiB. Save, then send a message as that user.
The display name maps to `global_name`. `GET /users/{id}` and message authors
include the avatar hash. The local `bio` field is visible to other MockCord
tabs through `/mock/users`. It stays out of Discord user responses and events.
Use up to 190 UTF-16 units and pass null to clear it.

| SDK | Change the test profile | Read the public fields |
|---|---|---|
| Python | `await api.set_profile(42, username="Luna", bio="Local")` | `await api.fetch_user(42)` |
| Rust | `mock.set_profile(42, &serde_json::json!({"username":"Luna","bio":"Local"})).await?` | `mock.api().fetch_user(42).await?` |
| Go | `mock.SetProfile(ctx, "42", map[string]any{"username":"Luna","bio":"Local"})` | `mock.API().FetchUser(ctx, "42")` |
| TypeScript | `await mock.setProfile("42", { username: "Luna", bio: "Local" })` | `await mock.api.rest.fetchUser("42")` |

![Local test profiles and recent events](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/mockcord-profiles.png)

Open the gear beside your name and choose **Use system24**, or paste an HTTPS
link to a theme CSS file and select **Apply URL**. The [system24 repository](https://github.com/refact0r/system24)
and its build link resolve to the theme's configuration file. GitHub file links
work too. **Restore default** removes the saved settings.

![MockCord with system24 colors and a monospace font](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/mockcord-system24.png)

Use public links you trust. Your browser contacts the host directly without cookies
or a referrer. The host must permit CORS and return at most 512 KiB without redirects.
The URL and resolved settings stay in local storage. Reloading uses the saved values
without fetching CSS again. Avoid signed links and private URLs.

The importer reads flat color variables such as `--bg-4`, `--text-1`, `--accent-3`
and simple `var(--name)` aliases. It tries the local `--font` family with a monospace
fallback. Discord-specific selectors, layout rules, web fonts and imports are ignored.
For a browser smoke test, install Playwright and Chromium, start a fresh server and
run `python mockcord/tests/appearance.py`.

## Gateway and identity fixtures

Use [the Bun ping example](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-ts/examples/mock_gateway_ping.ts) with **Drop Gateway**
to test session resumption. MockCord accepts opcode 8 for each local guild with a
username prefix, limit and nonce. A second request on the same connection within
one second receives `RATE_LIMITED`. The mock sends a single member chunk.
It does not replay missed messages or enforce actual Discord intent grants.

The [OAuth2 and widget guide](https://github.com/VAIPROG/vaidcord/blob/main/docs/oauth.md) uses a synthetic access token,
an empty key set and a one-pixel PNG. Keep real credentials out of MockCord.

## Protocol limits

- Guild 999 starts with reserved text channels 123 and 124. Each guild supports up to 100 channels. The last 100 messages per channel
  live in memory, newest first. GET and POST use `/api/v10/channels/{id}/messages`. Append `/{message_id}` for GET, PATCH or DELETE.
  Page with `before`, `after` or `around` and `limit`. No attachments or authentication. Keep sensitive data out.
- The page supports common Markdown, spoilers, code blocks, mentions and local images. It polls
  history. Restarting the server clears it.
- Connect to `ws://127.0.0.1:18081/voice/{channel_id}` for a specific voice channel or use the shared lobby at `/voice`. Send 20 ms binary frames of
  mono PCM, 48 kHz, signed 16-bit little-endian (1,920 bytes). The relay
  excludes the sender. Slow peers may miss frames. There is no recording,
  mixing, Discord voice handshake, UDP, Opus or DAVE here.

## Test a conversation

Open `#general` (123) for manual checks. Use `#scenarios` (124) for
fixtures. The Bun test expects an empty scenarios channel. Use a fresh
server for tests. Resetting a channel removes all messages there, including
any you sent from the browser. It leaves the other channel, the shared
voice room and application FSM storage alone.

| SDK | Connect to an existing server | Write a guest message | Clear history |
|---|---|---|---|
| Python | `api = MockCordClient()` | `await api.inject_message(124, 42, "!join")` | `await api.reset_channel(124)` |
| Rust | `let mock = MockCord::new();` | `mock.inject_message(124, 42, "!join").await?` | `mock.reset_channel(124).await?` |
| Go | `mock := vaidcord.NewMockCord()` | `mock.InjectMessage(ctx, "124", "42", "!join")` | `mock.ResetChannel(ctx, "124")` |
| TypeScript | `const mock = new MockCord();` | `await mock.injectMessage("124", "42", "!join")` | `await mock.resetChannel("124")` |

The returned message contains the assigned ID. User 1 is reserved for the
bot. A bot cannot edit a guest's message. Reset returns the number of removed
messages. Close standalone Python clients with `await api.close()`.

### Drive the Python dispatcher

Stop the standalone server. From the repository root, run the
[signup example](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/examples/signup_in_mockcord.py) with the debug binary.

```sh
cargo build --locked --manifest-path mockcord/Cargo.toml
cd vaidcord-py
MOCKCORD_BIN=../mockcord/target/debug/mockcord uv run python examples/signup_in_mockcord.py
```

`await api.feed_message(app, 124, 42, "!join")` writes a guest message,
parses it as MESSAGE_CREATE and dispatches it once in the Python process.
The handler's replies go back into MockCord. Plain injection only writes
history and broadcasts to connected Gateway peers. Avoid also feeding the same dispatcher directly when it is listening on the socket.

```python
Signup = StatesGroup.create("Signup", "name", "confirm")
await fsm.advance(Signup)  # Signup:name
await fsm.update_data(name="Luna")
await fsm.advance(Signup)  # Signup:confirm
await fsm.rewind(Signup)   # Signup:name, with data preserved
```

Both methods also accept declarative groups. A boundary returns `None`
and leaves the current state unchanged. A state outside the group raises
`ValueError`. Finish with `await fsm.clear()`. Keep group and step names
stable when persisting state. Serialize updates for the same conversation
because transitions read and write storage separately.

## Break a connection on purpose

Open the inspector next to the chat. On small screens use the pulse icon.
Expand an event to see its payload. Pause freezes the view while the server
keeps the newest 100 entries. Clear view only hides entries in this tab.
Message text is visible in the log. Use synthetic data. Identification tokens,
request headers and uploaded image bytes are excluded.

**Drop Gateway** interrupts all current Gateway connections. Voice peers
stay connected. **Fail next REST** arms one HTTP error for the next
authenticated channel request across the local server. UI polls and control
requests leave it armed. Choose 403, 429, 500 or 503. Clients with automatic
retries may hide a failure, so check the REST rows for `injected: true`.
Clear faults cancels pending faults.

Each Python scenario decorator below owns a fresh process. Use one of
`dispatch`, `event.http_error` or `event.drop_connection` per scenario.

```python
import asyncio
from vaidcord.errors import ForbiddenError
from vaidcord.mock import MockCord

mock = MockCord()

@mock.event.http_error(403)
async def denied(api):
    try:
        await api.send_message(123, {"content": "denied"})
    except ForbiddenError:
        assert await api.list_messages(123) == []
    else:
        raise AssertionError("Expected a forbidden response")

@mock.ignore(reason="Needs a second participant")
@mock.dispatch
async def test_two_peers(api):
    pass

asyncio.run(denied())
```

`@mock.ignore` also works without arguments and reports a skipped test.
`@mock.event.drop_connection` arms a socket drop after the next READY or
RESUMED. See the [reconnect test](https://github.com/VAIPROG/vaidcord/blob/main/vaidcord-py/tests/test_mockcord.py)
for an actual bot receiving a message after a disconnect.

| Action | Python and Rust | Go | TypeScript |
|---|---|---|---|
| Read inspector | `events` | `Events` | `events` |
| Disconnect | `drop_connection` | `DropConnection` | `dropConnection` |
| Arm a status | `http_error` | `HTTPError` | `httpError` |
| Cancel faults | `clear_faults` | `ClearFaults` | `clearFaults` |

Python takes `on_connect=True` to target the next session. Rust, Go and
TypeScript take a boolean. Go also needs a context as the first argument.
The JSON Gateway supports Hello, Identify, heartbeat ACK, Ready, simulated
Resume and live message events. Resume does not verify session credentials
or replay events missed during a disconnect. Use loopback only.

## Change who is speaking

Choose **Create New User or Bot → User**, enter a numeric user ID and name, then select a
PNG, JPEG or WebP up to 128 KiB. Save and choose **Send as** on a guest
profile. Each browser tab can use a different sender. User 1 is the bot.
Profile edits affect existing messages. The server keeps up to 64 custom
profiles in memory and checks image signatures without decoding images.

```python
import base64
from pathlib import Path

image = base64.b64encode(Path("avatar.png").read_bytes()).decode("ascii")
guest = await api.set_profile(42, username="Luna", avatar="data:image/png;base64," + image)
await api.modify_current_user({"username": "VIA"})
await api.set_profile(42, avatar=None)
```

The local image path is `/avatars/{id}/{avatar}`. Replacing or clearing
an avatar invalidates the previous URL.

## Run a conversation from the browser

![Two guests at different stages of signup](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/mockcord-scenario.png)

Stop any standalone MockCord process. From the repository root run

```sh
cargo build --locked --manifest-path mockcord/Cargo.toml
cd vaidcord-py
MOCKCORD_BIN=../mockcord/target/debug/mockcord uv run python examples/signup_in_mockcord.py --serve
```

Open http://127.0.0.1:18081 and choose **#scenarios → Scenario → Load signup → Run**.
On a phone, tap the pulse icon to open the inspector. The example starts
MockCord and a Python bot connected to its local Gateway. Use Ctrl+C to stop both.

Luna and Kai each send `!join`. Both answer the name prompt. Only Luna
confirms, so her state returns to `idle` and Kai stays at `Signup:confirm`.
Add a step for Kai with the message `yes` and expected state `idle` to finish
both registrations. Run starts from the first row, which resets the demo
form for that guest. Your own scripts share the bot's existing storage.

- Choose a guest and type a message in each row. Use the arrow to move a
  row up or × to remove it. Export JSON before reloading to keep your steps.
- Leave the expected state blank for a send-only step. Use `idle` to assert
  an empty state. Other labels require an exact match.
- Checks wait up to five seconds for an FSM_STEP event matching the new
  message ID and channel. A mismatch or timeout stops subsequent sends.
  Stop leaves delivered messages and FSM storage intact.
- The channel is fixed at the start of each run. The inspector displays
  the most recent observation for each of up to 64 conversations across
  both channels. Hover over a state to see its scope and previous step.
  Clearing history does not reset the bot or the last observations.

### Connect your own bot

For Python, register the observer once before polling or using `feed_message`.

```python
async with MockCord() as api:
    app = build_app()
    api.inspect_fsm(app)
    await app.start_polling(api.bot())
```

The observer reports the primary state before and after successful guest
message handling. Nested routers share one report. The observer sends no
FSM data fields. Guest messages and replies remain visible in chat and
the event log, so use synthetic inputs.

Other clients can report transitions explicitly for stored guest messages.

| SDK | Report | Read last observations |
|---|---|---|
| Rust | `mock.report_state(&guest, "member", None, Some("Signup:name")).await?` | `mock.states().await?` |
| Go | `mock.ReportState(ctx, guest, vaidcord.FSMScopeMember, nil, &step)` | `mock.States(ctx)` |
| TypeScript | `await mock.reportState(guest, "member", null, "Signup:name")` | `await mock.states()` |

POST `/api/v10/mock/fsm` accepts channel and message IDs as strings, a scope
(`member`, `user`, `guild` or `channel`) and nullable `before` and `after`
labels of up to 256 UTF-8 bytes. MockCord resolves the guest and guild
from the stored message. GET returns observations in newest-first order.

## Save a scenario and run it in CI

Choose **Export JSON** in the Scenario tab. The file contains guest IDs,
message text, optional expected states and the selected channel. Use
synthetic inputs. **Import JSON** checks the whole file before replacing
the editor. It never sends messages until you choose **Run**.

From the repository root, validate a file offline with Bun 1.4.4+.

```sh
bun mockcord/run.ts mockcord/scenarios/signup.json --check
```

Start the [signup demo](https://github.com/VAIPROG/vaidcord/blob/main/mockcord/README.md#run-a-conversation-from-the-browser) in another
terminal, then run the same file against the local server.

```sh
bun mockcord/run.ts mockcord/scenarios/signup.json
```

The CLI uses the TypeScript MockCord client on loopback. It exits with
status 1 on validation failure, HTTP error, timeout or state mismatch.
Earlier successful steps remain in the server. See [the CI harness](https://github.com/VAIPROG/vaidcord/blob/main/mockcord/tests/cli.py)
for an isolated process with a bot readiness check.

Version 1 accepts up to 100 one-line messages, each at most 2,000 UTF-16
code units, on channel `123` or `124`. IDs are decimal strings. Guest IDs
start at 2. Omit `expected` or use an empty string to skip the assertion.
The [example JSON](https://github.com/VAIPROG/vaidcord/blob/main/mockcord/scenarios/signup.json) is also the browser's built-in fixture.

## Search stored messages

The [SDK search examples](https://github.com/VAIPROG/vaidcord/blob/main/docs/sdk.md#search-messages-and-threads) work
against the selected guild. The local search scans its channel histories,
matches case-insensitive substrings and supports repeated author and channel
IDs, exclusive message ID bounds, timestamp order, limit and offset. It
returns one hit per group. Unsupported filters return HTTP 400. The mock
does not simulate relevance ranking or surrounding messages.

### Test a pending index

Click **Delay next search** and make an authenticated search in guild 999.
The first request returns HTTP 202 with a one-second retry delay. A ready
helper makes another request after the pause. Check the inspector for
`REST 202` followed by `REST 200`.

In tests, use `await api.index_pending(count=2, retry_after=0)` from Python,
`mock.index_pending(2, 0).await?` from Rust, `mock.IndexPending(ctx, 2, 0)`
from Go or `await mock.indexPending(2, 0)` from TypeScript. The first
argument selects 1–20 pending responses. The second sets 0–60 seconds
in the response. The client handles the wait.

The pending counter is shared by local authenticated guild searches.
Unrelated requests leave it alone. Clear faults resets it. A one-shot
channel HTTP error remains independent. The mock only implements message
search, so test thread search with a separate HTTP fixture.

## Manage a test server

Use **+** in the left rail to create two servers. Add a voice channel called Studio
to each. The channel IDs determine who can hear whom, even if the names match.
New servers start empty. Add a text channel before sending messages.

To exercise a boost milestone in a Python test with a connected MockCord client:

```python
guild = await mock.create_guild("Night shift")
room = await mock.create_voice_channel(guild, "Studio")
state = await mock.set_boosts(guild, 7)
assert state["premium_tier"] == 2
await mock.set_boosts(guild, 0)
```

Rust uses the same method names. Go uses `CreateGuild`, `CreateVoiceChannel`
and `SetBoosts` with a context first. TypeScript uses `createGuild`,
`createVoiceChannel` and `setBoosts`. The count replaces the previous total.
Tiers start at 2, 7 and 14 boosts. No subscriptions or payments are involved.

Under `/api/v10`, use `POST /mock/guilds` with `{"name":"Night shift"}`,
`GET /mock/guilds` to list servers and `PUT /mock/guilds/{id}/boosts` with
`{"count":7}`. Local icon and banner fixtures use data URLs in guild objects.


Click the server name above the channel list to edit its name and description.
The selected guild keeps its ID. Connected clients receive `GUILD_UPDATE`. Use **+**
beside Text channels to create a room and the gear in its header to rename
or delete it. Channels 123 and 124 are reserved. Deleting a room also
invalidates its invite links.

Hover over a message and hold Shift to reply, copy its link, pin or delete it. The **More** button also expands the toolbar. Cancel
the reply or switch channels to clear its target. Replies include a one-level
snapshot of the original. Click a reaction twice to add and remove your vote.
Switch profiles to test a second voter. The inspector shows both events.

Try `*italic*`, `__underline__`, `**bold**`, `~~deleted~~` and inline code.
For embeds and interactive components, send a [bot message](https://github.com/VAIPROG/vaidcord/blob/main/mockcord/README.md#try-a-button-in-the-browser)
and click its buttons as a guest. The text composer sends guest messages.
The renderer handles simple spans, embed fields and button rows. It doesn't
implement nested Markdown, select menus or modals.

## Move a test from the Python mock

Start a fresh MockCord process for isolated tests. Choose what to carry over.

- For repeatable interactions, export scenario JSON from MockCord and use
  **Import JSON** in another workspace. Recreate legacy Python mock steps
  using the scenario editor or your SDK. Old Python state files have no
  automatic importer.
- For channel layouts, keep a seed script or save the template JSON below.
  To rebuild after restart, create the non-reserved channels by name and
  record their new IDs before recreating invites. Templates capture names,
  descriptions and channel metadata. They exclude messages, profiles,
  reactions, active invites and FSM state.
- For assertions on past messages, save the channel history separately.
  Replaying messages creates fresh IDs. Rewrite reply references in order.
  Keep tokens and private user data out of fixtures.

### Invite and template walkthrough

Run these requests against a disposable process. The example uses jq.

```sh
api=http://127.0.0.1:18081/api/v10
guild=$api/guilds/999
invite=$(curl -fsS --json '{"max_uses":1}' "$api/channels/123/invites" | jq -r .code)
curl -fsS "$guild/invites"
curl -fsS "$api/invites/$invite"
curl -fsS -X DELETE "$api/invites/$invite"

code=$(curl -fsS --json '{"name":"Starter"}' "$guild/templates" | jq -r .code)
curl -fsS --json '{"name":"support","type":0}' "$guild/channels"
curl -fsS "$api/guilds/templates/$code" | jq .is_dirty
curl -fsS -X PUT "$guild/templates/$code" > starter.json
curl -fsS -X DELETE "$guild/templates/$code"
```

PATCH the guild template to edit its label or description. PUT refreshes
the snapshot. Local codes only work in the current process. Invite age and
use limits are metadata. There is no redemption, expiry timer, permission
simulation or second guild created from a template.

## Run one server per test

Use a managed server for tests that need empty history and fresh profiles.
Stop any standalone MockCord instance first. Run scenarios sequentially.
Each helper waits up to ten seconds for its own child to report that it
bound port 18081. A second launch fails without stopping the first server.

Install from the repository root with `cargo install --locked --path mockcord`.
The examples assume `mockcord` is on PATH. Pass a trusted absolute path
instead to select a particular build.

### Python

```python
from vaidcord.mock import MockCord

async with MockCord("mockcord") as api:
    await api.inject_message(123, 42, "hello")
```

### Rust

```rust
let server = vaidcord::MockCord::launch("mockcord")?;
let message = server.inject_message(123, 42, "hello").await?;
drop(server);
```

The guard owns the child and stops it when dropped. Launch waits synchronously
for startup. Use `tokio::task::spawn_blocking` if the runtime is already busy.

### Go

```go
server, err := vaidcord.StartMockCord(ctx, "mockcord")
if err != nil { return err }
defer server.Close()
message, err := server.InjectMessage(ctx, "123", "42", "hello")
```

Cancelling the context stops the process. Always defer Close to reap it.

### Bun

```ts
import { withMockCord } from "vaidcord";

const message = await withMockCord(mock =>
  mock.injectMessage("123", "42", "hello")
);
```

The callback can throw. The helper still stops the server before returning.
Pass a binary path as the second argument to `withMockCord`.

## Verify a native build

The MockCord binaries workflow builds native ZIP files on Ubuntu x86_64,
macOS arm64 and Windows x86_64. Each runner launches the packaged program
and checks its health endpoint before archiving. Pull requests and manual
workflow runs produce preview artifacts. Only a `mockcord-vX.Y.Z` tag push
publishes a GitHub release. A version with a suffix becomes a prerelease.

Download the ZIP and its matching `.sha256` file from the same trusted
release. Run `sha256sum -c mockcord-*.zip.sha256` on Linux or
`shasum -a 256 -c mockcord-*.zip.sha256` on macOS. On Windows compare
`Get-FileHash .\mockcord-*.zip -Algorithm SHA256` with the checksum file.
Extract the verified archive. On Unix run `chmod +x mockcord` if your
extractor dropped the executable bit.
