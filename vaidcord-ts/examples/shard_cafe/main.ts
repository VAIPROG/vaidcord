import { Client, Router } from "../../index";
import { menu } from "./menu";

const api = new Client("MOCK");
const status = new Router().on("READY", () => console.log("Cafe open. Try !menu in #general."));
const group = await api.shards({
  intents: ["guilds", "guildMessages", "messageContent"],
  routers: [status, menu(api)],
});
process.once("SIGINT", () => group.stop());
await group.start();
