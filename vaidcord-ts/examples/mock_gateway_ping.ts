import { Client, messageGuard } from "../index";

const client = new Client("MOCK");
// GUILDS | GUILD_MESSAGES | MESSAGE_CONTENT
const gateway = client.gateway({ intents: ["guilds", "guildMessages", "messageContent"] });
gateway.use(messageGuard({ prefix: "!" }));
gateway.on("READY", () => console.log("Send !ping or !help in #general"));
gateway.on("RESUMED", (_, seq) => console.log("Resumed at", seq));
gateway.on("RATE_LIMITED", ({ opcode, retry_after, meta }) => {
  console.warn("Wait", retry_after, "seconds before retrying opcode", opcode, meta.nonce);
});
gateway.on("MESSAGE_CREATE", async message => {
  if (!message.channel_id) return;
  if (message.content === "!help") await client.sendMessage(message.channel_id, "Try !ping to check the connection.");
  if (message.content === "!ping") await client.sendMessage(message.channel_id, "Pong!");
});
process.once("SIGINT", () => gateway.stop());
await gateway.start();
