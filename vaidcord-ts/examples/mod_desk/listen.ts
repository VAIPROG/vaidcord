// Interactive companion to main.ts. MockCord only, one desk in #general.
import { Client, messageGuard } from "../../index";
import { Desk } from "./desk";

const client = new Client("MOCK");
const desk = new Desk();
const gateway = client.gateway({ intents: ["guilds", "guildMessages", "messageContent"] });
gateway.use(messageGuard({ channels: ["123"], prefix: "!" }));
gateway.on("READY", () => console.log("In #general try !report spam, then !queue as user 77."));
gateway.on("MESSAGE_CREATE", async ({ author, channel_id, content }) => {
  if (typeof author?.id !== "string" || !channel_id || !content || !/^!(report|queue|close)( |$)/.test(content)) return;
  await client.sendMessage(channel_id, desk.reply(author.id, content));
});
process.once("SIGINT", () => gateway.stop());
await gateway.start();
