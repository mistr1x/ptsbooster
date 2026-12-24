const paths=['M2 5h20v13H2zM8 22h8M12 18v4M5 12h3l2-4 4 7 2-3h3','M9 3H3v7h6zM21 3h-7v7h7zM3 15h6v6H3zM14 15h7v6h-7z','M4 20V10m8 10V4m8 16v-7','M12 2l3 7 7 3-7 3-3 7-3-7-7-3 7-3z','M3 7l9-5 9 5-9 5zM3 12l9 5 9-5M3 17l9 5 9-5','M3 6h5m5 0h8M3 18h10m5 0h3M8 3h5v6H8zM13 15h5v6h-5z']
paths.splice(4,0,'M3 12l6 6L21 5')
paths.splice(4,0,'M12 2l9 5-9 5-9-5zM5 10v6l7 5 7-5v-6')
paths.splice(4,0,'M3 19h18M5 16v-6m7 6V3m7 13v-4')
const nav=[...document.querySelectorAll('nav button')]
let chatId=null,slot=0,groups=[[],[],[]],setup={},audio,source,toastId
function page(name){
 for(const b of nav){
  const show=b.dataset.page===name
  $(b.dataset.page).hidden=!show;b.classList.toggle('sel',show)
  if(show)txt('title',b.textContent)
 }
 document.querySelector('main').scrollTop=0
 if(name==='stats')statistics();if(name==='guide')showGuide(data);if(name==='analysis')review();if(name==='tasks')tasks()
 if(name==='build')build()
 if(name==='draft')draft()
}
nav.forEach((b,i)=>{
 b.innerHTML='<svg stroke="currentColor" fill="none" stroke-linejoin="round" stroke-linecap="round" stroke-width="1.8" viewBox="0 0 24 24"><path d="'+paths[i]+'"/></svg>'+b.textContent
 b.onclick=()=>{chatId=null;txt('context','Текущий матч');page(b.dataset.page)}
})
function notice(s){txt('toast',s);$('toast').hidden=false;clearTimeout(toastId);toastId=setTimeout(()=>$('toast').hidden=true,3600)}
tempo.on('notice',notice)
tempo.on('audio',async a=>{
 if(!data)return
 audio??=new AudioContext();await audio.resume();source?.stop()
 const samples=new Float32Array(Uint8Array.from(atob(a.data),x=>x.charCodeAt(0)).buffer)
 const buffer=audio.createBuffer(1,samples.length,a.rate);buffer.copyToChannel(samples,0)
 const gain=audio.createGain();gain.gain.value=data.prefs.volume/100
 source=audio.createBufferSource();source.buffer=buffer
 source.playbackRate.value=data.prefs.voice==='Аниме'?1.22:1
 source.connect(gain);gain.connect(audio.destination);source.start();console.log('Audio playing',audio.state,buffer.duration,source.playbackRate.value)
})
function control(parent,k,l,range){
 const el=document.createElement('label'),input=document.createElement(Array.isArray(range)?'select':'input'),span=document.createElement('span')
 el.append(span,input);$(parent).append(el)
 if(Array.isArray(range))input.innerHTML=range.map(x=>'<option>'+x+'</option>').join('')
 else if(range){input.type='range';[input.min,input.max,input.step]=range.split(' ')}
 else input.type='checkbox'
 const paint=v=>{span.textContent=l+(range&&typeof range==='string'?'  ·  '+v:'');if(input.type==='checkbox')input.checked=v;else input.value=v}
 input.oninput=()=>{const v=input.type==='checkbox'?input.checked:input.type==='range'?+input.value:input.value;paint(v);tempo.prefs({[k]:v})}
 setup[k]=paint;paint(db.prefs[k])
}
ready.then(()=>{
 $('role').innerHTML=db.roles.map((x,i)=>'<option value="'+i+'">'+(i+1)+' · '+x+'</option>').join('')
 $('role').value=db.prefs.role
 groups[0]=db.prefs.pool
 control('speech','voice','Голос',['Аниме','Ирина','Денис','Руслан','Выкл.'])
 control('speech','volume','Громкость','0 100 1')
 control('speech','rank','Ранг для линии',db.ranks)
 control('speech','autoRole','Автооценка роли')
 control('switches','showGuide','Подсказки прокачки')
 control('switches','showStats','Нейтралы и чары')
 control('speech','performance','Режим FPS · без фоновой Qwen')
 control('speech','ai','Автовыбор совета ИИ')
 control('speech','goal','Цель добиваний к 10:00 (0 = авто)','0 100 1')
 control('switches','overlay','Показывать в игре')
 control('switches','vision','Зрение на линии · эксперимент')
 control('switches','barWidth','Ширина полоски HP · пиксели','0 300 1')
 control('switches','route','Маршрут фарма')
 control('switches','safety','Предупреждения об опасности')
 control('layers','forecast','Направление движения')
 control('layers','showDeaths','Погибшие герои')
 control('layers','mapLabels','Список пропавших')
 control('layers','ghostAlpha','Враги, %','0 100 1')
 control('layers','routeAlpha','Маршрут, %','0 100 1')
 control('layers','wardAlpha','Обзор, %','0 100 1')
 control('layers','forecastAlpha','Путь, %','0 100 1')
 control('switches','missing','Последние позиции врагов')
 control('switches','wards','Замеченные варды')
 control('switches','suggest','Подсказки обзора ◇')
 control('switches','ganks','Цель на миде ⚔')
 control('adjust','compact','Компактный совет')
 control('adjust','scale','Масштаб панели, %','70 135 5')
 control('adjust','alpha','Непрозрачность, %','45 100 5')
 control('adjust','top','Положение сверху, %','5 70 1')
 control('adjust','side','Сторона',['Слева','Справа'])
 control('adjust','size','Размер, %','15 35 0.25')
 control('adjust','x','Отступ сбоку','-45 100 1')
 control('adjust','y','Отступ снизу','-45 100 1')
})
$('role').onchange=()=>{tempo.prefs({role:+$('role').value,autoRole:false});if(!$('draft').hidden)draft();if(!$('tasks').hidden)tasks()}
for(const k of ['start','demo','testVoice','speak'])$(k).onclick=()=>tempo.action(['testVoice','speak'].includes(k)?'voice':k)
$('overlay').onclick=()=>tempo.prefs({overlay:!data.prefs.overlay})
const metrics=list=>'<div class="nums">'+list.map(([name,v])=>'<div><span>'+name+'</span>'+escapeHTML(v)+'</div>').join('')+'</div>'
const events=list=>list.map(x=>'<div class="event"><time>'+clock(x.t)+'</time><span>'+escapeHTML(x.text)+'</span></div>').join('')
function draw(){
 const {s,prefs:o,mode,advice,error,thinking,draft:selection}=data
 if(window.lastMode!==mode){window.lastMode=mode;if(!$('stats').hidden)statistics();if(!$('analysis').hidden)review()}
 if(selection&&JSON.stringify(groups.slice(1))!==JSON.stringify([selection.ally,selection.enemy])){
  groups[1]=selection.ally;groups[2]=selection.enemy
  if(!$('draft').hidden)draft()
 }
 for(const [k,f] of Object.entries(setup))if(!document.activeElement?.matches('input[type=range]'))f(o[k])
 if(o.voice==='Выкл.'&&window.lastVoice!=='Выкл.'&&source){source.stop();source=null}window.lastVoice=o.voice
 $('role').value=s?.position??o.role
 $('role').title=o.autoRole?(s?.guess?'Оценка: '+s.guess.lane+' · '+s.guess.farm+' добиваний/мин':'Оценка после первой минуты линии'):'Выбрано вручную'
 document.querySelector('.mini b').textContent=o.voice==='Аниме'?'Аки':o.voice==='Выкл.'?'Голос':o.voice
 txt('voiceInfo',o.voice+' · '+o.volume+'%')
 txt('status',error||(selection?'GSI · Драфт':mode==='demo'?'Демонстрация':s?s.training?'GSI · Тренировка':'GSI · В игре':'Ждём Dota 2'))
 txt('demo',mode==='demo'?'Выйти из демо':'Демо')
 txt('overlay',o.overlay?'Оверлей вкл.':'Оверлей выкл.');$('overlay').classList.toggle('on',o.overlay)
 let key=s?.me.key||'npc_dota_hero_juggernaut'
 let art=key.endsWith('_juggernaut')?'assets/jug.png':key.endsWith('_slark')?'assets/slark.png':avatar(key)
 $('art').style.backgroundImage='url('+art+')'
 html('hero',s?'<small>'+clock(s.t)+' &nbsp; / &nbsp; '+s.role.toUpperCase()+(s.guess&&o.autoRole?' · ОЦЕНКА':'')+(s.paused?' · ПАУЗА':'')+'</small><h1>'+escapeHTML(s.hero)+'<b>ур. '+s.level+'</b></h1>'+metrics([['У / С / П',s.kda.join(' / ')],['Крипы',s.lh+' / '+s.dn],['Золото',s.gold],['GPM',s.gpm],['HP',s.hp+'%'],['Мана',s.mp+'%']]):'<small>TEMPO &nbsp; / &nbsp; DOTA 2</small><h1>Готов к игре</h1>Запусти матч или попробуй демо.<p>Данные и голос обрабатываются на этом компьютере.</p>')
 txt('tip',selection?'Драфт: '+selection.options.map(x=>db.heroes[x.key].localized_name).join(', '):advice?.text||'Подсказки появятся после выбора героя.')
 txt('source',advice?.kind.toUpperCase()||'ТРЕНЕР')
 txt('brain',o.ai?thinking?'Qwen думает…':advice?.ai?'Выбор Qwen':'Быстрый совет':'По правилам')
 drawScout(s);txt('detail',advice?.why|| (s?s.spells.map(v=>v.name+' '+(v.cd?v.cd+'с':v.ready?'✓':'–')).join('   ·   '):'Alt + Shift + T  ·  Показать или скрыть оверлей'))
 const plan=s?.plan||(o.build||db.plans[o.role]).split(' '),i=plan.indexOf(s?.buy?.key)
 html('purchase','<div class="line"><h3>'+escapeHTML(s?s.buy?.name||'План выполнен':'План покупок')+'</h3><span class="grow"></span><span class="coin">'+(s?.buy?(s.buy.left?'ещё '+s.buy.left+' ◈':'Хватает золота')+(s.buy.eta?' · ≈ '+clock(s.buy.eta):''):'')+'</span></div><div class="items">'+plan.map((k,j)=>'<div class="timed">'+item(k,j===i?'next':j<i?'done':'')+timeLabel(s?.times?.[j])+'</div>').join('')+'</div>')
 txt('lane',s?'Цель к 10:00 · '+(s.lane?.lh??s.lh)+' / '+s.goal:'')
 html('events',s?events(s.events):'<p>Здесь появятся отметки времени и события.</p>')
 const counterText=(s?.response?.choices||[]).map(v=>'<p><b>'+escapeHTML(db.items[v.key])+'</b> · '+escapeHTML(v.why.join(', '))+'</p>').join('')
 html('counterList',counterText||'<p>Ждём информацию о соперниках.</p>')
 if(!$('build').hidden&&$('order').dataset.plan!==plan.join(' ')&&!o.build)build()
 txt('counterWhy',s?.response?.why?.[s.buy?.key]||'')
 radar(s,o,false)
 const g=guidance(data)
 html('hints','<small>ПРОКАЧКА</small><p>'+escapeHTML(g.skill)+' · '+escapeHTML(g.talent)+'</p><button id="toGuide">Сравнить варианты →</button>')
 $('toGuide').onclick=()=>page('guide')
 if(!$('guide').hidden)showGuide(data)
 txt('timer',s?.normal&&o.route?'Спавн ≈ '+(60-s.t%60)+' с':'')
 if(!$('tasks').hidden)progress();txt('legend',s&&!s.mapOk?'Нет данных миникарты':s&&!s.normal?'Метки GSI. Лес обычной карты отключён.':s?.mapName==='start'?'Карта start · расположение лагерей оценено по стандартной карте.':s?'Цифры — лагеря. Красный таймер — давность отметки врага. ◇ — совет по обзору. O / S — замеченные варды.':'Карта подключится вместе с GSI.')
}
tempo.on('update',async v=>{await ready;data=v;draw()})
function button(parent,s,f,c=''){
 const e=document.createElement('button');e.textContent=s;e.onclick=f;e.className=c;$(parent).append(e);return e
}
function portrait(parent,k,f){
 const el=button(parent,'',f,'portrait');el.style.backgroundImage='url('+avatar(k)+')'
 el.innerHTML='<span>'+escapeHTML(db.heroes[k].localized_name)+'</span>'
 return el
}
async function draft(){
 for(const id of ['groups','chosen','gallery','picks'])$(id).replaceChildren()
 ;['Мой пул','Союзники','Враги'].forEach((v,i)=>button('groups',v+' · '+groups[i].length,()=>{slot=i;draft()},i===slot?'active':''))
 const toggle=k=>{
  const g=groups[slot],i=g.indexOf(k)
  if(i>=0)g.splice(i,1)
  else if(!slot||g.length<5)g.push(k)
  if(!slot)tempo.prefs({pool:g})
  draft()
 }
 groups[slot].forEach(k=>portrait('chosen',k,()=>toggle(k)))
 for(const [k,h] of Object.entries(db.heroes))if(!groups[slot].includes(k)&&(!slot||!groups[3-slot].includes(k))&&h.localized_name.toLowerCase().includes($('filter').value.toLowerCase()))portrait('gallery',k,()=>toggle(k))
 const result=await tempo.rank({pool:groups[0],ally:groups[1],enemy:groups[2],role:+$('role').value})
 $('picks').replaceChildren()
 result.forEach(({key,reasons})=>{portrait('picks',key,()=>notice(reasons.join(' · '))).title=reasons.join(' · ')})
}
$('filter').oninput=draft
function build(){
 const o=data.prefs,keys=o.build?o.build.split(' '):data.s?.plan||db.plans[o.role].split(' ')
 const set=list=>{o.build=list.join(' ');tempo.prefs({build:o.build});build()}
 $('order').dataset.plan=keys.join(' ');$('order').replaceChildren();$('library').replaceChildren()
 keys.forEach((k,i)=>button('order',db.items[k]+' ×',()=>set(keys.filter((_,j)=>j!==i))))
 for(const [k,n] of Object.entries(db.items))if(!keys.includes(k)&&n.toLowerCase().includes($('itemFilter').value.toLowerCase()))button('library',n,()=>keys.length<9?set([...keys,k]):notice('До 9 предметов'))
}
$('auto').onclick=()=>{tempo.prefs({build:''});setTimeout(build,250)}
$('itemFilter').oninput=build
async function review(){
 const games=await tempo.history();if(data.s&&!games.some(x=>x.id===data.s.id))games.unshift(data.s);const done=games.filter(g=>g.win!=null),wins=done.filter(g=>g.win).length
 html('summary',metrics([['Записи',games.length],['Победы',wins],['Винрейт',done.length?Math.round(wins*100/done.length)+'%':'—'],['Цель линии',games.filter(g=>g.lane&&g.lane.lh>=g.lane.goal).length+' / '+games.filter(g=>g.lane).length]]))
 $('games').replaceChildren();$('report').replaceChildren()
 function open(g){
  renderIssues(g)
  $('report').innerHTML='<h3>'+escapeHTML(g.hero)+' · '+clock(g.t)+'</h3><p>'+g.role+' · '+g.kda.join(' / ')+'</p>'
  button('report','Разобрать с ИИ',()=>{chatId=g.id===data.s?.id?null:g.id;page('chat');txt('context',g.hero+' · '+clock(g.t));$('dialog').replaceChildren();$('question').value='Что улучшить в следующей игре?';$('ask').requestSubmit()})
  $('report').insertAdjacentHTML('beforeend',events(g.events))
 }
 for(const g of games)button('games',new Date(g.id).toLocaleDateString()+' · '+g.hero+' · '+(g.win==null?'Запись':g.win?'Победа':'Поражение'),()=>open(g),'game')
 if(!games.length)txt('mistakes','Для разбора дождись первого матча или включи демо.');if(games.length)open(games[0]);else txt('games','Обычные матчи появятся здесь. Демо и тренировки не сохраняются.')
}
$('ask').onsubmit=async e=>{
 e.preventDefault();const q=$('question').value.trim()||'Как мне улучшить фарм?'
 const line=document.createElement('p'),a=document.createElement('p');line.textContent=q;line.style.color='#ff947d';a.textContent='Думаю…'
 $('dialog').append(line,a);$('question').value='';$('ask').querySelector('button').disabled=true
 a.textContent=await tempo.ask(q,chatId);$('ask').querySelector('button').disabled=false
 $('dialog').scrollTop=$('dialog').scrollHeight
}

