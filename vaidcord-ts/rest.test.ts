import { expect, test } from "bun:test";
import { resources } from "./resources.gen";
import { queryString, segment } from "./rest";

test("all generated methods preserve path segments, verb, body and query values", async () => {
  let call: unknown[];
  const rest = resources(async <T>(...args: unknown[]) => { call = args; return undefined as T; });
  const rows = await Promise.all(["routes", "go-extra", "typescript-extra"].map(async name =>
    (await Bun.file(import.meta.dir + "/../tools/" + name + ".txt").text()).trim().split("\n")));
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
