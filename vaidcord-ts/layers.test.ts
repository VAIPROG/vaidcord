import { test, expect } from "bun:test";
import { BaseMiddleware, type MessageData, type MessageNext, listenRadio, playRadio, socks5Proxy, withNetwork, WebhookClient } from "./index";
import { runMessage } from "./conversation";
import { readTargets, targetsForm, invitePath } from "./webhooks";
import type { DispatchMap } from "./dispatch";

test("a class layer can reject, replace and observe completion", async () => {
  class Audit extends BaseMiddleware {
    log: string[] = [];
    async handle(next: MessageNext, message: DispatchMap["MESSAGE_CREATE"], data: MessageData) {
      if (message.author?.bot) return;
      this.log.push("enter");
      try { await next({...message, content: message.content?.trim()}, {...data, user: message.author?.id}); }
      finally { this.log.push("leave"); }
    }
  }
  const audit = new Audit();
  const end = async (data: MessageData, message: DispatchMap["MESSAGE_CREATE"]) => {
    expect(data.user).toBe("42");
    expect(message.content).toBe("ok");
    throw Error("handler");
  };
  await runMessage([audit], {author:{bot:true}}, end);
  await expect(runMessage([audit], {content:" ok ", author:{id:"42"}}, end)).rejects.toThrow("handler");
  expect(audit.log).toEqual(["enter","leave"]);
});

test("webhook threads, response aliases and target CSV round trip", async () => {
  const calls: string[] = [];
  const hook = new WebhookClient(async <T>(method: string, path: string) => {
    calls.push(method + " " + path);
    return {id:"42"} as T;
  }).thread("8");
  await hook.fetch();
  await hook.modify({name:"local"});
  await hook.send("hello");
  await hook.send({content:"ok"}, {wait:false});
  await hook.github("push", {});
  await hook.slack({text:"event"});
  await hook.getMessage("9");
  await hook.edit("9","fixed",true);
  await hook.deleteMessage("9");
  await hook.original();
  await hook.editOriginal("updated");
  await hook.deleteOriginal();
  await hook.delete();
  expect(calls).toEqual(["GET ","PATCH ","POST ?thread_id=8&wait=true","POST ?thread_id=8&wait=false",
    "POST /github?thread_id=8&wait=true","POST /slack?thread_id=8&wait=true",
    "GET /messages/9?thread_id=8","PATCH /messages/9?thread_id=8&with_components=true",
    "DELETE /messages/9?thread_id=8","GET /messages/@original?thread_id=8",
    "PATCH /messages/@original?thread_id=8","DELETE /messages/@original?thread_id=8","DELETE "]);
  expect(invitePath("a/b")).toBe("/invites/a%2Fb/target-users");
  const ids = ["9007199254740993","2"];
  const csv = targetsForm(ids).get("target_users_file") as File;
  expect(readTargets(await csv.text())).toEqual(ids);
  expect(() => readTargets("email\nx")).toThrow();
  expect(() => targetsForm(["-1"])).toThrow();
});

test("voice subprocess pipes PCM and checks listen parameters", async () => {
  const binary = [process.execPath, import.meta.dir + "/radio-worker.fixture.ts"] as const;
  expect(await playRadio({binary})).toBe("offline");
  expect(await playRadio({binary,pcm:new TextEncoder().encode("samples")})).toBe("samples");
  let bytes=0;
  await listenRadio({binary,userId:"42",onAudio:data=>{ bytes+=data.length; }});
  expect(bytes).toBe(4);
  await expect(playRadio({binary,targets:{"1":"2"}})).rejects.toThrow("both");
  await expect(playRadio({binary,token:"fixture",targets:{"1":"2"}})).rejects.toThrow("failed");
  await expect(listenRadio({binary,token:"fixture",targets:{"1":"2","3":"4"},userId:"42",onAudio:()=>{}})).rejects.toThrow("one speaker");
});

test("transport starts on loopback and closes on callback failure",async ()=>{
  expect(socks5Proxy("::1",7777,"test","p@ss")).toBe("socks5://test:p%40ss@[::1]:7777");
  expect(()=>socks5Proxy("/bad",1,"a","b")).toThrow();
  expect(()=>socks5Proxy("host",1,"","b")).toThrow();
  const binary="../tools/transport/target/debug/vaidcord-transport" + (process.platform === "win32" ? ".exe" : "");
  if (await Bun.file(binary).exists()) {
    await expect(withNetwork({binary, hosts:{"fixture.invalid":"127.0.0.1"}},async url=>{
      expect(new URL(url).hostname).toBe("127.0.0.1");
      throw Error("inside");
    })).rejects.toThrow("inside");
  }
});

test("server settings, channels and boost tiers stay local", async () => {
  const { MockCord } = await import("./index");
  const mock = new MockCord();
  const a = await mock.createGuild("Studio A");
  const b = await mock.createGuild("Studio B");
  await mock.createVoiceChannel(a, "Session");
  await mock.createVoiceChannel(a, "Backstage");
  expect(await mock.api.rest.listGuildChannels(a)).toHaveLength(2);
  expect(await mock.api.rest.listGuildChannels(b)).toHaveLength(0);
  expect((await mock.setBoosts(a, 7)).premium_tier).toBe(2);
  expect((await mock.api.rest.fetchGuild(b))?.premium_tier).toBe(0);
  await expect(mock.setBoosts(a, -1)).rejects.toThrow("400");
  expect((await mock.api.rest.fetchGuild(a))?.premium_tier).toBe(2);
});