function progress(){
 const s=data.s,o=data.prefs,r=s?.position??o.role,goal=o.goal||[60,55,45,15,10][r],lane=s?.lane||(s?.t<=600?{lh:s.lh,dn:s.dn,deaths:s.kda[1]}:null)
 html('laneBox',s?.lane?laneCard(s.lane,s.benchmark,s.source):'');txt('taskTitle',db.roles[r]+' · '+(s?clock(s.t):'План тренировки'))
 const rows=[['Добивания',lane?.lh,goal],['Денаи',lane?.dn,[7,8,6,3,3][r]],['Не больше одной смерти',lane?.deaths,1]]
 html('progress',rows.map(([name,value,target],i)=>'<div class="line"><b>'+name+'</b><span class="grow"></span>'+(value??'—')+' / '+target+'</div><div class="quest"><div style="width:'+(value==null?0:i===2?(value<=target?100:0):Math.min(100,value/target*100))+'%"></div></div>').join('')+'<p>'+(s?.lane?'Результат на 10-й минуте.':'Для итогов нужен снимок линии на 10-й минуте.')+'</p>')
}
async function tasks(){
 progress()
 const role=db.roles[+$('role').value],games=(await tempo.history()).filter(g=>g.role===role&&g.lane).slice(0,10)
 const avg=k=>(games.reduce((t,g)=>t+g.lane[k],0)/games.length).toFixed(1)
 html('personal','<h3>Личные средние · '+role+'</h3>'+(games.length?metrics([['Матчи',games.length],['Добивания',avg('lh')],['Денаи',avg('dn')],['Смерти',avg('deaths')]]):'<p>Здесь появятся средние показатели по последним десяти записанным линиям за эту роль.</p>'))
}

