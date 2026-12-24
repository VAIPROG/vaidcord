// Local media stays on the selected MockCord server.
const faces=Array.from('😀😃😄😁😆😅🤣😂😉😊😍🥰😘😋😜🤪🤔🤗🤭🤫🤨😐😶🙄😏😣😥😮🤐😯😪😴😌🤓😎🥳🤯🤠😈👻💀🐱🐶🦊🐰🐼🐸🤖👽👍👎👏🙏👋🙌🤝👌✌💪👀💜💚💙💔✨🔥💯🎉🎮🚀🌙⭐🍕🍓☕🎧✅❌')
let expressionTab='emojis',reactTarget=null,shelfVersion=0
function iconButton(icon,title,action){
  const button=node('button','')
  button.type='button'
  button.title=title
  button.setAttribute('aria-label',title)
  button.innerHTML='<svg aria-hidden="true"><use href="#ph-'+icon+'"/></svg>'
  button.onclick=async()=>{
    try{await action(button)}
    catch(e){$('#warning').textContent=e.message}
  }
  return button
}
function assetImage(id,name,kind){
  const img=node('img','')
  img.src='/mock-media/'+encodeURIComponent(id)
  img.className=kind
  img.alt=img.title=name
  return img
}
async function vote(m,emoji){
  await request('reaction',{user_id:actor,channel_id:m.channel_id,message_id:m.id,emoji})
  await refresh()
}
function attachMedia(row,m){
  row.dataset.mid=m.id
  const content=row.lastChild
  for(const item of m.sticker_items||[])content.append(assetImage(item.id,item.name,'stickerImage'))
  if(m.reactions?.length){
    const votes=node('div','');votes.className='votes'
    for(const {emoji,count} of m.reactions){
      const key=emoji.id?emoji.name+':'+emoji.id:emoji.name
      const button=node('button','')
      button.append(emoji.id?assetImage(emoji.id,emoji.name,'smallEmoji'):emoji.name,' '+count)
      button.title='Toggle '+emoji.name
      button.onclick=()=>vote(m,key).catch(e=>$('#warning').textContent=e.message)
      votes.append(button)
    }
    content.append(votes)
  }
  const bar=node('div','');bar.className='messageTools'
  const add=(name,label,fn,extended=false)=>{
    const b=iconButton(name,label,fn)
    if(extended)b.className='extended'
    bar.append(b)
    return b
  }
  const path='/api/v10/channels/'+m.channel_id+'/messages/'
  async function change(suffix,method,body){
    const res=await fetch(path+suffix,{method,headers:{'content-type':'application/json','X-Mock-User':actor},body:JSON.stringify(body)})
    if(!res.ok)throw Error('Message action failed ('+res.status+')')
    await refresh()
  }
  const link=location.origin+'/#'+[m.guild_id,m.channel_id,m.id].join('/')
  const copy=add('id','Copy message ID',async button=>{
    await navigator.clipboard.writeText(m.id)
    button.title='Message ID copied'
    setTimeout(()=>{button.title='Copy message ID'},1500)
  },true)
  copy.innerHTML='<b class="idIcon" aria-hidden="true">ID</b>'
  add('link','Copy message link',()=>navigator.clipboard.writeText(link),true)
  add('bookmark','Bookmark',b=>{
    const key='bookmark:'+actor+':'+m.id
    if(localStorage.getItem(key))localStorage.removeItem(key)
    else localStorage.setItem(key,link)
    b.ariaPressed=String(!!localStorage.getItem(key))
  },true).ariaPressed=String(!!localStorage.getItem('bookmark:'+actor+':'+m.id))
  add('push-pin',m.pinned?'Unpin':'Pin',()=>change('pins/'+m.id,m.pinned?'DELETE':'PUT'),true)
  add('arrow-bend-up-left','Reply',()=>selectReply(m),true)
  add('smiley','Add reaction',()=>showShelf('emojis',m))
  if(m.author.id===actor)add('pencil-simple','Edit',()=>{
    const content=prompt('Edit message',m.content)
    if(content?.trim())return change(m.id,'PATCH',{content})
  })
  add('arrow-bend-up-right','Forward',()=>{
    const input=$('form input')
    input.value='> '+m.content.replaceAll('\n','\n> ')
    input.focus()
  })
  add('dots-three','More',()=>bar.classList.toggle('expanded')).className='compact'
  add('trash','Delete',()=>{if(confirm('Delete this message?'))return change(m.id,'DELETE')},true).classList.add('danger')
  bar.onmouseleave=()=>bar.classList.remove('expanded')
  row.append(bar)
}
async function showShelf(kind,target=null){
  reactTarget=target
  expressionTab=kind
  const picker=$('#picker')
  const rect=$('form').getBoundingClientRect()
  picker.style.right=Math.max(8,innerWidth-rect.right)+'px'
  picker.style.bottom=innerHeight-rect.top+6+'px'
  if(!picker.matches(':popover-open'))picker.showPopover()
  for(const tab of picker.querySelectorAll('[data-kind]')){
    tab.hidden=!!target&&tab.dataset.kind!=='emojis'
    tab.ariaPressed=String(tab.dataset.kind===kind)
  }
  const query=$('#assetQuery')
  query.placeholder='Search '+(kind==='gif'?'GIFs':kind)
  query.value=''
  query.focus()
  const stickers=kind!=='emojis',collection=stickers?'stickers':'emojis'
  const version=++shelfVersion
  const shelf=$('#assets')
  shelf.replaceChildren()
  $('#uploadAsset').textContent=stickers?(kind==='gif'?'Add GIF':'Add Sticker'):'Add Emoji'
  $('#assetNote').textContent=target?'React to '+target.author.username:'Choose an expression'
  $('#assetRail').replaceChildren()
  const section=(title,items,icon)=>{
    const header=node('h3',title)
    const grid=node('div','')
    grid.className=stickers?'stickerGrid':'emojiGrid'
    const jump=iconButton(icon,title,()=>header.scrollIntoView({block:'nearest'}))
    $('#assetRail').append(jump)
    shelf.append(header,grid)
    if(!items.length)grid.append(node('small','Upload an image to use it here.'))
    for(const item of items){
      const button=node('button','')
      const label=item.name
      button.title=label
      button.dataset.key=label.toLowerCase()
      button.append(item.id?assetImage(item.id,label,'previewAsset'):item.char)
      button.onmouseenter=()=>$('#assetNote').textContent=item.id?label+' · '+$('#guildName').textContent:label
      button.onclick=async()=>{
        try{
          if(reactTarget)await vote(reactTarget,item.id?label+':'+item.id:item.char)
          else if(stickers){
            if(!url)throw Error('Select a text channel first.')
            await request('messages',{channel_id:url.split('/')[4],user_id:actor,sticker_ids:[item.id]})
            await refresh()
          }else{
            const input=$('form input')
            input.setRangeText(item.id?'<'+(item.animated?'a':'')+':'+label+':'+item.id+'>':item.char,input.selectionStart,input.selectionEnd,'end')
          }
          picker.hidePopover()
          $('form input').focus()
        }catch(e){$('#assetNote').textContent=e.message}
      }
      grid.append(button)
    }
  }
  try{
    const items=await roleRequest('/'+collection)
    if(version!==shelfVersion)return
    section($('#guildName').textContent.split(' · ')[0],items.filter(i=>kind!=='gif'||i.format_type===4),'house')
    if(!stickers){
      const basic=[['👍','thumbsup'],['❤️','heart'],['🎉','party'],['👏','clap'],['😂','joy'],['🔥','fire'],['💜','purple heart'],['✅','check']]
      section('Reactions',basic.map(([char,name])=>({char,name})),'bookmark')
      section('Emoji',faces.filter(c=>!basic.some(([v])=>v===c)).map(char=>({char,name:char})),'smiley')
    }
  }catch(e){$('#assetNote').textContent=e.message}
}
function initMedia(){
  const trigger=$('#emoji'),normal=trigger.innerHTML
  trigger.onmouseenter=()=>{trigger.textContent=faces[Math.floor(Math.random()*faces.length)]}
  trigger.onmouseleave=()=>{trigger.innerHTML=normal}
  for(const [id,kind] of [['emoji','emojis'],['stickers','stickers'],['gifs','gif']])$('#'+id).onclick=()=>showShelf(kind)
  for(const tab of document.querySelectorAll('#picker [data-kind]'))tab.onclick=()=>showShelf(tab.dataset.kind,reactTarget)
  $('#closePicker').onclick=()=>$('#picker').hidePopover()
  $('#assetQuery').oninput=e=>{
    const query=e.target.value.toLowerCase().replaceAll(':','')
    for(const b of document.querySelectorAll('#assets [data-key]'))b.hidden=!b.dataset.key.includes(query)
  }
  const dialog=$('#uploadDialog'),file=$('#assetFile'),name=$('#assetName')
  $('#uploadAsset').onclick=()=>{
    file.accept=expressionTab==='gif'?'image/gif':expressionTab==='emojis'?'image/png,image/gif,image/webp,image/jpeg':'image/png,image/gif'
    name.value=file.value=''
    dialog.querySelector('h2').textContent=$('#uploadAsset').textContent
    dialog.querySelector('p').textContent=''
    dialog.showModal()
  }
  file.onchange=()=>{if(!name.value)name.value=file.files[0]?.name.replace(/\.[^.]+$/,'').replace(/[^a-zA-Z0-9_]/g,'_').slice(0,32)||''}
  $('#cancelAsset').onclick=()=>dialog.close()
  $('#saveAsset').onclick=async()=>{
    const error=dialog.querySelector('p'),asset=file.files[0],kind=expressionTab
    const limit=kind==='emojis'?256:512
    if(!asset||asset.size>limit*1024||!file.accept.split(',').includes(asset.type)){error.textContent='Select a supported image up to '+limit+' KiB.';return}
    if(name.value.trim().length<2||(kind==='emojis'&&!/^\w{2,32}$/.test(name.value))){error.textContent='Use 2–32 characters. Emoji names accept letters, numbers and underscores.';return}
    $('#saveAsset').disabled=true
    try{
      const image=await new Promise((resolve,reject)=>{const r=new FileReader();r.onload=()=>resolve(r.result);r.onerror=reject;r.readAsDataURL(asset)})
      await roleRequest(kind==='emojis'?'/emojis':'/stickers','POST',{name:name.value.trim(),image})
      dialog.close();await showShelf(kind,reactTarget)
    }catch{error.textContent='Check the image and choose a unique name.'}
    finally{$('#saveAsset').disabled=false}
  }
  addEventListener('keydown',e=>{if(e.key==='Shift')document.body.classList.add('shift')})
  addEventListener('keyup',e=>{if(e.key==='Shift')document.body.classList.remove('shift')})
  addEventListener('blur',()=>document.body.classList.remove('shift'))
}

async function followMessageLink(){
  const match=location.hash.match(/^#(\d+)\/(\d+)\/(\d+)$/)
  if(!match)return
  const [,guild,channel,id]=match
  try{
    $('#directory').hidden=true
    if(guild!==guildId)await switchGuild(guild)
    await syncChannels(channel)
    await refresh()
    const row=document.querySelector('article[data-mid="'+id+'"]')
    if(!row)throw Error('This message is no longer available.')
    row.scrollIntoView({block:'center'})
    row.animate([{backgroundColor:'#5865f266'},{backgroundColor:'transparent'}],1000)
  }catch(e){$('#warning').textContent=e.message}
}
addEventListener('hashchange',followMessageLink)
addEventListener('load',followMessageLink)
