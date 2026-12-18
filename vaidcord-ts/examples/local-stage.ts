import { resources } from "../resources.gen";

// The Python fixture serves static REST models on a separate loopback port.
const rest = resources(async <T>(path: string, method: string): Promise<T> => {
  if (method !== "GET") throw new Error("Read-only example");
  const response = await fetch("http://127.0.0.1:18080/api/v10" + path, {
    headers: { Authorization: "Bot local" }, redirect: "error", signal: AbortSignal.timeout(5000),
  });
  if (!response.ok) throw new Error("Stage request failed with HTTP " + response.status);
  return await response.json() as T;
});

const stage = await rest.getStageInstance("42");
if (!stage) throw new Error("Expected a stage in channel 42");
console.log(stage.channel_id, stage.topic);
