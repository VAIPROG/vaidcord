import { MockCord } from "../index";

const chat = new MockCord().api.chat("123");
await chat.typing();
const { id } = await chat.say("Checking voice…");
await chat.pin(id);
await chat.edit(id, "Ready");
if ((await chat.get(id)).content !== "Ready") throw new Error("Edit failed");
await chat.react(id, "🎧");
const answer = await chat.reply(id, "Room open");
await chat.unreact(id, "🎧");
await chat.unpin(id);
await chat.delete(answer.id);
await chat.delete(id);
