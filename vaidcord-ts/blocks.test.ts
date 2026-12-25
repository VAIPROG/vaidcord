import { expect, test } from "bun:test";
import { heading, subheading, subtext, bullets, numbered } from "./index";

test("Discord message blocks", () => {
  expect(heading("A")).toBe("# A");
  expect(subheading("A")).toBe("## A");
  expect(subtext("A")).toBe("-# A");
  expect(bullets("A", "B")).toBe("- A\n- B");
  expect(numbered("A", "B")).toBe("1. A\n2. B");
  expect(bullets()).toBe("");
});
