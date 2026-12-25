import { MockCord } from "../vaidcord-ts/index";
import { play, validate } from "./src/runner.js";

try {
  const [file, option, ...rest] = Bun.argv.slice(2);
  if (!file || (option !== undefined && option !== "--check") || rest.length) {
    throw Error("Usage: bun mockcord/run.ts <scenario.json> [--check]");
  }
  const source = Bun.file(file);
  if (source.size > 2_000_000) throw Error("Scenario exceeds 2 MB");
  const script = validate(await source.json());
  if (!option) {
    await play(script, new MockCord(), (index: number, status: string) => {
      if (status === "passed") console.log("PASS", index + 1);
    });
  }
  console.log(option ? "Validated" : "Completed", script.steps.length, "steps on channel", script.channel_id);
} catch (error) {
  console.error(error instanceof Error ? error.message : error);
  process.exitCode = 1;
}
