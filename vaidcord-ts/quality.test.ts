import { expect, test } from "bun:test";
import fc from "fast-check";
import { Client, IdentifyQueue, snowflakeTimeMs } from "./index";

test("snowflakes keep their timestamp across bigint and decimal input", () => {
  fc.assert(fc.property(fc.bigInt({min:0n, max:2n**64n-1n}), id => {
    const expected = Number(id / 4194304n) + 1420070400000;
    return snowflakeTimeMs(id) === expected && snowflakeTimeMs(String(id)) === expected;
  }), {numRuns: Number(process.env.FC_RUNS ?? 1000)});
  for (const id of ["", "01", "-1", "1.2", 2n**64n]) expect(() => snowflakeTimeMs(id)).toThrow();
});

test("REST refuses redirects, including redirects preserving the POST body", async () => {
  const real = globalThis.fetch;
  const statuses = await Bun.file(import.meta.dir + "/../vaidcord-rust/tests/fixtures/rest-redirects.json").json();
  try {
    for (const status of statuses) {
      let requests = 0;
      globalThis.fetch = (async (_url, init) => {
        requests++;
        expect(init?.redirect).toBe("error");
        return new Response(null, {status, headers: {Location:"/unexpected"}});
      }) as typeof fetch;
      const client = new Client("PROD", "fixture-secret");
      expect(Bun.inspect(client)).not.toContain("fixture-secret");
      await expect(client.sendMessage("1","fixture")).rejects.toThrow(String(status));
      expect(requests).toBe(1);
    }
  } finally {
    globalThis.fetch = real;
  }
});

test("concurrent shards share one session start budget", async () => {
  const queue = new IdentifyQueue({total: 3, remaining: 3, reset_after: 60000, max_concurrency: 8});
  const sent = new Set<number>();
  const controller = new AbortController();
  const outcomes = await Promise.allSettled(Array.from({length: 8}, (_, shard) =>
    queue.identify(shard, controller.signal, () => { sent.add(shard); })
  ));
  expect(sent.size).toBe(3);
  expect(queue.remaining).toBe(0);
  expect(outcomes.filter(result => result.status === "rejected")).toHaveLength(5);
});