$('edit').onclick=()=>tempo.action('edit')
tempo.on('ended',()=>page('analysis'))

let scoutSelection=''
function drawScout(s){
 const info=s?.scout,rows=info?.lane||[]
 const key=scoutSelection||rows[0]?.key||info?.roster[0]
 const known=db.book[key]
 const vs=rows.map(x=>'<div class="event"><img width="24" src="'+marker(x.key)+'"><div><b>'+escapeHTML(x.name)+'</b><p>'+escapeHTML(x.edge)+' '+escapeHTML(x.rule)+'</p></div></div>').join('')
 const keys=[...new Set([...(info?.roster||[]),...Object.keys(db.book)])]
 const detail=known?known.abilities.map(a=>'<details><summary>'+escapeHTML(a.name)+' · мана '+(a.mana?.join('/')||'—')+' · КД '+(a.cd?.join('/')||'—')+'</summary><p>'+escapeHTML(a.desc||'')+'</p></details>').join(''):''
 const token=[s?.id,key,rows.map(r=>r.key).join(),info?.roster.join()].join('|')
 if($('matchup').dataset.token===token)return
 $('matchup').dataset.token=token
 html('matchup','<small>СОПЕРНИКИ НА ЛИНИИ</small>'+(vs||'<p>Пока нет наблюдений за соперником на линии.</p>')+'<select id="inspect"><option value="">Авто · по обзору</option>'+keys.map(k=>'<option value="'+k+'" '+(scoutSelection===k?'selected':'')+'>'+(info?.roster.includes(k)?'◆ ':'')+escapeHTML(db.heroes[k].localized_name)+'</option>').join('')+'</select>'+(known?'<p>'+escapeHTML(db.heroes[key].localized_name)+' · базовые значения, без предметов</p>'+detail:''))
 $('inspect').onchange=e=>{scoutSelection=e.target.value;drawScout(data.s)}
}
