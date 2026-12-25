import { MockCord } from "../../index";
import { Desk } from "./desk";
import cases from "../../../tools/mod-desk.json";

const mock = new MockCord();
const room = await mock.createChannel("mod-desk");
const desk = new Desk();
try {
  for (const [user, command, expected] of cases) {
    const msg = await mock.injectMessage(room, user, command);
    const sent = await mock.api.sendMessage(room, desk.reply(msg.author.id, msg.content));
    console.log(user, command, "→", sent.content);
    if (sent.content !== expected) throw new Error(`Expected ${expected}`);
  }
} finally {
  await mock.api.rest.deleteChannel(room);
}
