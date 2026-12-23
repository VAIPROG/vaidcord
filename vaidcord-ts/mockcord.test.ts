import { test, expect } from "bun:test";
import { Client, MockCord, actionRow, button, confirm } from "./index";

test("require explicit credentials for production", () => {
  expect(() => new Client("PROD")).toThrow();
});

test("send and read back a local message", async () => {
  const api = new Client();
  const sent = await api.sendMessage("123", "**Bun** online");
  expect(sent.author.bot).toBe(true);
  expect(await api.listMessages("123")).toContainEqual(sent);
  await expect(api.sendMessage("123", " ")).rejects.toThrow("400");
  await expect(api.listMessages("999")).rejects.toThrow("404");
});

test("voice room relays a PCM frame to the other participant", async () => {
  const a = new WebSocket("ws://127.0.0.1:18081/voice");
  const b = new WebSocket("ws://127.0.0.1:18081/voice");
  b.binaryType = "arraybuffer";
  try {
    await Promise.all([a, b].map(ws => new Promise<void>((resolve, reject) => {
      ws.onopen = () => resolve();
      ws.onerror = reject;
    })));
    const data = new Promise<ArrayBuffer>(resolve => {
      b.onmessage = event => resolve(event.data);
    });
    const pcm = Int16Array.from({ length: 960 }, (_, i) => i - 480);
    a.send(pcm);
    expect(new Int16Array(await data)).toEqual(pcm);
  } finally {
    a.close();
    b.close();
  }
});

test("guest fixtures and message lifecycle stay in their channel", async () => {
  const mock = new MockCord();
  const api = mock.api;
  const before = await api.listMessages("123");
  expect(await api.listMessages("124")).toEqual([]);
  const guest = await mock.injectMessage("124", "42", "!join");
  expect(guest.author.id).toBe("42");
  expect(guest.author.bot).toBe(false);
  await expect(mock.injectMessage("124", "1", "fake bot")).rejects.toThrow("400");
  await expect(api.editMessage("124", guest.id, "changed")).rejects.toThrow("403");
  await expect(api.getMessage("123", guest.id)).rejects.toThrow("404");
  const sent = await api.sendMessage("124", "waiting");
  await api.editMessage("124", sent.id, "ready");
  expect((await api.getMessage("124", sent.id)).content).toBe("ready");
  await api.deleteMessage("124", sent.id);
  await expect(api.getMessage("124", sent.id)).rejects.toThrow("404");
  expect(await mock.resetChannel("124")).toBe(1);
  expect(await api.listMessages("124")).toEqual([]);
  expect(await api.listMessages("123")).toEqual(before);
});

test("a transient GET retries while control requests remain usable", async () => {
  const mock = new MockCord();
  await mock.httpError(503);
  try {
    await mock.events();
    await expect(mock.api.listMessages("123")).resolves.toBeArray();
    await mock.api.listMessages("123");
    expect((await mock.events()).some(e => e.type === "REST" && e.data.injected)).toBe(true);
  } finally {
    await mock.clearFaults();
  }
});

test("FSM reports bind to stored guest messages and preserve scope", async () => {
  const mock = new MockCord();
  const guest = await mock.injectMessage("123", "51", "!join");
  const member = await mock.reportState(guest, "member", null, "Signup:name");
  expect(member.user_id).toBe("51");
  const user = await mock.reportState(guest, "user", null, "Active");
  expect(await mock.states()).toContainEqual(member);
  expect(await mock.states()).toContainEqual(user);
  const next = await mock.reportState(guest, "member", "Signup:name", null);
  expect((await mock.states())[0]).toEqual(next);
  expect(await mock.states()).not.toContainEqual(member);
  await mock.api.deleteMessage("123", guest.id);
  await expect(mock.reportState(guest, "member", null, "bad")).rejects.toThrow("404");
});

