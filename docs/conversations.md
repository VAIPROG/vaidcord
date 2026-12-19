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
