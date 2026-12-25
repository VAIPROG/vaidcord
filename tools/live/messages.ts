import { Client } from "../../vaidcord-ts/index";
const { VAIDCORD_LIVE_ROOM: room, VAIDCORD_LIVE_GUILD: guild, VAIDCORD_LIVE_NAME: name, DISCORD_BOT_TOKEN: token } = process.env;
if (!room || !guild || !name?.startsWith("vc-check-") || !token) throw Error("Run tools/live/run.py");
const api = new Client("PROD", token);
const channel = await api.rest.fetchChannel(room);
if (channel?.name !== name || channel.guild_id !== guild) throw Error("Wrong room");
const { id } = await api.sendMessage(room, "TypeScript");
try {
  await api.editMessage(room, id, "TypeScript OK");
  if ((await api.getMessage(room, id)).content !== "TypeScript OK") throw Error("Edit failed");
  await api.rest.addReaction(room, id, "✅");
  await api.rest.deleteOwnReaction(room, id, "✅");
} finally {
  await api.deleteMessage(room, id);
}
