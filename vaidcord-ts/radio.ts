import { snowflake } from "./webhooks";

export interface RadioOptions {
  binary?: string;
  token?: string;
  targets?: Readonly<Record<string, string>>;
  pcm?: ReadableStream<Uint8Array> | Uint8Array;
  signal?: AbortSignal;
}

/** One self-deafened connection per guild. Without token and targets, verify offline. */
export async function playRadio({binary = "vaidcord-radio", token = "", targets = {}, pcm, signal}: RadioOptions = {}) {
  signal?.throwIfAborted();
  const rooms = Object.entries(targets).map(([g, c]) => snowflake(g) + ":" + snowflake(c));
  if (Boolean(rooms.length) !== Boolean(token)) throw Error("Radio needs both a bot token and targets");
  const args = [binary];
  if (rooms.length) args.push("--live");
  if (pcm) args.push("--pcm");
  const child = Bun.spawn(args, {
    env: {...process.env, DISCORD_BOT_TOKEN: token, VAIDCORD_VOICE_TARGETS: rooms.join(",")},
    stdin: pcm ?? "ignore", stdout: "pipe", stderr: "inherit",
  });
  const stop = () => child.kill();
  signal?.addEventListener("abort", stop, {once:true});
  try {
    const output = await new Response(child.stdout).text();
    const status = await child.exited;
    signal?.throwIfAborted();
    if (status !== 0) throw Error("Voice worker failed with status " + status);
    return output.trim();
  } finally {
    signal?.removeEventListener("abort", stop);
    if (child.exitCode === null) stop();
  }
}
