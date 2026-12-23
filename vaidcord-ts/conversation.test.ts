import { expect, test } from "bun:test";
import { Form, messageGuard } from "./index";
import { runMessage } from "./conversation";

test("message middleware wraps accepted messages and guards next", async () => {
  const log: string[] = [];
  const guard = messageGuard({ channels: ["1"], prefix: "!" });
  for (const message of [{channel_id:"1", content:"!"}, {channel_id:"2", content:"!"},
    {channel_id:"1", content:"!", author:{bot:true}}, {channel_id:"1",content:"hi"}]) {
    await runMessage([guard, async (_, next) => { log.push("before"); await next(); log.push("after"); }],
      message, async () => { log.push("handler"); });
  }
  expect(log).toEqual(["before","handler","after"]);
  await expect(runMessage([async (_, next) => { await next(); await next(); }], {}, async () => {})).rejects.toThrow("twice");
});

test("forms retain answers when rewinding and clear on finish", () => {
  const f = new Form("Join", "name", "city");
  expect(() => new Form("X","a","a")).toThrow();
  expect(() => f.capture("Ada")).toThrow();
  expect(f.advance()).toBe("Join:name");
  expect(f.capture("Ada")).toBe("Join:city");
  expect(f.rewind()).toBe("Join:name");
  f.capture("Luna");
  expect(f.capture("Paris")).toBeUndefined();
  expect(f.finish()).toEqual({name:"Luna",city:"Paris"});
  expect(f.state).toBeUndefined();
  expect(f.data).toEqual({});
});

test("providers isolate concurrent messages and restore shadowed fields", async () => {
  const { provide } = await import("./index");
  await Promise.all(["one", "two"].map(content => runMessage([
    provide("label", () => "outer"),
    async (_, next, data) => { await next(); expect(data.label).toBe("outer"); },
    provide("label", async m => m.content),
  ], { content }, async data => { expect(data.label).toBe(content); })));
});
