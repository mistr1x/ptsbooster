const {app,BrowserWindow,ipcMain,globalShortcut,screen}=require('electron')
const fs=require('fs'),path=require('path'),http=require('http'),{fork,spawn}=require('child_process')
const {Match,heroes,roles,plans,demo,rank}=require('./engine'),items=require('./assets/items.json'),{ask}=require('./brain'),focus=require('./focus')
const verify=process.argv.includes('--verify'),log=(...a)=>{if(verify)fs.appendFileSync('verify.log',a.join(' ')+'\n')}
const picks=require('./draft')
const metaSource=require('./meta')
let editing=false,meta=null,metaKey='',metaLoading=false
const askMeta=key=>{
 if(metaKey===key)return
 metaKey=key;meta=metaSource.cached(key);metaLoading=true
 metaSource.loadMeta(key).then(x=>{if(metaKey===key)meta=x}).catch(()=>{if(!meta)notify('Статистика героя пока недоступна')}).finally(()=>{if(metaKey===key){metaLoading=false;publish()}})
}
let draft=null,draftTime=0
const root=__dirname, file=f=>path.join(root,f),test=process.argv.includes('--preview')
if(!test&&!app.requestSingleInstanceLock()){app.quit();return}
app.setName('Tempo Studio')
const saveDir=app.getPath('userData'),pref=path.join(saveDir,'settings.json'),rec=path.join(saveDir,'records.json')
fs.mkdirSync(saveDir,{recursive:true})
function read(f,fallback){try{return JSON.parse(fs.readFileSync(f))}catch{return fallback}}
function save(f,data){try{fs.writeFileSync(f+'.tmp',JSON.stringify(data));fs.renameSync(f+'.tmp',f)}catch{notify('Ошибка записи '+f)}}
const ranks=['Свои игры','Рекрут','Страж','Рыцарь','Герой','Легенда','Властелин','Божество','Титан']
let rankTable=read(file('assets/ranks.json'),{r:{}})
let prefs={vision:true,barWidth:0,performance:true,safety:true,forecast:true,showDeaths:true,mapLabels:true,ghostAlpha:100,routeAlpha:87,wardAlpha:95,forecastAlpha:85,rank:ranks[0],choices:{},autoRole:true,layout:{},showGuide:true,showStats:true,suggest:true,ganks:true,compact:false,alpha:96,top:13,scale:100,role:0,voice:'Аниме',volume:48,overlay:true,ai:true,route:true,missing:true,wards:true,side:'Слева',size:26,x:0,y:0,goal:0,build:'',pool:[],...read(pref,{})}
const history=read(rec,[]),icons=fs.readdirSync(file('assets/icons')).map(x=>x.split('.')[0])
if(prefs.size===24&&prefs.x===0&&prefs.y===0&&!Object.hasOwn(read(pref,{}),'compact'))prefs.size=26
const speechTimes=new Map()
const clips=new Map()
let audioKey=''
function cacheAudio(a){
 if(a.id!==voiceId)return
 if(clips.size>=20)clips.delete(clips.keys().next().value)
 if(a.data.length<900000)clips.set(audioKey,a)
 send(win,'audio',a)
}
let win,hud,tts,state,packet,lastTime=0,mode='wait',match=new Match(),sample=new Match(),demoStart,ai,aiTime=0,thinking=false,asking=false,voiceId=0,said='',spoke=0,lastSave=0,error='',seq=0
function send(w,k,p){if(w&&!w.isDestroyed())w.webContents.send(k,p)}
function notify(s){log(s);send(win,'notice',s)}
function say(text,force=false){
 if(prefs.voice==='Выкл.'&&!force)return
 audioKey=JSON.stringify([prefs.voice,text]);if(clips.has(audioKey)){voiceId++;send(win,'audio',clips.get(audioKey));return}
 if(!tts){
  tts=fork(file('voice.js'),[],{silent:true,windowsHide:true,execPath:file('runtime/node.exe')})
  tts.on('message',cacheAudio)
  tts.on('exit',()=>{tts=null;if(!app.isQuitting)notify('Ошибка голоса Piper')})
  tts.on('error',()=>notify('Не удалось запустить голос'))
 }
 tts.send({text,id:++voiceId,voice:prefs.voice})
}
function record(){
 if(mode!=='live'||!state||state.training)return
 const i=history.findIndex(x=>x.id===state.id)
 if(i>=0)history.splice(i,1)
 history.unshift(state);history.length=Math.min(100,history.length)
 save(rec,history);lastSave=Date.now()
}
let lastDashboard=0,lastPaint=0,lastAlert=null
function publish(tick=false){
 const picked=prefs.ai&&!state?.advice.urgent&&!state?.advice.lane&&state?.list.find(v=>v.text===ai?.text)
 const advice=picked?{...picked,ai:true}:state?.advice
 const data={editing,meta,metaLoading,s:state,mode,prefs,advice,error,thinking,draft:mode==='wait'?draft:null}
 const now=Date.now()
 if(test||!state||win.isFocused()||!prefs.performance||(!hud.isVisible()&&!win.isMinimized()&&now-lastDashboard>=2500)||!lastDashboard){
  send(win,'update',data);lastDashboard=now
 }
 if(test||editing||hud.isVisible()){
  if(tick&&prefs.performance&&!editing&&now-lastPaint<420&&lastAlert===advice?.text)return
  lastPaint=now;lastAlert=advice?.text
  const lean=state&&{...state,mainIssue:undefined,events:undefined,issues:undefined,trained:state.trained,visible:[],scout:{end:state.scout?.end,risk:state.scout?.risk}}
  send(hud,'update',{...data,s:lean})
 }
}
function update(d,which){
 const now=Date.now()
 if(which==='live'&&!match.id&&process.argv.includes('--resume')&&history[0]){
   const prev=history[0],t=d.map.clock_time
   if(prev.win==null&&prev.me.key===d.hero.name&&prev.mapName===d.map.name&&t>=prev.t&&t-prev.t<45&&now-fs.statSync(rec).mtimeMs<45000){
    match.id=d.map.name+'-'+d.map.matchid+'-'+d.hero.name
    match.started=prev.id;match.events=prev.events;match.time=prev.t;match.lane=prev.lane
    match.analyst.issues=prev.issues||[];match.analyst.lane=!!prev.lane
    for(const k of prev.scout?.roster||[])match.scout.roster.add(k)
    for(const v of prev.times||[])if(v.actual!=null){match.owned.add(v.key);match.analyst.buyTimes[v.key]=v.actual;match.at.set('bought:'+v.key,v.actual)}
    log('resumed',prev.t)
   }
 }
 const s=(which==='live'?match:sample).tick(d,prefs,meta,which==='live'&&prefs.vision?vision:null)
 if(!s)return
 if(state?.id!==s.id){speechTimes.clear();record();ai=null;aiTime=0;said='';lastSave=0;seq++}
 const same=history.filter(g=>g.id!==s.id&&g.role===s.role&&g.lane).slice(0,10)
 s.source=same.length?'свои линии · '+same.length:'цель по роли'
 s.benchmark=same.length?Object.fromEntries(['lh','dn','deaths'].map(k=>[k,Math.round(same.reduce((v,g)=>v+g.lane[k],0)/same.length*10)/10])):{lh:s.goal,dn:[7,8,6,3,3][s.position],deaths:1}
 if(prefs.rank!==ranks[0]){
  if(!state||s.t%60===0&&s.t!==state.t)rankTable=read(file('assets/ranks.json'),rankTable)
  const v=rankTable.r[ranks.indexOf(prefs.rank)+'-'+s.position]
  if(v?.n>=5){
    s.source=prefs.rank+' · OpenDota, n='+v.n
    s.benchmark=Object.fromEntries(['lh','dn','deaths'].map(k=>[k,Math.round(v[k]/v.n*10)/10]))
  }else s.source+=' · мало данных ранга'
 }
 const finished=s.win!=null&&state?.win==null
 mode=which;state=s;askMeta(s.me.key)
 if(finished&&mode==='live'&&!s.training){record();send(win,'ended',s.id)}
 if(mode==='live'&&!s.training&&(s.win!==history[0]?.win||now-lastSave>15000))record()
 if(!test&&prefs.ai&&(!prefs.performance||which!=='live')&&!asking&&!thinking&&!s.paused&&!s.advice.urgent&&!s.advice.lane&&s.list.length>1&&now-aiTime>75000){
   thinking=true;aiTime=now;const id=seq
   ask(s).then(x=>{if(seq===id){ai=x;log('AI',ai.text)}}).catch(e=>notify(e.message)).finally(()=>{thinking=false;publish()})
 }
 const choice=prefs.ai&&!s.advice.urgent&&!s.advice.lane&&s.list.find(v=>v.text===ai?.text)||s.advice
 const fast=choice===s.scout.alert||choice.lane&&choice.urgent
 const marked=choice.marked
 if(!test&&!s.paused&&(choice.text!==said||choice.urgent)&&now-(speechTimes.get(choice.text)||0)>(marked?4000:fast?13000:choice.lane?22000:45000)&&now-spoke>(marked?300:fast?1200:choice.urgent?4500:choice.lane?7500:20000)){
  said=choice.text;spoke=now;speechTimes.set(said,now);say(said)
 }
 publish(true)
}
function reset(){
 record();if(state&&!state.training&&mode==='live')send(win,'ended',state.id);seq++;mode='wait';state=null;ai=null;packet=null;match=new Match;publish()
}
function listen(){
 const server=http.createServer(async(req,res)=>{
  if(req.method!=='POST'||req.url!=='/gsi'||req.headers.origin||+req.headers['content-length']>2e6){res.writeHead(400);return res.end()}
  try{
   let raw='';req.setEncoding('utf8')
   for await(const b of req){raw+=b;if(raw.length>2e6)throw Error()}
   const d=JSON.parse(raw)
   if(d.provider?.appid&&+d.provider.appid!==570)throw Error()
   if(d.map?.game_state?.endsWith('HERO_SELECTION')){
     if(mode==='live')reset()
     draft=picks(d,prefs);draftTime=Date.now();publish()
   }else if(d.hero?.name&&d.map&&d.player&&Object.hasOwn(heroes,d.hero.name)){
     if(draft){d.enemyPicks=draft.enemy;d.allyPicks=draft.ally}
     draft=null
     lastTime=Date.now();packet=d
     if(mode!=='demo')update(d,'live')
   }else if(mode==='live'&&(!d.hero?.name||d.map?.game_state?.endsWith('DISCONNECT')))reset()
   res.writeHead(200);res.end()
  }catch{res.writeHead(400);res.end()}
 })
 server.on('error',()=>{error='Порт 39172 занят. Закрой предыдущую версию Tempo.';publish()})
 server.listen(39172,'127.0.0.1')
}
function settings(o){
 for(const [k,v] of Object.entries(o)){
  if(!Object.hasOwn(prefs,k)||typeof v!==typeof prefs[k])continue
  if(k==='build'&&v&&v.split(' ').some(x=>!Object.hasOwn(items,x)||!items[x].cost))return notify('Неизвестный предмет')
  if(k==='role'&&!roles[v])continue
  prefs[k]=v
 }
 if(!prefs.vision)vision.stop()
 if(!prefs.ai||prefs.performance||Object.hasOwn(o,'role')){ai=null;seq++;aiTime=0}
 if(prefs.voice==='Выкл.')voiceId++
 if(!test)save(pref,prefs)
 if(packet&&mode==='live')update(packet,'live')
 else publish()
}
function editLayout(){
 vision.clear();editing=!editing
 if(editing){
  const rect=focus(),b=rect?screen.screenToDipRect(null,rect):screen.getPrimaryDisplay().bounds
  hud.setBounds(b);hud.setIgnoreMouseEvents(false);hud.setFocusable(true);hud.setAlwaysOnTop(true,'screen-saver');hud.show();hud.focus()
 }else{
  hud.setIgnoreMouseEvents(true);hud.setFocusable(false);hud.hide()
 }
 publish()
}
const vision=new (require('./vision').Vision)(notify)
function present(){
 if(editing)return
 if(!hud||hud.isDestroyed())return
 let rect=prefs.overlay&&(state||draft)&&focus()
 if(rect&&mode==='live'&&Date.now()-lastTime<1500)vision.poll(state,prefs)
 else vision.clear()
 if(!rect||rect.width<400){if(hud.isVisible())hud.hide();return}
 const b=screen.screenToDipRect(null,rect),prev=hud.getBounds()
 if(Object.keys(b).some(k=>Math.abs(b[k]-prev[k])>1))hud.setBounds(b)
 if(!hud.isVisible()){log('HUD bounds',JSON.stringify(b));hud.setAlwaysOnTop(true,'screen-saver');hud.showInactive();publish()}
}
ipcMain.handle('init',()=>({book:require('./assets/knowledge.json'),prefs,ranks,heroes,roles,plans,icons,items:Object.fromEntries(Object.entries(items).filter(([,v])=>v.cost&&v.dname).map(([k,v])=>[k,v.dname]))}))
ipcMain.handle('history',()=>history)
ipcMain.handle('rank',(_,v)=>rank(v))
ipcMain.handle('ask',async(_,q,id)=>{
 const s=id?history.find(v=>v.id===id):state
 if(!s)return 'Открой матч или включи демо.'
 if(asking)return 'Подожди завершения текущего ответа.'
 asking=true
 try{return await ask(s,q||'Как улучшить игру?')}catch(e){return e.message}finally{asking=false}
})
ipcMain.on('prefs',(_,v)=>settings(v))
ipcMain.on('action',(_,k)=>{
 if(k==='edit')editLayout()
 if(k==='demo'){
  if(mode==='demo'){mode='wait';state=null;if(packet&&Date.now()-lastTime<15000)update(packet,'live');else reset()}
  else{record();sample=new Match;demoStart=Date.now();update(demo(600),'demo')}
 }
 if(k==='voice')say(prefs.voice==='Аниме'?'Привет! Я Аки, твой тренер. Давай выиграем эту линию вместе!':'Проверка голоса. Удачи в игре!',true)
 if(k==='start')spawn('C:/Program Files (x86)/Steam/steam.exe',['-applaunch','570','-gamestateintegration'],{detached:true,stdio:'ignore'}).on('error',()=>notify('Не найден Steam')).unref()
})
app.on('second-instance',()=>{win?.restore();win?.focus()})
app.whenReady().then(async()=>{
 if(!test&&prefs.performance){try{const os=require('os');os.setPriority(0,os.constants.priority.PRIORITY_BELOW_NORMAL)}catch{}}
 const webPreferences={preload:file('preload.js'),contextIsolation:true,sandbox:true,nodeIntegration:false,backgroundThrottling:!test}
 win=new BrowserWindow({width:1250,height:850,minWidth:1000,minHeight:710,backgroundColor:'#101116',autoHideMenuBar:true,show:!test&&!verify&&!process.argv.includes('--quiet'),webPreferences})
 hud=new BrowserWindow({width:1600,height:900,frame:false,transparent:true,focusable:false,skipTaskbar:true,resizable:false,hasShadow:false,show:false,webPreferences})
 hud.setIgnoreMouseEvents(true)
 for(const w of [win,hud]){
  w.webContents.setWindowOpenHandler(()=>({action:'deny'}));w.webContents.on('will-navigate',e=>e.preventDefault())
  w.webContents.on('console-message',d=>{if(verify)log(d.message,d.lineNumber);if(test)fs.appendFileSync(file('trace.log'),d.message+' '+d.lineNumber+'\n')})
 }
 win.on('focus',()=>{if(hud)publish()})
 win.on('restore',()=>{lastDashboard=0;publish()})
 win.on('closed',()=>app.quit())
 await Promise.all([win.loadFile(file('index.html')),hud.loadFile(file('hud.html'))])
 if(test){
  const wait=ms=>new Promise(r=>setTimeout(r,ms))
  const lane=demo(176)
  lane.minimap={b:{...lane.minimap.b,xpos:lane.hero.xpos+550,ypos:lane.hero.ypos}}
  update(lane,'demo')
  await wait(750)
  fs.writeFileSync(file('lane-preview.png'),(await hud.webContents.capturePage()).toPNG())
  sample=new Match()
  update(demo(600),'demo');update(demo(608),'demo')
  await wait(1800)
  for(const [w,n] of [[win,'desktop'],[hud,'overlay']])fs.writeFileSync(file(n+'.png'),(await w.webContents.capturePage()).toPNG())
  for(const name of ['stats','guide','analysis','draft','tasks','build','setup','chat']){
   await win.webContents.executeJavaScript("page('"+name+"')")
   await wait(300)
   if(['stats','guide','analysis'].includes(name))fs.writeFileSync(file(name+'.png'),(await win.webContents.capturePage()).toPNG())
   const status=await win.webContents.executeJavaScript("JSON.stringify([document.getElementById('"+name+"').innerText.length,document.querySelector('main').scrollWidth, document.querySelector('main').clientWidth])")
   fs.appendFileSync(file('trace.log'),name+status+'\n')
  }
  editing=true;publish()
  await wait(600)
  fs.writeFileSync(file('editor.png'),(await hud.webContents.capturePage()).toPNG())
  app.quit()
  return
 }
 listen();publish();if(verify||process.argv.includes('--quiet'))win.showInactive()
 if(verify){
 let count=0
 const audit=setInterval(async()=>{
  log(mode,state?.hero,state?.t,'visible',state?.visible.length,'lost',state?.missing.length,'hud',hud.isVisible())
  if(hud.isVisible()&&state?.missing.length>0&&!fs.existsSync(file('newhud.png')))fs.writeFileSync(file('newhud.png'),(await hud.webContents.capturePage()).toPNG())
  if(++count>60)clearInterval(audit)
 },2000)
 }
 globalShortcut.register('Alt+Shift+E',editLayout)
 globalShortcut.register('Alt+Shift+T',()=>settings({overlay:!prefs.overlay}))
 globalShortcut.register('Alt+Shift+V',()=>settings({voice:prefs.voice==='Выкл.'?'Аниме':'Выкл.'}))
 setInterval(present,300)
 setInterval(()=>{
  if(draft&&Date.now()-draftTime>12000){draft=null;publish()}
  if(mode==='demo')update(demo(600+Math.floor((Date.now()-demoStart)/1000)),'demo')
  else if(mode==='live'&&Date.now()-lastTime>15000)reset()
 },1000)
})
app.on('before-quit',()=>{app.isQuitting=true;vision.stop();record();tts?.kill();globalShortcut.unregisterAll()})


