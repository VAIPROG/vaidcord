import type { Logger } from "./logging";
import { snowflake } from "./webhooks";

export interface RadioOptions {
  /** Executable path or an executable and fixed arguments, without shell parsing. */
  binary?: string | readonly [string, ...string[]];
  logger?: Logger;
  token?: string;
  targets?: Readonly<Record<string, string>>;
  pcm?: ReadableStream<Uint8Array> | Uint8Array;
  signal?: AbortSignal;
}

/** One self-deafened connection per guild. Without token and targets, verify offline. */
export function playRadio(options:RadioOptions={}) {
  return streamRadio(options);
}

/** Stream one consenting speaker as s16le, 48 kHz stereo. Chunks may split samples. */
export async function listenRadio(options: Omit<RadioOptions,"pcm"> & {
  userId:string;
  onAudio:(chunk:Uint8Array)=>void | Promise<void>;
}) {
  await streamRadio(options,{speaker:snowflake(options.userId),write:options.onAudio});
}

async function streamRadio({logger, binary = "vaidcord-radio", token = "", targets = {}, pcm, signal}: RadioOptions, sink?: {speaker:string;write:(data:Uint8Array)=>void | Promise<void>}) {
  signal?.throwIfAborted();
  const rooms = Object.entries(targets).map(([g, c]) => snowflake(g) + ":" + snowflake(c));
  if (Boolean(rooms.length) !== Boolean(token)) throw Error("Radio needs both a bot token and targets");
  const args = typeof binary === "string" ? [binary] : [...binary];
  if (rooms.length) args.push("--live");
  if (sink) {
    if (rooms.length>1 || pcm || typeof sink.write !== "function") throw Error("Listen needs one speaker, a callback and at most one room");
    args.push("--listen");
  }
  if (pcm) args.push("--pcm");
  logger = logger?.withLibrary("vaidcord.radio");
  logger?.debug("Starting voice worker");
  const child = Bun.spawn(args, {
    env: {...process.env, VAIDCORD_LISTEN_USER_ID: sink?.speaker ?? "", DISCORD_BOT_TOKEN: token, VAIDCORD_VOICE_TARGETS: rooms.join(",")},
    stdin: pcm ?? "ignore", stdout: "pipe", stderr: "inherit",
  });
  const stop = () => child.kill();
  signal?.addEventListener("abort", stop, {once:true});
  try {
    let output = "";
    if (sink) {
      for await (const chunk of child.stdout) {
        signal?.throwIfAborted();
        await sink.write(chunk);
      }
    } else output = await new Response(child.stdout).text();
    const status = await child.exited;
    signal?.throwIfAborted();
    if (status !== 0) throw Error("Voice worker failed with status " + status);
    logger?.success("Voice worker finished");
    return output.trim();
  } catch (error) {
    logger?.failed("Voice worker failed");
    throw error;
  } finally {
    signal?.removeEventListener("abort", stop);
    if (child.exitCode === null) stop();
  }
}
