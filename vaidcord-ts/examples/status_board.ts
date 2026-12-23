import { MockCord } from "../index";

const mock = new MockCord();
const chat = mock.api.chat("123");
await chat.typing();
const { id } = await chat.say("Checking voice…");
await chat.pin(id);
await chat.edit(id, "Ready");
if ((await chat.get(id)).content !== "Ready") throw new Error("Edit failed");
await chat.react(id, "🎧");
await mock.superReact("123", id, "42", "🎧");
const voters = await mock.api.rest.listReactions("123", id, "🎧", { type: 1 });
if (voters.length !== 1 || voters[0].id !== "42") throw new Error("Missing super reaction");
await mock.superReact("123", id, "42", "🎧", false);
const answer = await chat.reply(id, "Room open");
await chat.unreact(id, "🎧");
await chat.unpin(id);
await chat.delete(answer.id);
await chat.delete(id);
