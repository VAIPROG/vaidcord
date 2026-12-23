import { expect, test } from "bun:test";
import { voiceState } from "./index";

const rows = await Bun.file(import.meta.dir + "/../vaidcord-rust/tests/fixtures/voice-states.json").json();

for (const row of rows) {
  test("voice state: " + row.name, () => {
    if (!row.expected) {
      expect(() => voiceState(row.d)).toThrow();
      return;
    }
    const { channelId, left, isMuted, isDeafened } = voiceState(row.d);
    expect(channelId).toBe(row.d.channel_id);
    expect({ left, muted: isMuted, deafened: isDeafened }).toEqual(row.expected);
  });
}
