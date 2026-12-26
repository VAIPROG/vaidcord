import { expect, test } from "bun:test";
import { resources } from "./resources.gen";
import { queryString, segment, withRateLimitRetry } from "./rest";

test("all generated methods preserve path segments, verb, body and query values", async () => {
  let call: unknown[];
  const rest = resources(async <T>(...args: unknown[]) => { call = args; return undefined as T; });
  const rows = await Promise.all(["routes", "go-extra", "typescript-extra"].map(async name =>
    (await Bun.file(import.meta.dir + "/../tools/" + name + ".txt").text()).trim().split(/\r?\n/)));
  expect(Object.keys(rest)).toHaveLength(rows.flat().length);
  for (const row of rows.flat()) {
    const [name, verb, template, body, , ...fields] = row.split(" ");
    const method = name.replace(/_([a-z])/g, (_, letter) => letter.toUpperCase()) as keyof typeof rest;
    const args: unknown[] = [];
    const path = template.replace(/\{\w+\}/g, () => {
      args.push("a/b ?猫");
      return "a%2Fb%20%3F%E7%8C%AB";
    });
    const payload = { name: "test" };
    if (body === "body") args.push(payload);
    const params = new URLSearchParams();
    const query: Record<string, unknown> = {};
    for (const f of fields) {
      const [key, kind] = f.replace("!", "").split(":");
      const value = kind === "bool" ? false : kind === "uint" ? 0 :
        ["ids", "strings"].includes(kind) ? ["42", "43"] : "42";
      query[key] = value;
      for (const v of Array.isArray(value) ? value : [value]) params.append(key, String(v));
    }
    if (fields.length) args.push(query);
    await Reflect.apply(rest[method], rest, args);
    expect(call!).toEqual([path + (fields.length ? "?" + params : ""), verb, ...(body === "body" ? [payload] : [])]);
  }
  expect(() => segment("..")).toThrow();
  expect(queryString({ omitted: undefined })).toBe("");
});

test("Discord 429 honors fractional seconds and a Retry-After fallback", async () => {
  const replies = [
    Response.json({retry_after: 0.001}, {status: 429}),
    new Response("", {status: 429, headers: {"Retry-After": "0"}}),
    new Response(null, {status: 204}),
  ];
  expect((await withRateLimitRetry(async () => replies.shift()!)).status).toBe(204);
  expect(replies).toHaveLength(0);
});

test("invalid or excessive waits fail immediately and repeated 429s stop", async () => {
  for (const [seconds, count] of [[-1, 1], [60, 1], [0, 3]]) {
    let calls = 0;
    await expect(withRateLimitRetry(async () => {
      calls++;
      return Response.json({retry_after: seconds}, {status: 429});
    })).rejects.toThrow("429");
    expect(calls).toBe(count);
  }
});

test("unsupported REST proxy cannot become a direct request", async () => {
  const { Client } = await import("./index");
  for (const proxyUrl of ["ss://secret", "socks6://localhost:123", "bad"]) {
    expect(() => new Client("PROD", "local", "1", {proxyUrl})).toThrow("unsupported REST proxy");
  }
});

test("REST sends the installed package version", async () => {
  const { Client, USER_AGENT } = await import("./index");
  const manifest = await Bun.file(import.meta.dir + "/package.json").json();
  const original = globalThis.fetch;
  let header = "";
  try {
    globalThis.fetch = Object.assign(async (_url: unknown, init?: RequestInit) => {
      header = new Headers(init?.headers).get("User-Agent") ?? "";
      return Response.json({id: "1"});
    }, original);
    await new Client().rest.getCurrentUser();
  } finally {
    globalThis.fetch = original;
  }
  expect(header).toBe(USER_AGENT);
  expect(header).toEndWith("vaidcord-ts/" + manifest.version);
});
