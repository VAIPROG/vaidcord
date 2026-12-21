import { playRadio } from "../index";

const live = Bun.argv.includes("--live");
const targets: Record<string, string> = {};
if (live) {
  for (const pair of (process.env.VAIDCORD_VOICE_TARGETS ?? "").split(",")) {
    const [guild, channel, extra] = pair.split(":");
    if (!guild || !channel || extra !== undefined || targets[guild]) throw Error("Use one guild:channel per guild");
    targets[guild] = channel;
  }
}
console.log(await playRadio({
  targets, token: live ? process.env.DISCORD_BOT_TOKEN : undefined,
  pcm: Bun.argv.includes("--pcm") ? Bun.stdin.stream() : undefined,
}));
