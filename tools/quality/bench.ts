import { snowflakeTimeMs } from "../../vaidcord-ts/index";

let checksum = 0;
for (let trial = 0; trial <= 5; trial++) {
  const start = Bun.nanoseconds();
  for (let i = 0; i < 100_000; i++)
    checksum += snowflakeTimeMs(1499484508611936439n + BigInt(i)) % 997;
  if (trial) console.log((Bun.nanoseconds() - start) / 100_000, "ns/op");
}
console.log("checksum", checksum);
