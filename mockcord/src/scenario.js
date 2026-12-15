// Browser-local scripts. Only Run sends messages to the selected channel.
const scenario = $('#scenario')
const steps = $('#steps')
const report = $('#report')
let running = false
let stopRequested = false

function showScenario(active) {
  $('#panel').classList.toggle('editing', active)
  $('#eventsTab').setAttribute('aria-pressed', String(!active))
  $('#scenarioTab').setAttribute('aria-pressed', String(active))
  if (active) {
    if (!steps.children.length) addStep(actor)
    updateStates().catch(() => { $('#states').textContent = 'Server unavailable' })
  }
}

$('#eventsTab').onclick = () => showScenario(false)
$('#scenarioTab').onclick = () => showScenario(true)

function addStep(id, text = '', expected = '') {
  const el = $('#stepTemplate').content.firstElementChild.cloneNode(true)
  const user = el.querySelector('select')
  for (const p of profiles.filter(p => !p.bot)) user.add(new Option(p.username + ' · ' + p.id, p.id))
  if (![...user.options].some(o => o.value === id)) user.add(new Option('Guest ' + id, id))
  user.value = id
  el.querySelector('.text').value = text
  el.querySelector('.expected').value = expected
  el.querySelector('.removeStep').onclick = () => el.remove()
  el.querySelector('.up').onclick = () => {
    if (el.previousElementSibling) steps.insertBefore(el, el.previousElementSibling)
  }
  el.oninput = () => { el.className = ''; report.textContent = '' }
  steps.append(el)
  return el
}

$('#append').onclick = () => addStep(actor).querySelector('.text').focus()
$('#sample').onclick = () => {
  if ([...steps.querySelectorAll('.text')].some(input => input.value) &&
      !confirm('Replace the current steps with the signup example?')) return
  steps.replaceChildren()
  addStep('2','!join','Signup:name')
  addStep('42','!join','Signup:name')
  addStep('2','Luna','Signup:confirm')
  addStep('42','Kai','Signup:confirm')
  addStep('2','yes','idle')
  report.textContent = 'Requires mockcord_signup.py --serve'
}

async function updateStates() {
  const rows = await request('fsm')
  const box = $('#states')
  box.replaceChildren(...rows.map(s => {
    const row = document.createElement('div')
    const label = document.createElement('span')
    const value = document.createElement('code')
    const person = profiles.find(p => p.id === s.user_id)
    label.textContent = s.scope === 'channel' ? '#' + s.channel_id :
      s.scope === 'guild' ? 'Guild ' + s.guild_id :
      (person?.username || 'Guest') + ' · ' + s.user_id
    value.textContent = s.after ?? 'idle'
    row.title = s.scope + ' · ' + (s.before ?? 'idle') + ' → ' + value.textContent + ' · message ' + s.message_id
    row.append(label,value)
    return row
  }))
  if (!rows.length) box.textContent = 'No steps observed yet'
}

async function checkState(message, expected) {
  const deadline = Date.now() + 5000
  while (Date.now() < deadline && !stopRequested) {
    const event = (await request('events')).find(e => e.type === 'FSM_STEP' &&
      e.data.message_id === message.id && e.data.channel_id === message.channel_id)
    if (event) {
      const actual = event.data.after ?? 'idle'
      if (actual !== expected) throw Error('Expected ' + expected + ', received ' + actual)
      return
    }
    await new Promise(resolve => setTimeout(resolve,100))
  }
  if (!stopRequested) throw Error('No FSM report within 5 seconds. Check the bot and inspect_fsm().')
}

$('#run').onclick = async () => {
  if (running) { stopRequested = true; return }
  const rows = [...steps.children]
  if (!rows.length || rows.some(row => !row.querySelector('.text').value.trim())) {
    report.textContent = 'Enter a message for every step.'
    return
  }
  const channel = url.split('/')[4]
  running = true
  stopRequested = false
  const controls = scenario.querySelectorAll('input, select, button:not(#run)')
  controls.forEach(c => c.disabled = true)
  $('#run').textContent = 'Stop'
  rows.forEach(row => row.className = '')
  let index = 0
  try {
    for (const row of rows) {
      index++
      report.textContent = 'Step ' + index + ' / ' + rows.length + ' · channel ' + channel
      row.className = 'working'
      const message = await request('messages', {
        user_id: row.querySelector('select').value,
        content: row.querySelector('.text').value, channel_id: channel
      })
      const expected = row.querySelector('.expected').value.trim()
      if (expected) await checkState(message, expected)
      if (stopRequested) {
        row.className = ''
        report.textContent = 'Stopped after sending step ' + index
        return
      }
      row.className = 'passed'
    }
    report.textContent = 'Completed ' + index + ' steps · channel ' + channel
  } catch (error) {
    rows[index-1].className = 'failed'
    report.textContent = 'Step ' + index + ' · ' + error.message
  } finally {
    running = false
    $('#run').textContent = 'Run'
    controls.forEach(c => c.disabled = false)
    await refresh()
    await updateStates().catch(() => {})
  }
}
