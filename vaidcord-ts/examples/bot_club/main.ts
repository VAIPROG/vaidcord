import { MockCord } from "../../index";
import { Club } from "./club";
import cases from "../../../tools/bot-club.json";

const mock = new MockCord();
const room = await mock.createChannel("bot-club");
const club = new Club();
try {
  for (const [user, command, expected] of cases) {
    const msg = await mock.injectMessage(room, user, command);
    const sent = await mock.api.sendMessage(room, club.reply(msg.author.id, msg.content));
    console.log(user, command, "→", sent.content);
    if (sent.content !== expected) throw new Error(`Expected ${expected}`);
  }
} finally {
  await mock.api.rest.deleteChannel(room);
}
