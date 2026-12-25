import { withMockCord } from "../../vaidcord-ts/index";
const bin = process.env.MOCKCORD_MANAGED_BIN;
if (!bin) throw Error("Set MOCKCORD_MANAGED_BIN");
const marker = new Error("test failed");
try {
  await withMockCord(async mock => {
    const accepted = await withMockCord(async () => true, bin).catch(() => false);
    if (accepted) throw Error("Occupied port accepted");
    await mock.injectMessage("123", "42", "owned");
    throw marker;
  }, bin);
} catch (error) {
  if (error !== marker) throw error;
}
await withMockCord(mock => mock.injectMessage("123", "42", "fresh"), bin);
