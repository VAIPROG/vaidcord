// The offline worker should never inherit live credentials.
if (process.env.DISCORD_BOT_TOKEN || process.env.VAIDCORD_VOICE_TARGETS) process.exit(1);
switch (process.argv[2]) {
  case "--listen":
    if (process.env.VAIDCORD_LISTEN_USER_ID !== "42") process.exit(1);
    await Bun.write(Bun.stdout, "abcd");
    break;
  case "--pcm":
    await Bun.write(Bun.stdout, await Bun.stdin.bytes());
    break;
  case undefined:
    console.log("offline");
    break;
  default:
    process.exit(2);
}
export {};
