import { play, validate } from './runner.js'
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

function readForm() {
  return validate({
    version: 1, channel_id: url.split('/')[4],
    steps: [...steps.children].map(row => ({
      user_id: row.querySelector('select').value,
      content: row.querySelector('.text').value,
      expected: row.querySelector('.expected').value.trim()
    }))
  })
}

function loadScript(script) {
  validate(script)
  if (running || ([...steps.querySelectorAll('.text')].some(input => input.value) &&
      !confirm('Replace the current scenario?'))) return
  const target = document.querySelector('[data-channel="' + script.channel_id + '"]')
  if (!target) throw Error("Create channel " + script.channel_id + " before running this scenario")
  target.click()
  steps.replaceChildren()
  for (const step of script.steps) addStep(step.user_id, step.content, step.expected)
  report.textContent = 'Loaded ' + script.steps.length + ' steps. Review before running.'
}

$('#sample').onclick = async () => {
  try { loadScript(await (await fetch('/signup.json')).json()) }
  catch (error) { report.textContent = error.message }
}
$('#import').onclick = () => $('#scriptFile').click()
$('#scriptFile').onchange = async e => {
  const file = e.target.files[0]
  if (!file) return
  try {
    if (file.size > 2000000) throw Error('Scenario exceeds 2 MB')
    loadScript(JSON.parse(await file.text()))
  } catch (error) { report.textContent = error.message }
  finally { e.target.value = '' }
}
$('#export').onclick = () => {
  try {
    const script = readForm()
    const link = document.createElement('a')
    link.href = URL.createObjectURL(new Blob([JSON.stringify(script, null, 2)], {type:'application/json'}))
    link.download = 'mockcord-' + script.channel_id + '.json'
    link.click()
    setTimeout(() => URL.revokeObjectURL(link.href), 1000)
  } catch (error) { report.textContent = error.message }
}

$('#run').onclick = async () => {
  if (running) { stopRequested = true; return }
  const rows = [...steps.children]
  let script
  try { script = readForm() }
  catch (error) { report.textContent = error.message; return }
  running = true
  stopRequested = false
  const controls = scenario.querySelectorAll('input, select, button:not(#run)')
  controls.forEach(c => c.disabled = true)
  $('#run').textContent = 'Stop'
  rows.forEach(row => row.className = '')
  const api = {
    injectMessage: (channel_id, user_id, content) => request('messages', {channel_id,user_id,content}),
    events: () => request('events')
  }
  try {
    const done = await play(script, api, (index, status) => {
      report.textContent = 'Step ' + (index + 1) + ' / ' + rows.length + ' · channel ' + script.channel_id
      rows[index].className = status
    }, () => stopRequested)
    report.textContent = done ? 'Completed ' + rows.length + ' steps · channel ' + script.channel_id : 'Stopped'
  } catch (error) {
    report.textContent = error.message
  } finally {
    running = false
    $('#run').textContent = 'Run'
    controls.forEach(c => c.disabled = false)
    await refresh()
    await updateStates().catch(() => {})
  }
}
window.updateStates = updateStates
