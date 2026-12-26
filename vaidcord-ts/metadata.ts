import manifest from "./package.json";

export const VERSION = manifest.version;
export const USER_AGENT = `DiscordBot (https://github.com/VAIPROG/vaidcord, ${VERSION}) vaidcord-ts/${VERSION}`;
