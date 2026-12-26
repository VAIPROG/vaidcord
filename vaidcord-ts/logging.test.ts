import { expect, test } from "bun:test";
import { Logger, type LogEvent } from "./index";

test("logging filters records and keeps ANSI out of sinks", () => {
  const events: LogEvent[] = [];
  const log = new Logger("voice", { sink: e => events.push(e), styles: { ERR: { fg: 15, bg: 196 } } });
  log.debug("test");
  log.info("test");
  log.success("test");
  log.retrying("test");
  log.warn("test");
  log.err("test");
  log.failed("test");
  log.crash("test");
  expect(events.map(e => e.level)).toEqual(["INFO","SUCCESS","RETRYING","WARN","ERR","FAILED","CRASH"]);
  expect(events[4].trace?.join(" ")).toContain("APP logging.test.ts:");
  expect(events[0]).toEqual({level:"INFO",module:"voice",message:"test"});
  expect(log.format("ERR","test")).toContain("[ ERR      ] :: [ voice                    ]");
  expect(log.format("ERR","test",true)).toContain("38;5;15;48;5;196mERR     \x1b[0m");
  expect(() => new Logger("voice", {styles:{ERR:{fg:-1,bg:0}}})).toThrow();
});

test("timestamp and request context", () => {
  const logger = new Logger("radio", {dateFormat:"MM.DD.YYYY"}).withLibrary("vaidcord.voice");
  const line = logger.withRequestId("abc").format("INFO", "ok");
  expect(line).toMatch(/^\d{2}\.\d{2}\.\d{4} \d{2}:\d{2}:\d{2}:\d{3} :: /);
  expect(line).toContain("[ vaidcord.voice ");
  expect(line.endsWith("[ ok ] :: [ abc ]")).toBe(true);
  expect(logger.format("INFO","ok").endsWith("[ - ]")).toBe(true);
});

import { Client, RestMetrics } from "./index";

test("one logical request, two HTTP statuses", async () => {
  const metrics = new RestMetrics();
  const client = new Client().withMetrics(metrics);
  const original = globalThis.fetch;
  let calls = 0;
  try {
    globalThis.fetch = Object.assign(async () => ++calls === 1
      ? Response.json({retry_after: 0.001}, {status: 429})
      : Response.json({id: "42"}), original);
    await client.rest.getCurrentUser();
  } finally {
    globalThis.fetch = original;
  }
  const text = metrics.prometheus();
  for (const field of ['status="429"} 1','status="200"} 1','retries_total{sdk="typescript"} 1','_count{sdk="typescript"} 1']) {
    expect(text).toContain(field);
  }
  expect(new Logger("app").withDuration(1.25).format("INFO", "done")).toContain("1.250 ms");
});
