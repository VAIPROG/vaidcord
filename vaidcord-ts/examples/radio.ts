import { listenRadio, playRadio } from "../index";

const live = Bun.argv.includes("--live");
const targets: Record<string, string> = {};
if (live) {
  for (const pair of (process.env.VAIDCORD_VOICE_TARGETS ?? "").split(",")) {
    const [guild, channel, extra] = pair.split(":");
    if (!guild || !channel || extra !== undefined || targets[guild]) throw Error("Use one guild:channel per guild");
    targets[guild] = channel;
  }
}
if (Bun.argv.includes("--listen")) {
  if (process.stdout.isTTY || Bun.argv.includes("--pcm")) throw Error("Pipe --listen to a PCM consumer without --pcm");
  await listenRadio({
    targets, token: live ? process.env.DISCORD_BOT_TOKEN : undefined,
    userId: live ? process.env.VAIDCORD_LISTEN_USER_ID ?? "" : "1",
    onAudio: chunk => new Promise<void>((resolve, reject) => {
      process.stdout.write(chunk, error => error ? reject(error) : resolve());
    }),
  });
} else console.log(await playRadio({
  targets, token: live ? process.env.DISCORD_BOT_TOKEN : undefined,
  pcm: Bun.argv.includes("--pcm") ? Bun.stdin.stream() : undefined,
}));
