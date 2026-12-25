function node(tag, text) {
  const el = document.createElement(tag)
  el.textContent = text
  return el
}

function renderRich(container, message) {
  for (const embed of message.embeds || []) {
    const card = node('section', '')
    card.className = 'embed'
    if (Number.isInteger(embed.color)) card.style.borderLeftColor = '#' + embed.color.toString(16).padStart(6,'0')
    if (embed.title) card.append(node('strong', embed.title))
    if (embed.description) card.append(node('p', embed.description))
    for (const field of embed.fields || []) {
      const item = node('div', '')
      item.append(node('strong', field.name), node('p', field.value))
      if (field.inline) item.className = 'inline'
      card.append(item)
    }
    container.append(card)
  }
  for (const row of message.components || []) {
    const actions = node('div', '')
    actions.className = 'buttons'
    for (const b of row.components) {
      const btn = node('button', b.label)
      btn.dataset.style = b.style
      btn.disabled = !!b.disabled
      btn.onclick = async () => {
        btn.disabled = true
        try {
          await request('click', {message_id:message.id, channel_id:message.channel_id, user_id:actor, custom_id:b.custom_id})
          $('#warning').textContent = ''
          await inspect()
        } catch (e) { $('#warning').textContent = e.message }
        finally { btn.disabled = false }
      }
      actions.append(btn)
    }
    container.append(actions)
  }
}

function filterChat() {
  const q = $('#find').value.trim().toLowerCase()
  $('#intro').hidden = !!q
  for (const row of $('#messages').children) row.hidden = !row.textContent.toLowerCase().includes(q)
}

function directory() {
  const q = $('#query').value.toLowerCase().trim()
  const users = profiles.filter(u => (!u.bot || $('#all').ariaPressed === 'true') &&
    ([u.username,u.global_name].some(name => name?.toLowerCase().includes(q)) || u.id.includes(q)))
  $('#contacts h2').textContent = 'Profiles — ' + users.length
  $('#list').replaceChildren(...users.map(u => {
    const btn = node('button','')
    const info = node('div','')
    info.append(node('strong',u.global_name || u.username),node('small',' @'+u.username))
    if (u.bio) info.append(node('p',u.bio))
    btn.append(avatar(u),info,node('span','Edit'))
    btn.onclick = () => edit(u)
    return btn
  }))
}

function activity() {
  if ($('#directory').hidden) return
  const entries = latest.filter(e => e.type === 'MESSAGE_CREATE' || e.type === 'INTERACTION_CREATE')
  $('#activity div').replaceChildren(...entries.slice(0,6).map(e => {
    const u = e.data.author || e.data.member.user
    const entry = node('section','')
    entry.append(avatar(u),node('strong',u.global_name||u.username),node('small',new Date(e.time).toLocaleTimeString()),
      node('p',e.data.content || e.data.data?.custom_id || 'Rich message'))
    return entry
  }))
  if (!entries.length) $('#activity div').textContent = 'Messages and button clicks will appear here.'
}

const vars = {
  '--bg':['bg-4','background-primary','background-base-lowest'],
  '--card':['bg-3','background-secondary','background-surface-high'],
  '--hover':['bg-2','background-modifier-hover'],
  '--text':['text-1','header-primary','text-normal'],
  '--soft':['text-4','text-muted'],
  '--accent':['accent-1','text-link'],
  '--brand':['accent-3','brand-experiment','brand-500'],
  '--line':['bg-1','border-subtle']
}

