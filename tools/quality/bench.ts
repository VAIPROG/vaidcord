import { snowflakeTimeMs } from "../../vaidcord-ts/index";

let checksum = 0;
for (let trial = 0; trial <= 5; trial++) {
  const start = Bun.nanoseconds();
  for (let i = 0; i < 100_000; i++)
    checksum += snowflakeTimeMs(1499484508611936439n + BigInt(i)) % 997;
  if (trial) console.log((Bun.nanoseconds() - start) / 100_000, "ns/op");
}
console.log("checksum", checksum);

// Same number of layers in both cases. Warm up before recording samples.
import { provide, runMessage, type MessageMiddleware } from "../../vaidcord-ts/conversation";

const pass: MessageMiddleware = (_, next) => next();
const stacks: Record<string, MessageMiddleware[]> = {
  passthrough: [pass, pass],
  providers: [provide("room", m => m.channel_id), provide("label", (_, data) => data.room)],
};
for (const [name, stack] of Object.entries(stacks)) {
  const message = { channel_id: "123" };
  let hits = 0;
  const end = async (data: Record<string, unknown>) => {
    if (data.label === "123") hits++;
  };
  for (let trial = 0; trial <= 5; trial++) {
    const start = Bun.nanoseconds();
    for (let i = 0; i < 50_000; i++) await runMessage(stack, message, end);
    if (trial) console.log(name, (Bun.nanoseconds() - start) / 50_000, "ns/op");
  }
  if (hits !== (name === "providers" ? 300_000 : 0)) throw Error("Unexpected middleware data");
}
