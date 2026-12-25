import { Client, Router } from "../../index";

export function menu(api: Client) {
  return new Router()
    .command("!menu", message => {
      if (message.channel_id) return api.sendMessage(message.channel_id, "Try !order tea or !order cocoa.");
    })
    .command("!order", (message, drink) => {
      const reply = ["tea", "cocoa"].includes(drink) ? "One " + drink + " coming up!" : "Check !menu first.";
      if (message.channel_id) return api.sendMessage(message.channel_id, reply);
    });
}