function palette(css) {
  const declarations = new Map()
  for (const [,name,value] of css.replace(/\/\*[\s\S]*?\*\//g,'').matchAll(/--([\w-]+)\s*:\s*([^;{}]{1,160})[;}]/g))
    declarations.set(name,value.trim())
  const result = {}
  for (const [property,names] of Object.entries(vars)) {
    let value = declarations.get(names.find(key => declarations.has(key)))
    for (let i=0; i<5 && value; i++) {
      const ref = /^var\(\s*--([\w-]+)\s*\)$/.exec(value)
      if (!ref) break
      value = declarations.get(ref[1])
    }
    if (value && /^(?:#[0-9a-f]{3,8}|[a-z]+|(?:rgba?|hsla?|oklch|oklab|lab|lch)\([\d.%,+ /-]+\))$/i.test(value)
        && CSS.supports('color',value)) result[property] = value
  }
  const font = (declarations.get('font') || declarations.get('font-primary') || '').replace(/['"]/g,'')
  if (/^[\w -]{1,64}$/.test(font)) result['--face'] = '"' + font + '", monospace'
  if (!Object.keys(result).length) throw Error('No compatible theme variables found.')
  return result
}

function themeSource(input) {
  const url = new URL(input)
  if (url.protocol !== 'https:' || url.username || url.password) throw Error('Enter an HTTPS URL without credentials.')
  if (/^https:\/\/(github.com\/refact0r\/system24\/?|refact0r.github.io\/system24\/build\/system24.css)$/.test(url.href))
    return 'https://raw.githubusercontent.com/refact0r/system24/main/theme/system24.theme.css'
  return url.href.replace(/^https:\/\/github\.com\/([^/]+\/[^/]+)\/blob\//,'https://raw.githubusercontent.com/$1/')
}

async function loadPalette(input) {
  const res = await fetch(themeSource(input), {credentials:'omit',referrerPolicy:'no-referrer',redirect:'error',signal:AbortSignal.timeout(9000)})
  if (!res.ok) throw Error('Theme request failed ('+res.status+').')
  const reader = res.body.getReader(), decoder = new TextDecoder()
  let css = '', size = 0
  while (true) {
    const {done,value} = await reader.read()
    if (done) break
    size += value.length
    if (size > 524288) {
      await reader.cancel()
      throw Error('Theme exceeds 512 KiB.')
    }
    css += decoder.decode(value,{stream:true})
  }
  return palette(css + decoder.decode())
}

function initAppearance() {
  $('#toggle').onclick = () => $('#panel').classList.toggle('open')
  for (const [link,tab] of [['inspectLink','eventsTab'],['scenarioLink','scenarioTab']]) {
    $('#'+link).onclick = () => { $('#panel').classList.add('open'); $('#'+tab).click() }
  }
  $('#find').oninput = filterChat
  $('#home').onclick = () => {
    $('#directory').hidden = false
    $('#panel').classList.remove('open')
    directory()
    activity()
    $('#query').focus()
  }
  $('#backChat').onclick = $('#guild').onclick = () => { $('#directory').hidden = true }
  document.addEventListener('keydown', e => {
    if (e.key === 'Escape' && !$('dialog[open]')) {
      $('#panel').classList.remove('open')
      $('#directory').hidden = true
    }
  })
  $('#query').oninput = directory
  $('#create').onclick = () => edit()
  for (const id of ['people','all']) $('#'+id).onclick = () => {
    $('#all').ariaPressed = String(id === 'all')
    $('#people').ariaPressed = String(id === 'people')
    directory()
  }
  $('#gear').onclick = () => $('#appearance').showModal()
  $('#done').onclick = () => $('#appearance').close()
  const state = $('#themeState'), field = $('#themeUrl'), key = 'mockcord.palette.v1'
  function apply(values) {
    for (const k of [...Object.keys(vars),'--face']) document.documentElement.style.setProperty(k,values[k] || '')
    state.textContent = Object.keys(values).length ? 'Applied '+Object.keys(values).length+' theme variables.' : 'Default theme'
  }
  try {
    const saved = JSON.parse(localStorage.getItem(key))
    if (saved) { field.value = saved.url; apply(saved.values) }
  } catch { state.textContent = 'Could not restore theme.' }
  $('#resetTheme').onclick = () => {
    apply({})
    field.value = ''
    try { localStorage.removeItem(key) } catch { state.textContent = 'Reset for this tab only.' }
  }
  $('#system').onclick = () => { field.value = 'https://github.com/refact0r/system24'; $('#apply').click() }
  $('#apply').onclick = async () => {
    const url = field.value.trim()
    const controls = [field,$('#system'),$('#apply'),$('#resetTheme')]
    controls.forEach(el => el.disabled = true)
    state.textContent = 'Loading theme…'
    try {
      const values = await loadPalette(url)
      apply(values)
      try { localStorage.setItem(key,JSON.stringify({url,values})) }
      catch { state.textContent = 'Applied for this tab only.' }
    } catch (e) { state.textContent = e instanceof TypeError ? 'Check the HTTPS address and CORS access.' : e.message }
    finally { controls.forEach(el => el.disabled = false) }
  }
}

function discordText(target, text, users, roles, depth=0) {
  if(depth>5){target.append(text);return}
  const tokens=/(```[\s\S]*?```|`[^`\n]+`|\*\*[^*]+\*\*|~~[^~]+~~|__[^_]+__|\*[^*]+\*|\|\|[^|]+\|\||<a?:\w+:\d+>|<@[!&]?\d+>|<#\d+>|<t:\d{1,11}(?::[tTdDfFR])?>|\[[^\]\n]+\]\(https?:\/\/[^\s)]+\)|^(?:#{1,3} |>>>? |>|-# |[-*] |\d+\. )[^\n]*)/gm
  for(const part of text.split(tokens)){
    if(!part)continue
    let el
    const block=part.match(/^(#{1,3} |>>>? |>|-# |[-*] |\d+\. )(.*)$/)
    if(part.startsWith('```')&&part.endsWith('```'))el=node('pre',part.slice(3,-3).replace(/^\w*\n/,''))
    else if(block){
      const marker=block[1]
      el=node(marker.startsWith('#')?'h'+(marker.length-1):marker.startsWith('>')?'blockquote':marker==='-# '?'small':'span',/^[*-] /.test(marker)?'• ':/^\d/.test(marker)?marker:'')
      discordText(el,block[2],users,roles,depth+1)
    }else if(/^<a?:\w+:\d+>$/.test(part)){
      const [,name,id]=part.slice(1,-1).split(':')
      el=assetImage(id,name,'smallEmoji')
    }else if(/^<[@#][!&]?\d+>$/.test(part)){
      const id=part.match(/\d+/)[0], user=users.find(u=>u.id===id)
      el=node('mark',part[1]==='#'?'#'+(document.querySelector('[data-channel="'+id+'"]')?.textContent.trim()||id):'@'+(part[2]==='&'?roles.find(r=>r.id===id)?.name||id:user?.global_name||user?.username||id))
    }else if(/^<t:\d{1,11}(:[tTdDfFR])?>$/.test(part)){
      const date=new Date(Number(part.split(':')[1].replace('>',''))*1000)
      el=node('time',date.toLocaleString())
    }else if(/^\[[^\]]+\]\(https?:\/\/[^\s)]+\)$/.test(part)){
      el=node('a',part.slice(1,part.indexOf(']')))
      el.href=part.slice(part.indexOf('](')+2,-1);el.target='_blank';el.rel='noopener noreferrer'
    }else{
      const pair=['**','~~','__','||','`','*'].find(x=>part.length>2*x.length&&part.startsWith(x)&&part.endsWith(x))
      if(!pair){target.append(part);continue}
      el=node(({'**':'strong','~~':'s','__':'u','||':'button','`':'code','*':'em'})[pair],'')
      const inner=part.slice(pair.length,-pair.length)
      if(pair==='`')el.textContent=inner
      else discordText(el,inner,users,roles,depth+1)
      if(pair==='||'){el.className='spoiler';el.onclick=()=>el.classList.toggle('shown')}
    }
    target.append(el)
  }
}