test("guild search respects repeated filters and paginates the combined result", async () => {
  const mock = new MockCord();
  const first = await mock.injectMessage("123", "71", "Сигнал +&猫");
  const last = await mock.injectMessage("124", "72", "Сигнал +&猫");
  try {
    const page = await mock.api.searchGuildMessages("999", {
      content: "сигнал +&猫", author_id: ["71", "72"], channel_id: ["123", "124"],
      sort_order: "asc", offset: 1, limit: 1,
    });
    if ("retry_after" in page) throw Error("unexpected pending index");
    expect(page.total_results).toBe(2);
    expect(page.messages[0][0].id).toBe(last.id);
    expect(page.messages[0][0].hit).toBe(true);
    await expect(mock.api.searchGuildMessages("999", {limit: 26})).rejects.toThrow("400");
  } finally {
    await mock.api.deleteMessage("123", first.id);
    await mock.api.deleteMessage("124", last.id);
  }
});

test("wait for a pending index and stream two pages", async () => {
  const mock = new MockCord();
  const ids: string[] = [];
  try {
    for (let i = 0; i < 26; i++) ids.push((await mock.injectMessage("123", "93", "test")).id);
    await mock.indexPending(2);
    const seen: string[] = [];
    for await (const hit of mock.api.iterSearchHits("999", { author_id: ["93"], limit: 26 })) {
      seen.push(hit.id);
    }
    expect(seen).toEqual([...ids].reverse());
    await mock.indexPending(1, 11);
    await expect(mock.api.searchGuildMessagesReady("999")).rejects.toThrow("still pending");
  } finally {
    await mock.clearFaults();
    for (const id of ids) await mock.api.deleteMessage("123", id);
  }
});

test("rich messages dispatch only enabled buttons and acknowledge once", async () => {
  const mock = new MockCord();
  const row = actionRow(button("Join", "join", 3), { ...button("Leave", "leave"), disabled: true });
  const sent = await mock.api.sendMessage("124", { embeds: [{ title: "Lounge" }], components: [row] });
  expect(sent.content).toBe("");
  await expect(mock.clickButton(sent, "leave")).rejects.toThrow("400");
  await expect(mock.clickButton(sent, "missing")).rejects.toThrow("400");
  const event = await mock.clickButton(sent, "join", "27");
  expect(event.member.user.id).toBe("27");
  expect(event.data.custom_id).toBe("join");
  expect((await mock.events()).some(e => e.type === "INTERACTION_CREATE" && e.data.id === event.id)).toBe(true);
  await mock.api.respond(event, "Welcome!");
  await expect(mock.api.respond(event, "Again")).rejects.toThrow("400");
  expect((await mock.api.listMessages("124"))[0].content).toBe("Welcome!");
  const updated = await mock.api.editMessage("124", sent.id, { components: [] });
  expect(updated.embeds).toEqual(sent.embeds);
  await expect(mock.clickButton(sent, "join")).rejects.toThrow("400");
  await expect(mock.api.editMessage("124", sent.id, { embeds: [] })).rejects.toThrow("400");
});

test("confirmation keys reserve space for the suffix", () => {
  expect(confirm("Join?", "room").components?.[0].components.map(b => b.custom_id)).toEqual(["room:yes", "room:no"]);
  expect(() => confirm("Join?", "🎵".repeat(49))).toThrow();
});

test("wait for a particular guest's button on a fresh prompt", async () => {
  const mock = new MockCord();
  const sent = await mock.api.sendMessage("124", confirm("Join?", "signup"));
  const pending = mock.waitForButton(sent, { user: "31", timeout: 2000 });
  await mock.clickButton(sent, "signup:no", "32");
  const accepted = await mock.clickButton(sent, "signup:yes", "31");
  expect(await pending).toEqual(accepted);
  await expect(mock.waitForButton(sent, { customId: "missing", timeout: 30 })).rejects.toThrow();
});

test("public user data excludes test notes", async () => {
  const mock = new MockCord();
  const local = await mock.setProfile("61", { username: "Nora", global_name: "N", bio: "Local only" });
  expect(local.bio).toBe("Local only");
  const user = await mock.api.rest.fetchUser("61");
  expect(user?.global_name).toBe("N");
  expect(user).not.toHaveProperty("bio");
  await expect(mock.setProfile("61", { bio: "a".repeat(191) })).rejects.toThrow("400");
  await expect(mock.api.rest.fetchUser("6144444")).rejects.toThrow("404");
});

