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

// Mutations are replayed only on explicit Discord rate limits.
export async function withRateLimitRetry(send: () => Promise<Response>, method = "POST"): Promise<Response> {
  let remaining = 10_000;
  for (let attempt = 0; ; attempt++) {
    let response: Response;
    const canRetry = method === "GET" && attempt < 2;
    const backoff = 250 * 2 ** attempt;
    try {
      response = await send();
    } catch (error) {
      if (!canRetry || backoff > remaining || (error instanceof Error && error.name === "AbortError")) throw error;
      remaining -= backoff;
      await new Promise(resolve => setTimeout(resolve, backoff));
      continue;
    }
    if (canRetry && [500, 502, 503, 504].includes(response.status)) {
      const header = response.headers.get("Retry-After");
      const delay = header === null ? backoff : Math.ceil(Number(header) * 1000);
      if (!Number.isFinite(delay) || delay < 0 || delay > remaining) return response;
      await response.body?.cancel();
      remaining -= delay;
      await new Promise(resolve => setTimeout(resolve, delay));
      continue;
    }
    if (response.status !== 429) return response;
    const header = response.headers.get("Retry-After")?.trim();
    const data = await response.json().catch(() => null) as { retry_after?: unknown } | null;
    const seconds = data?.retry_after ?? (header ? Number(header) : undefined);
    if (typeof seconds !== "number" || !Number.isFinite(seconds) || seconds < 0) {
      throw new Error("Discord status 429 without a valid retry delay");
    }
    const delay = Math.ceil(seconds * 1000);
    if (attempt >= 2 || delay > remaining) {
      throw new Error(`Discord status 429, retry after ${seconds} seconds`);
    }
    remaining -= delay;
    await new Promise(resolve => setTimeout(resolve, delay));
  }
}
