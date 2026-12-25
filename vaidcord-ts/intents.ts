const flags = {
  guilds: 1 << 0,
  guildMembers: 1 << 1,
  guildModeration: 1 << 2,
  guildExpressions: 1 << 3,
  guildIntegrations: 1 << 4,
  guildWebhooks: 1 << 5,
  guildInvites: 1 << 6,
  guildVoiceStates: 1 << 7,
  guildPresences: 1 << 8,
  guildMessages: 1 << 9,
  guildMessageReactions: 1 << 10,
  guildMessageTyping: 1 << 11,
  directMessages: 1 << 12,
  directMessageReactions: 1 << 13,
  directMessageTyping: 1 << 14,
  messageContent: 1 << 15,
  guildScheduledEvents: 1 << 16,
  autoModerationConfiguration: 1 << 20,
  autoModerationExecution: 1 << 21,
  guildMessagePolls: 1 << 24,
  directMessagePolls: 1 << 25,
} as const;
export type IntentName = keyof typeof flags;

function select(...names: IntentName[]): number {
  return names.reduce((bits, name) => {
    if (!Object.hasOwn(flags, name)) throw new RangeError("Unknown intent: " + name);
    return bits | flags[name];
  }, 0);
}

export const Intents = {
  ...flags,
  select,
  textCommands: () => select("guilds", "guildMessages", "messageContent"),
  all: () => Object.values(flags).reduce<number>((bits, flag) => bits | flag, 0),
  unprivileged: (): number => Intents.all() & ~select("guildMembers", "guildPresences", "messageContent"),
};
