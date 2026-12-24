const adapt=require('./adapt')
const {Scout,laneCall}=require('./tactics')
const {Analyst,RoleTracker,timings,mainIssue}=require('./analysis')
const spotsDB=require('./assets/wards.json')
const camps=require('./assets/camps.json'), db=require('./assets/items.json')
const heroes=Object.fromEntries(Object.values(require('./assets/heroes.json')).map(h=>[h.name,h]))
const roles=['Керри','Мид','Офлейн','Поддержка','Полная поддержка']
const plans=['power_treads maelstrom manta black_king_bar butterfly','power_treads cyclone black_king_bar ultimate_scepter shivas_guard','phase_boots blink blade_mail black_king_bar shivas_guard','arcane_boots force_staff glimmer_cape blink lotus_orb','arcane_boots glimmer_cape force_staff guardian_greaves lotus_orb']
const builds={slark:'power_treads diffusal_blade ultimate_scepter black_king_bar skadi',juggernaut:'phase_boots bfury manta basher butterfly',antimage:'power_treads bfury manta skadi butterfly',phantom_assassin:'power_treads bfury desolator black_king_bar basher',drow_ranger:'power_treads dragon_lance manta hurricane_pike butterfly',axe:'phase_boots blade_mail blink black_king_bar heart',pudge:'phase_boots blink ultimate_scepter black_king_bar shivas_guard'}
const team=x=>({radiant:2,dire:3,2:2,3:3})[String(x).toLowerCase()]
const itemKey=x=>String(x||'').replace(/^item_/,'').replace(/_(agi|int|str|active)$/,'')
const dist=(a,b)=>Math.hypot(a.x-b.x,a.y-b.y)
function cost(k,bag){
 const i=bag.indexOf(k)
 if(i>=0){bag.splice(i,1);return 0}
 const d=db[k]
 return Math.max(0,d.cost-(d.components||[]).reduce((s,c)=>db[c]?.cost?s+db[c].cost-cost(c,bag):s,0))
}
function route(me,visible,used,t,lvl){
 let at=me, path=[]
 let choices=camps.filter(c=>c.team===me.team&&(!used.has(c.id)||used.get(c.id)<Math.floor(t/60))&&(lvl>=11||c.type!==3)&&!visible.some(v=>v.team!==me.team&&dist(v,c)<1900))
 for(let i=0;i<3&&choices.length;i++){
   choices.sort((a,b)=>dist(at,a)-dist(at,b))
   at=choices.shift();path.push(at)
 }
 return path
}
function rank({role,pool,ally,enemy}){
 const all=Object.values(heroes),tags=ids=>ids.flatMap(k=>heroes[k]?.roles||[])
 const wish=[['Carry'],['Nuker','Escape'],['Durable','Initiator'],['Support','Disabler'],['Support']][role].slice()
 const enemyTags=tags(enemy),allyTags=tags(ally)
 if(enemyTags.includes('Escape'))wish.push('Disabler')
 if(!allyTags.includes('Initiator'))wish.push('Initiator')
 if(!allyTags.includes('Durable'))wish.push('Durable')
 return all.filter(h=>(!pool.length||pool.includes(h.name))&&![...ally,...enemy].includes(h.name)).map(h=>{
  const fit=wish.filter(tag=>h.roles.includes(tag)),reasons=[]
  let score=wish.reduce((s,k,i)=>s+(h.roles.includes(k)?i===0?4:1:0),0)
  if(enemyTags.includes('Escape')&&h.roles.includes('Disabler')){score+=2;reasons.push('контроль против мобильных героев')}
  if(!allyTags.includes('Initiator')&&h.roles.includes('Initiator'))reasons.push('инициация для команды')
  if(!allyTags.includes('Durable')&&h.roles.includes('Durable'))reasons.push('герой передней линии')
  if(!reasons.length)reasons.push(fit.length?'соответствует выбранной роли':'запасной вариант')
  return {key:h.name,fit,score,reasons}
 }).sort((a,b)=>b.score-a.score||a.key.localeCompare(b.key)).slice(0,8)
}
class Match{
 constructor(){this.allies=new Set;this.scout=new Scout;this.analyst=new Analyst;this.tracker=new RoleTracker;this.seen=new Map;this.used=new Map;this.owned=new Set;this.events=[];this.started=Date.now();this.at=new Map}
 tick(d,o,meta,vision){
  const {hero:h,player:p,map:m}=d,t=m.clock_time,side=team(p.team_name),key=h.name
  if(!Object.hasOwn(heroes,key)||!side||!Number.isFinite(t))return
  const id=m.name+'-'+m.matchid+'-'+key
  if(this.id!==id||t<this.time-5)Object.assign(this,new Match,{id,time:t,prev:null,lane:null,aegis:null,last:null})
  const guess=m.name==='dota'&&m.matchid!=='demo'?this.tracker.update(h,p,t,side,heroes[key].roles):null
  const recent=this.prev,role=o.autoRole&&guess?guess.role:o.role,goal=o.goal||[60,55,45,15,10][role],training=/demo|tutorial/i.test(m.name)
  const me={x:h.xpos,y:h.ypos,team:side,key},visible=[],wards=[],hp=h.health_percent,mp=h.mana_percent
  const mapOk=d.minimap&&typeof d.minimap==='object'
  for(const v of Object.values(d.minimap||{})){
   if(!v||!Number.isFinite(v.xpos)||!Number.isFinite(v.ypos))continue
   const n=v.name||v.unitname,u={key:n,x:v.xpos,y:v.ypos,team:team(v.team)}
   if(!u.team||v.visible===false)continue
   if(Object.hasOwn(heroes,n)&&u.team!==side&&(v.alive===false||v.image==='minimap_hero_dead'||v.respawn_seconds>0)){
     const prior=this.seen.get(n);this.seen.set(n,{...(prior||u),t:prior?.t??t,dead:true,until:v.respawn_seconds>0?t+v.respawn_seconds:null});continue
   }
   if(Object.hasOwn(heroes,n)&&(n!==key||u.team!==side)&&v.image!=='minimap_herocircle_self'&&v.image!=='minimap_hero_dead'){
    if(Number.isInteger(v.level)&&v.level>=1&&v.level<=30)u.level=v.level
    visible.push(u)
    if(u.team!==side)this.seen.set(n,{...u,t})
   }else if(/ward_(observer|sentry)|observer_ward|sentry_ward/.test(v.unitname||n))wards.push({...u,sentry:/sentry/.test(v.unitname||n)})
  }
  if(!mapOk)this.seen.clear()
  const missing=[]
  for(const [k,v] of this.seen){
   if((v.until&&t>=v.until)||(!v.until&&t-v.t>45))this.seen.delete(k)
   else if(v.t<t||v.dead)missing.push({...v,age:v.until?Math.ceil(v.until-t):t-v.t})
  }
  const foes=visible.filter(v=>v.team!==side),near=foes.filter(x=>dist(x,me)<1800)
  if(foes.length)this.at.set('lastEnemy',t)
  const normal=(m.name==='dota'||m.name==='start')&&!training
  if(normal)for(const c of camps)if(dist(me,c)<380)this.used.set(c.id,Math.floor(t/60))
  const path=normal&&Number.isFinite(me.x)&&Number.isFinite(me.y)&&h.alive&&t>=50?route(me,visible,this.used,t,h.level):[]
  const spots=normal?spotsDB.filter(v=>v.team===side&&!wards.some(w=>w.team===side&&dist(w,v)<1250)&&!foes.some(f=>dist(f,v)<1700)).sort((a,b)=>dist(me,a)-dist(me,b)).slice(0,2):[]
  const gank=normal&&role>0&&hp>=60&&mp>=30&&h.alive?foes.find(v=>Math.abs(v.x+v.y)<1500&&dist(v,me)<4600&&dist(v,me)>1100&&visible.some(u=>u.team===side&&dist(u,v)<1400)&&!foes.some(other=>other!==v&&dist(v,other)<1500)):null
  const bag=Object.values(d.items||{}).map(v=>itemKey(v.name)).filter(k=>db[k])
  bag.forEach(k=>this.owned.add(k))
  if(bag.includes('aegis'))this.aegis??=t
  else this.aegis=null
  const base=(o.build||builds[key.slice(14)]||plans[role]).split(' ').filter(k=>db[k]?.cost)
  const scout=this.scout.read({me,h,visible,missing,t,d})
  for(const u of visible)if(u.team===side)this.allies.add(u.key)
  for(const k of d.allyPicks||[])if(heroes[k])this.allies.add(k)
  const {plan,...response}=adapt({key,role,base,scout,owned:this.owned,bag,manual:!!o.build,t,meta,allies:[...this.allies]})
  const next=plan.find(k=>!this.owned.has(k)),left=next?Math.max(0,cost(next,bag.slice())-p.gold):0
  const buy=next?{key:next,name:db[next].dname,left,eta:p.gpm&&left?t+Math.ceil(60*left/p.gpm):null}:null
  const ult=Object.values(d.abilities||{}).find(v=>v.ultimate&&!v.passive&&v.ability_active!==false)
  const spells=Object.values(d.abilities||{}).filter(x=>x.level>0&&!x.passive&&x.name!=='generic_hidden').map(x=>({name:x.name.replace(key.slice(14)+'_','').replaceAll('_',' '),cd:Math.ceil(x.cooldown),ready:x.can_cast}))
  const log=(kind,text)=>{this.events.unshift({t,kind,text});this.events.length=Math.min(250,this.events.length)}
  if(recent&&p.deaths>recent.deaths)log('Смерть','Проверь позицию до драки. В момент смерти рядом видно врагов: '+near.length)
  for(const k of plan)if(bag.includes(k)&&!this.at.has('bought:'+k)){
   this.at.set('bought:'+k,t);log('Покупка',db[k].dname+' в инвентаре')
  }
  if(recent&&p.kills>recent.kills)log('Бой','Убийства: '+p.kills+'. Проверь, какую цель можно забрать.')
  if(recent&&p.assists>recent.assists)log('Бой','Участие в драке. Помощи: '+p.assists)
  if(!this.lane&&t>=600&&t<=610){this.lane={lh:p.last_hits,dn:p.denies,deaths:p.deaths,goal};log('Линия',p.last_hits+' / '+goal+' добиваний, '+p.denies+' денаев, смертей: '+p.deaths)}
  if(!recent||Math.floor(t/60)>Math.floor(this.time/60))log('Темп',p.last_hits+' добиваний  ·  '+p.gpm+' GPM  ·  '+p.kills+' / '+p.deaths+' / '+p.assists)
  const list=[],add=(kind,text,urgent=false)=>list.push({kind,text,urgent})
  if(!h.alive)add('Возрождение','Пока ждёшь, проверь линии и доступность телепорта.',true)
  else if(hp<=30)add('Опасность','Отойди под защиту союзников и восстанови здоровье.',true)
  else if(near.length>=2&&hp<65)add('Драка','Рядом несколько врагов. Отступи к команде.',true)
  else if(near.length&&hp<65&&Object.entries(d.items||{}).some(([k,v])=>/^slot[0-5]$/.test(k)&&v.name==='item_black_king_bar'&&v.can_cast))add('Драка','БКБ готов. Оцени угрозу контроля.',true)
  if(missing.some(x=>!x.dead&&x.age>=3&&x.age<12&&dist(x,me)<3500))add('Враг пропал','Враг рядом исчез из обзора. Не выходи на открытую линию в одиночку.',true)
  if(this.aegis!=null&&t-this.aegis>=270&&t-this.aegis<300)add('Аегис','Проверь остаток времени Аегиса перед заходом.',true)
  if(normal&&t>0&&t%60>=48&&t%60<=53&&camps.some(c=>dist(c,me)<1000))add('Стак','Если лагерь жив, подготовь отвод для стака.',true)
  if(ult&&[6,12,18].includes(h.level)&&ult.level<h.level/6)add('Способности','Проверь, можно ли улучшить ультимейт.')
  const tier=[10,15,20,25].indexOf(h.level)
  if(tier>=0&&h['talent_'+(tier*2+1)]===false&&!h['talent_'+(tier*2+2)])add('Таланты','Открой дерево талантов и выбери усиление под текущие драки.')
  if(gank)add('Мид','На миде видна цель рядом с союзником. Проверь возможность ганга.')
  if(spots.length&&bag.some(k=>k==='ward_observer'||k==='ward_dispenser'))add('Обзор','Выбери точку обзора на карте и дождись прикрытия.')
  if(mp<18)add('Мана','Восстанови ману до следующей драки.')
  if(t>1800&&h.buyback_cost>p.gold&&!h.buyback_cooldown)add('Выкуп','Оставь золото на выкуп перед следующей дракой.')
  else if(buy&&!left)add('Сборка','На следующий предмет хватает золота. Проверь магазин.')
  if(t<600)add('Линия',role<3?'Удерживай волну у своей башни и добивай дальнего крипа.':'Не забирай фарм у кора. Проверь возможность отвода.')
  if(path.length&&role<3)add('Фарм','Подбери ближайшую безопасную волну и сместись в свой лес.')
  if(role>=3)add('Обзор','Поставь обзор на входе в лес со стороны ближайшей линии.')
  if(t>=600&&this.lane?.lh<goal&&role<3)add('Экономика','Добиваний меньше цели. Зачищай лес между волнами.')
  add('Позиция',role<3?'Держись в радиусе помощи команды и следи за картой.':'Играй рядом с союзником, который может начать драку.')

  const screen=vision?.read({id:this.started,me,visible,t,hp,mapOk,paused:m.paused})
  const laneTip=laneCall({me,h,visible,missing,t,d,role,goal,frames:this.analyst.frames,screen})
  if(laneTip&&screen){
   const cast=screen.spell?' · возможно '+screen.spell:screen.spent?' · расход маны':''
   laneTip.why='Враг ≈ '+screen.hp+'% HP'+cast+' · '+laneTip.why
  }
  if(o.safety!==false&&scout.alert)list.unshift(scout.alert)
  else if(laneTip&&!list[0].urgent)list.unshift(laneTip)
  const advice=list[0]
  if(advice.text!==this.last&&t-(this.at.get(advice.text)??-500)>45){log(advice.kind,advice.text);this.at.set(advice.text,t)}
  this.prev={...p};this.last=advice.text;this.time=t
  const win=['radiant','dire'].includes(m.win_team)?m.win_team===p.team_name:null
  const times=timings(plan,bag,this.analyst,t,p.gpm,p.gold,db,cost,this.owned)
  const trained=Object.values(d.abilities||{}).filter(a=>a.ability_active!==false&&a.name).map(a=>({key:a.name,level:a.level}))
  const talentTaken=[1,3,5,7].map(n=>!!(h['talent_'+n]||h['talent_'+(n+1)]))
  const result={response,scout,times,trained,talentTaken,guess,position:role,mapName:m.name,t,win,training,normal,paused:!!m.paused,id:this.started,hero:heroes[key].localized_name,me,visible,missing,wards,spots,gank,path,mapOk:!!mapOk,hp,mp,level:h.level,role:roles[role],goal,lh:p.last_hits,dn:p.denies,gpm:p.gpm,gold:p.gold,kda:[p.kills,p.deaths,p.assists],plan,buy,spells,advice,list,lane:this.lane,events:this.events}
  this.analyst.tick(result);result.issues=this.analyst.issues;result.mainIssue=mainIssue(result.issues);return result
 }
}
function demo(t){
 const hero='npc_dota_hero_juggernaut',xpos=1200+Math.round(Math.sin(t/10)*350),ypos=-3880
 return {map:{clock_time:t,matchid:'demo',name:'dota'},player:{team_name:'radiant',last_hits:51+Math.floor((t-600)/7),denies:7,kills:3,deaths:1,assists:4,gold:1380,gpm:479},hero:{name:hero,level:10,xpos,ypos,alive:true,health_percent:76,mana_percent:52},items:{slot0:{name:'item_phase_boots'}},minimap:{fallen:{name:'npc_dota_hero_centaur',xpos:-3600,ypos:2750,team:3,respawn_seconds:30-t%30},self:{name:hero,xpos,ypos,team:2},a:{name:'npc_dota_hero_axe',xpos:-1200,ypos:1100,team:3},...(t%25<4?{b:{name:'npc_dota_hero_pudge',xpos:2500,ypos:-400,team:3}}:{}),w:{unitname:'npc_dota_observer_wards',xpos:1900,ypos:-2000,team:2}}}
}
module.exports={Match,rank,demo,route,cost,roles,heroes,plans}

