import { MockCord, confirm } from "../index";

const mock = new MockCord();
const prompt = await mock.api.sendMessage("123", confirm("Join the next voice check?", "lounge"));
console.log("Open http://127.0.0.1:18081 and choose Confirm or Cancel in #general.");
try {
  const click = await mock.waitForButton(prompt, { timeout: 60_000 });
  const joined = click.data.custom_id === "lounge:yes";
  await mock.api.respond(click, joined ? "You're on the list." : "Maybe next time.");
} finally {
  // A timeout should also remove the buttons.
  await mock.api.editMessage("123", prompt.id, { components: [] });
}
