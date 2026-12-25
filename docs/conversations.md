![VaidCord local development](assets/local.webp)

# Filter messages and collect answers

Start with a command router. The guard below accepts `!ping` in channel 123
and skips bot messages. Other event types still reach their handlers.
Omit the prefix on a form router so plain text answers reach it.

**Python**

```python
from vaidcord import MessageGuard, StatesGroup

router.add_middleware(MessageGuard(channels=(123,), prefix="!"))
signup = StatesGroup.create("Signup", "name", "city")
```

In the start handler, call `await fsm.advance(signup)`. In the reply handler,
use the same session and validate the answer before saving it.

```python
next_step = await fsm.capture(signup, message.content)
if next_step is None:
    answers = await fsm.finish()
    await message.answer(f"Welcome {answers['name']} from {answers['city']}!")
else:
    await message.answer("Which city?")
```

**Rust**

```rust
use vaidcord::{Form, MessageGuard, Router};

let mut router = Router::new();
router.use_middleware(MessageGuard {
    channels: vec!["123".into()], prefix: "!".into(), ..Default::default()
}.middleware());

let mut form = Form::new("Signup", &["name", "city"])?;
form.advance();
form.capture("Luna")?;
form.capture("Paris")?;
let answers = form.finish();
```

**Go**

```go
guard := vaidcord.MessageGuard{Channels: []string{"123"}, Prefix: "!"}
router.Use(guard.Middleware())

form, err := manager.Member(guildID, userID).Form("Signup", "name", "city")
if err != nil { return err }
if _, err = form.Advance(ctx); err != nil { return err }
if _, err = form.Capture(ctx, "Luna"); err != nil { return err }
if _, err = form.Capture(ctx, "Paris"); err != nil { return err }
answers, err := form.Finish(ctx)
if err != nil { return err }
log.Print(answers["name"])
```

Create the manager once with `vaidcord.NewFSMManager(nil)` for in-memory storage.
Use a user key in direct messages.

**TypeScript on Bun**

```ts
import { Form, messageGuard } from "vaidcord";

gateway.use(messageGuard({ channels: ["123"], prefix: "!" }), async (message, next) => {
  const start = performance.now();
  try { await next(); }
  finally { console.log(message.id, performance.now() - start); }
});

const form = new Form("Signup", "name", "city");
form.advance();
form.capture("Luna");
form.capture("Paris");
const answers = form.finish();
```

Register middleware before starting the Gateway. TypeScript middleware wraps
the group of MESSAGE_CREATE subscribers once. Return early to stop delivery,
or await `next()` once. Exceptions go to the Gateway error handler.

## Session boundaries

Keep a separate Rust or TypeScript form for every active conversation, for
example by channel and user. Remove inactive sessions from your map. Both
implementations live in memory. Python and Go use your configured FSM storage.
Serialize calls on the same key because reading, saving and moving between
steps can involve separate operations.

Call advance once when starting a form. Capture stores the current answer and
moves forward. At the last step it returns no next state (an empty string in Go)
and retains the current state. Rewind moves back one step and keeps answers.
Capture again to overwrite one answer. Finish returns the data and clears the
session, including any extra data stored on the same key.

[Run a conversation in MockCord](../mockcord/README.md#ask-a-bot-and-check-its-reply)

## Pass data from middleware to a command

Resolve a value once per invocation and give the next layer a name for it.
Run cheap guards first so rejected messages skip expensive lookups.
A provider lives for the downstream call. Use the FSM for values that
need to survive the next Discord message.

### Python

A provider can return a value or await a lookup. The handler receives
the result by parameter name. The outer value is restored on errors too.

```python
from vaidcord import provide

router.add_middleware(provide("room", lambda event: event.data["channel_id"]))

@router.on_message_create()
async def log_room(event, room):
    print(room)
```

### Rust

Use a named entry in the extraction bag. The provider copies the bag
for the downstream call and shares its existing values through Arc.

```rust
router.use_middleware(vaidcord::provide("room", |event, _| {
    event.message().map(|m| m.channel_id.clone()).unwrap_or_default()
}));
router.use_middleware(|event, bag, next| {
    if let Some(room) = bag.get_named::<String>("room") {
        println!("{room}");
    }
    next.run(event, bag)
});
```

### Go

Create the key once and reuse it in the handler. Two keys with the same
value type stay independent. A resolver error stops the chain.

```go
room := vaidcord.NewDataKey[string]()
router.Use(room.Provide(func(_ context.Context, e vaidcord.Event) (string, error) {
    if e.Message == nil { return "", nil }
    return e.Message.ChannelID, nil
}))
router.OnMessageCreate().Handle(func(ctx context.Context, msg vaidcord.Message) error {
    if id, ok := room.Get(ctx); ok { fmt.Println(id) }
    return nil
})
```

### TypeScript

A command receives the data as its third argument. Each mounted router
gets a shallow copy of the gateway fields. Treat nested objects as shared.

```ts
import { Router, provide } from "vaidcord";

gateway.use(provide("room", message => message.channel_id));
new Router()
  .use(provide("label", (_, data) => "room-" + data.room))
  .command("!where", (_, args, data) => console.log(data.label, args))
  .mount(gateway);
```

## Wrap a handler in a reusable object

Use a middleware object when several commands share an access check or a
dependency. Keep request data local to the call so concurrent events cannot
overwrite each other's values.

```python
from vaidcord import BaseMiddleware, Router

class StaffOnly(BaseMiddleware):
    def __init__(self, staff_ids):
        self.staff_ids = frozenset(map(str, staff_ids))

    async def __call__(self, handler, event, data):
        author = event.data.get("author") or {}
        if str(author.get("id")) not in self.staff_ids:
            return
        return await handler(event, {**data, "role": "staff"})

router = Router()
router.add_middleware(StaffOnly(["123456789"]))

@router.on_message_create()
async def on_staff_message(event, role):
    print(role, event.data["id"])
```

Register this layer on a dedicated router. It skips events without a matching
author. In Python the previous context is restored even if the handler raises.
For timing or cleanup, wrap the downstream call in `try/finally`.

| SDK | Implement | Register | Forward |
| --- | --- | --- | --- |
| Python | `BaseMiddleware.__call__` | `router.add_middleware(layer)` | `await handler(event, data)` |
| Rust | `BaseMiddleware::handle` | `router.use_layer(layer)` | Pass the event and typed `ExtractBag` to `Next` |
| Go | `BaseMiddleware.Handle` | `router.UseLayer(layer)` | Pass the event with its derived context to the next handler |
| TypeScript | `BaseMiddleware.handle` for message creation | `router.use(layer)` | `await next(message, data)` |
