// Shared by the browser and Bun. No URL or executable code is taken from a scenario.
export function validate(script) {
  if (script?.version !== 1 || typeof script.channel_id !== 'string' || !/^[1-9][0-9]{0,19}$/.test(script.channel_id) ||
      !Array.isArray(script.steps) || !script.steps.length || script.steps.length > 100 ||
      Object.keys(script).some(k => !['version', 'channel_id', 'steps'].includes(k))) {
    throw Error('Expected version 1, a numeric channel ID and 1–100 steps.')
  }
  for (const [i, step] of script.steps.entries()) {
    if (!step || Object.keys(step).some(k => !['user_id', 'content', 'expected'].includes(k)) ||
        typeof step.user_id !== 'string' || !/^[1-9][0-9]{0,19}$/.test(step.user_id) ||
        BigInt(step.user_id) < 2n || BigInt(step.user_id) > 18446744073709551615n ||
        typeof step.content !== 'string' || !step.content.trim() || step.content.length > 2000 ||
        /[\r\n]/.test(step.content) ||
        (step.expected !== undefined && (typeof step.expected !== 'string' ||
          step.expected.trim() !== step.expected || /[\r\n]/.test(step.expected) ||
          new TextEncoder().encode(step.expected).length > 256))) {
      throw Error('Invalid sender, message or expectation at step ' + (i + 1))
    }
  }
  return script
}

export async function play(script, api, progress, stopped = () => false) {
  validate(script)
  for (const [index, step] of script.steps.entries()) {
    if (stopped()) return false
    progress(index, 'working')
    try {
      const message = await api.injectMessage(script.channel_id, step.user_id, step.content)
      if (step.expected) {
        const deadline = Date.now() + 5000
        while (!stopped()) {
          const event = (await api.events()).find(e => e.type === 'FSM_STEP' &&
            e.data.message_id === message.id && e.data.channel_id === message.channel_id)
          if (event) {
            const actual = event.data.after ?? 'idle'
            if (actual !== step.expected) throw Error('Expected ' + step.expected + ', received ' + actual)
            break
          }
          if (Date.now() >= deadline) throw Error('No FSM report within 5 seconds. Check inspect_fsm().')
          await new Promise(resolve => setTimeout(resolve, 100))
        }
      }
      if (stopped()) return false
      progress(index, 'passed')
    } catch (error) {
      progress(index, 'failed')
      throw Error('Step ' + (index + 1) + ' · ' + error.message)
    }
  }
  return true
}
