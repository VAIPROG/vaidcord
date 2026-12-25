import { MockCord } from "../index";

const stage = await new MockCord().api.rest.getStageInstance("42");
if (!stage) throw new Error("Start MockCord first");
if (stage.channel_id !== "42") throw new Error("Unexpected stage channel");
console.log(stage.guild_id, "•", stage.topic, "• privacy", stage.privacy_level);
