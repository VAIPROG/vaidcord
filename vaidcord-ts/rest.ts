export type Payload = Record<string, unknown> | readonly Record<string, unknown>[];
export type Request = <T>(path: string, method: string, body?: object) => Promise<T>;

export function segment(value: string): string {
  if (typeof value !== "string" || !value || value === "." || value === "..")
    throw new TypeError("Expected a non-empty Discord path segment");
  return encodeURIComponent(value);
}

export function queryString(query: Record<string, string | number | boolean | readonly string[] | undefined>) {
  const params = new URLSearchParams();
  for (const [name, value] of Object.entries(query)) {
    if (value === undefined) continue;
    for (const item of Array.isArray(value) ? value : [value]) params.append(name, String(item));
  }
  return params.size ? "?" + params : "";
}
