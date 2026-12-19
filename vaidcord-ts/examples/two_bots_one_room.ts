// Start MockCord first. Both clients share the room but have different IDs.
import { MockCord } from "../index";

const mock = new MockCord();
const room = await mock.createChannel("sound-check");
try {
  const orbit = await mock.createBot("Orbit");
  const tempo = await mock.createBot("Tempo");
  const prompt = await mock.injectMessage(room, "42", "!check");
  await orbit.api.sendMessage(room, "Crew ready");
  await tempo.api.sendMessage(room, "Audio ready");
  for (const [bot, expected] of [[orbit, "Crew ready"], [tempo, "Audio ready"]] as const) {
    const answer = await bot.waitForReply(prompt);
    if (answer.content !== expected) throw new Error("Mismatched reply");
    console.log(answer.author.username, answer.content);
  }
} finally {
  await mock.api.rest.deleteChannel(room);
}
