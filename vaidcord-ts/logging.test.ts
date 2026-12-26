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
  expect(log.format("ERR","test")).toBe("[ERR     ] [voice                   ] test");
  expect(log.format("ERR","test",true)).toContain("38;5;15;48;5;196mERR     \x1b[0m");
  expect(() => new Logger("voice", {styles:{ERR:{fg:-1,bg:0}}})).toThrow();
});