test("wait for the next matching bot reply without polling", async () => {
  const mock = new MockCord();
  const prompt = await mock.injectMessage("123", "42", "!ping");
  const pending = mock.waitForReply(prompt, { content: "pong" });
  await mock.webhook().send("pong");
  await mock.api.sendMessage("124", "pong");
  await mock.api.sendMessage("123", "other");
  const sent = await mock.api.sendMessage("123", "pong");
  expect((await pending).id).toBe(sent.id);
  await expect(mock.waitForReply(sent, { timeoutMs: 10 })).rejects.toThrow("404");
});

test("two local bots have independent REST identities and Gateway READY", async () => {
  const server = new MockCord();
  const id = await server.createChannel("launch");
  try {
    const [a,b] = await Promise.all([server.createBot("Pilot"), server.createBot("Engineer")]);
    expect(a.botId).not.toBe(b.botId);
    const gateway = a.api.gateway({ intents: ["guilds"] });
    const ready: string[] = [];
    gateway.on("READY", data => { ready.push(String(data.user?.id)); gateway.stop(); });
    await gateway.start(AbortSignal.timeout(3000));
    expect(ready).toEqual([a.botId]);
    const question = await server.injectMessage(id, "42", "!check");
    await a.api.sendMessage(id, "yes");
    const sent = await b.api.sendMessage(id, "ready");
    expect(sent.author.id).toBe(b.botId);
    expect((await b.waitForReply(question)).id).toBe(sent.id);
  } finally {
    await server.api.rest.deleteChannel(id);
  }
  await expect(server.api.listMessages(id)).rejects.toThrow("404");
});

test("chat pins persist and unreact keeps the second bot's vote", async () => {
  const mock = new MockCord();
  const room = await mock.createChannel("status-board");
  try {
    const other = await mock.createBot("Sound tech");
    const chat = mock.api.chat(room);
    const { id } = await chat.say("Ready");
    await chat.pin(id);
    expect((await chat.get(id)).pinned).toBe(true);
    await chat.unpin(id);
    expect((await chat.get(id)).pinned).toBe(false);
    const voters = () => mock.api.rest.listReactions(room, id, "🎧");
    await other.api.chat(room).react(id, "🎧");
    const first = await voters();
    expect(first).toHaveLength(1);
    await chat.react(id, "🎧");
    expect(await voters()).toHaveLength(2);
    await chat.unreact(id, "🎧");
    await chat.unreact(id, "🎧");
    expect(await voters()).toEqual(first);
  } finally {
    await mock.api.rest.deleteChannel(room);
  }
});

test("burst retries are idempotent and preserve ordinary votes", async () => {
  const mock = new MockCord();
  const chat = mock.api.chat("123");
  const { id } = await chat.say("Vote");
  try {
    await chat.react(id, "dance:123456789012345678");
    const voters = (type: number) => mock.api.rest.listReactions("123", id, "dance:123456789012345678", { type });
    for (const present of [true, true, false, false]) {
      await mock.superReact("123", id, "42", "dance:123456789012345678", present);
      expect((await voters(1)).map(user => user.id)).toEqual(present ? ["42"] : []);
      expect(await voters(0)).toHaveLength(1);
    }
  } finally {
    await chat.delete(id);
  }
});

test("bot may react both ways and unreact clears its own two votes", async () => {
  const mock = new MockCord();
  const chat = mock.api.chat("123");
  const { id } = await chat.say("Headphones");
  try {
    const votes = (type: number) => mock.api.rest.listReactions("123", id, "🎧", { type });
    await chat.react(id, "🎧");
    await chat.superReact(id, "🎧");
    expect(await votes(0)).toHaveLength(1);
    expect(await votes(1)).toHaveLength(1);
    await chat.unreact(id, "🎧");
    expect(await votes(0)).toHaveLength(0);
    expect(await votes(1)).toHaveLength(0);
  } finally {
    await chat.delete(id);
  }
});
