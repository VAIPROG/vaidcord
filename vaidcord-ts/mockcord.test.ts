import { test, expect } from "bun:test";
import { Client } from "./index";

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
