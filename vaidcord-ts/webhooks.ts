import { queryString, segment } from "./rest";
import type { Message, MessagePayload } from "./index";

type Json = Record<string, unknown>;
type Body = string | MessagePayload | Json | FormData;
type Call = <T>(method: string, suffix: string, payload?: object, event?: string) => Promise<T>;
export interface SendOptions {
  wait?: boolean;
  with_components?: boolean;
}

export function snowflake(id: string) {
  if (typeof id !== "string" || !/^[1-9]\d{0,19}$/.test(id) || BigInt(id) > 0xffffffffffffffffn)
    throw new TypeError("Expected a positive Discord ID");
  return id;
}

function body(value: Body) {
  return typeof value === "string" ? { content: value, allowed_mentions: { parse: [] } } : value;
}

export function invitePath(code: string) {
  return "/invites/" + segment(code) + "/target-users";
}

export function readTargets(csv: string) {
  const rows = csv.replace(/^\uFEFF/, "").replace(/\r?\n$/, "").split(/\r?\n/);
  const header = rows.shift();
  if (header !== "user_id" && header !== '"user_id"') throw new Error("Expected user_id CSV header");
  return rows.map(row => snowflake(row.replace(/^"(\d+)"$/, "$1")));
}

export function targetsForm(ids: readonly string[]) {
  const form = new FormData();
  const csv = "user_id\r\n" + ids.map(id => snowflake(id) + "\r\n").join("");
  form.append("target_users_file", new Blob([csv], { type: "text/csv" }), "users.csv");
  return form;
}

export class WebhookClient {
  readonly #call: Call;
  readonly #thread?: string;

  constructor(call: Call, thread?: string) {
    this.#call = call;
    this.#thread = thread;
  }
  thread(id: string) { return new WebhookClient(this.#call, snowflake(id)); }
  #query(options: SendOptions = {}) {
    return queryString({ thread_id: this.#thread, ...options });
  }
  #message(id: string) {
    return "/messages/" + (id === "@original" ? id : snowflake(id));
  }
  fetch() { return this.#call<Json>("GET", ""); }
  modify(fields: Json) { return this.#call<Json>("PATCH", "", fields); }
  delete() { return this.#call<void>("DELETE", ""); }
  send(value: Body, options?: SendOptions & { wait?: true }): Promise<Message>;
  send(value: Body, options: SendOptions): Promise<Message | undefined>;
  send(value: Body, options: SendOptions = {}) {
    return this.#call<Message | undefined>("POST", this.#query({ ...options, wait: options.wait ?? true }), body(value));
  }
  github(event: string, value: Json, wait = true) {
    return this.#call<Json | undefined>("POST", "/github" + this.#query({ wait }), value, event);
  }
  slack(value: Json | FormData, wait = true) {
    return this.#call<Json | undefined>("POST", "/slack" + this.#query({ wait }), value);
  }
  getMessage(id: string) { return this.#call<Message>("GET", this.#message(id) + this.#query()); }
  edit(id: string, value: Body, withComponents?: boolean) {
    return this.#call<Message>("PATCH", this.#message(id) + this.#query({ with_components: withComponents }), body(value));
  }
  deleteMessage(id: string) { return this.#call<void>("DELETE", this.#message(id) + this.#query()); }
  original() { return this.getMessage("@original"); }
  editOriginal(value: Body, withComponents?: boolean) { return this.edit("@original", value, withComponents); }
  deleteOriginal() { return this.deleteMessage("@original"); }
}
