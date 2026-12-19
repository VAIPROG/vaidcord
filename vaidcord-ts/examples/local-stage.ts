import { MockCord } from "../index";

const stage = await new MockCord().api.rest.getStageInstance("42");
if (!stage) throw new Error("Start MockCord first");
console.log(stage.channel_id, stage.topic);
