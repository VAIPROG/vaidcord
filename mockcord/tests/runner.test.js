import { test, expect } from "bun:test"
import { play, validate } from "../src/runner.js"

const step = { user_id: "2", content: "!join", expected: "Signup:name" }
const script = { version: 1, channel_id: "124", steps: [step, step] }

test("preflight checks every step before the first send", async () => {
  let calls = 0
  const api = { injectMessage() { calls++ } }
  for (const user_id of ["1", "01", "18446744073709551616", 42]) {
    await expect(play({ ...script, steps: [step, { ...step, user_id }] }, api, () => {})).rejects.toThrow("step 2")
  }
  expect(calls).toBe(0)
  expect(() => validate({ ...script, url: "https://example.org" })).toThrow()
  expect(() => validate({ ...script, steps: [] })).toThrow()
})

test("a stale report cannot hide a failed check or trigger the next message", async () => {
  let calls = 0
  const api = {
    injectMessage() { calls++; return { id: "10", channel_id: "124" } },
    events() {
      return [
        { type: "FSM_STEP", data: { message_id: "9", channel_id: "124", after: "Signup:name" } },
        { type: "FSM_STEP", data: { message_id: "10", channel_id: "124", after: null } }
      ]
    }
  }
  await expect(play(script, api, () => {})).rejects.toThrow("received idle")
  expect(calls).toBe(1)
})
