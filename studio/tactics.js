const laneAction=require('koffi').load(require('node:path').join(__dirname,'native','target','release','tempo_lane.dll'))
 .func('const char *lane_action(int,int,int,int,int,int,int,int,bool,bool,bool,bool,bool,bool,bool,bool)')
const book=require('./assets/knowledge.json')
const heroes=Object.fromEntries(Object.values(require('./assets/heroes.json')).map(h=>[h.name,h]))
const dist=(a,b)=>Math.hypot(a.x-b.x,a.y-b.y)
const counter={
 pudge:'Держи крипа между собой и Пуджем. После промаха хука выходи на размен.',
 axe:'Не стой в своей пачке крипов. Вымани крик до сближения.',
 bristleback:'Не бей в спину. Прерывай размен до накопления игл.',
 slark:'Не затягивай размен под кражей ловкости. Подожди прыжок перед отходом.',
 monkey_king:'Разрывай дистанцию до четвёртого удара. Не отдавай заряды за крипа.',
 ursa:'Кайти Урсу, пока не спадут заряды. Не меняйся ударами в упор.',
 viper:'Не набирай стаки яда. Подтяни волну к башне через агр крипов.',
 huskar:'Не разменивай здоровье на копья. Добивай из-за крипов.',
 sniper:'Уводи волну из шрапнели. Для сближения дождись союзника.',
 invoker:'После торнадо смести позицию вбок. Не стой в зоне ЭМП.',
 lion:'Не выстраивайся с союзником под стан. Дави после прокаста.',
 lina:'Не стой на линии с дальним крипом. Меняй направление перед станом.',
 juggernaut:'Сохрани выход из вращения. Не подходи без пути отхода.',
 witch_doctor:'Разойдитесь с союзником, чтобы банка не прыгала между вами.',
 drow_ranger:'Используй деревья, чтобы сбить обзор и прервать замедление.',
 bloodseeker:'Под разрывом не беги. Сначала проверь эффект на герое.',
 necrolyte:'Не задерживайся на линии с малым здоровьем под угрозой косы.',
 nevermore:'Не отступай по прямой под серию койлов.',
 abaddon:'Не трать весь урон в щит. Переключись на другую цель.',
 phantom_assassin:'Оставь контроль на прыжок. Не оставайся без поддержки.',
 skywrath_mage:'Защищайся от магического урона. Выходи из зоны ультимейта.'
}
function matchup(mine,key){
 const a=heroes[mine],b=heroes[key],range=(book[mine]?.range??a.attack_range)-(book[key]?.range??b.attack_range)
 const speed=(book[mine]?.speed??a.move_speed)-(book[key]?.speed??b.move_speed)
 const spells=book[key]?.abilities||[]
 const danger=spells.find(x=>!x.passive&&/оглуш|обездвиж|притягива|безмолв/i.test(x.desc))||spells.find(x=>!x.passive&&x.mana?.[0]>0)
 const edge=range>=100?'Дальность атаки +'+range+'. Бей с края, пока враг добивает.':speed>=10?'Базовая скорость +'+speed+'. Дай удар и разорви дистанцию.':a.base_armor-b.base_armor>=2?'Выше базовая броня. Разменивайся ударами вне вражеской волны.':range<=-100?'Уступаешь по дальности. Перетяни крипов к себе через агр.':'Играй от своей волны. Размен начинай с перевесом по крипам.'
 const spell=danger?.name
 return {key,name:b.localized_name,edge,spell,rule:counter[key.slice(14)]||(spell?'Следи за '+spell+'. После применения проверь возможность размена.':'Не отдавай позицию у своей башни.')}
}
const openings={
 pudge:['meat_hook','Держись за крипом. Дождись хука.'],
 axe:['berserkers_call','Не подходи к пачке. Жди крика Акса.'],
 lion:['impale','Встань сбоку. Дождись шипов Лиона.'],
 lina:['light_strike_array','Двигайся поперёк линии. Жди стана Лины.'],
 crystal_maiden:['frostbite','Не сближайся до обморожения.'],
 juggernaut:['blade_fury','Держи дистанцию до конца вращения.'],
 witch_doctor:['paralyzing_cask','Отойди от союзника. Дождись банки.'],
 vengefulspirit:['magic_missile','Не выходи первым. Дождись стана Венги.'],
 slark:['pounce','Сохрани дистанцию до прыжка Сларка.'],
 mirana:['arrow','Стой за крипом до стрелы.'],
 earthshaker:['fissure','Не заходи в узкий проход до фиссуры.'],
 sven:['storm_bolt','Разойдитесь. Дождись стана Свена.']
}
const escapes=new Set(['slark_pounce','antimage_blink','queenofpain_blink','mirana_leap','juggernaut_blade_fury','phantom_lancer_doppelwalk','faceless_void_time_walk','weaver_shukuchi','morphling_waveform'])
function laneCall({me,h,visible,missing,t,d,role,goal,frames,screen}){
 if(t<0||t>=660||!h.alive||d.map.paused||!d.minimap||!Number.isFinite(me.x)||!Number.isFinite(me.y))return
 const close=visible.filter(v=>dist(v,me)<1650)
 const enemies=close.filter(v=>v.team!==me.team).sort((a,b)=>dist(a,me)-dist(b,me))
 const allies=close.filter(v=>v.team===me.team&&dist(v,me)<1250)
 const target=enemies[0],core=role<3,hp=h.health_percent
 const call=(action,text,why,urgent=false)=>({lane:true,kind:action+(target?' · '+heroes[target.key].localized_name:''),text,why,urgent})
 const farm=why=>call(core?'Фарм':'Прикрытие',core?'Добивай крипов. За героем не беги.':'Оставь крипов кору. Прикрой его сбоку.',why)
 const lost=missing.find(v=>!v.dead&&v.age<=10&&dist(v,me)<2300)
 if(!target)return lost?call('Туман','Не выходи за волну. Проверь деревья.',heroes[lost.key].localized_name+' пропал рядом'):undefined
 const gap=dist(me,target),key=target.key,name=key.slice(14)
 const reach=book[me.key]?.range??heroes[me.key].attack_range
 const theirReach=book[key]?.range??heroes[key].attack_range
 const hit=frames.findLast(f=>f.t<=t-2&&f.t>=t-4&&f.hp-hp>=12)
 const escape=Object.values(d.abilities||{}).find(a=>a.level>0&&escapes.has(a.name)&&a.can_cast===false)
 const opening=openings[name],spell=opening&&book[key]?.abilities.find(a=>a.key===name+'_'+opening[0])
 const old=frames.findLast(f=>f.t<=t-20&&f.t>=t-23)
 const spent=spell&&screen?.spell===spell.name&&screen.key===key&&name!=='juggernaut'
 const wait=spell&&gap<=Math.max(800,reach+200,name==='pudge'||name==='mirana'?1150:0)
 const behind=core&&old&&d.player.last_hits===old.lh&&old.kda[1]===d.player.deaths&&d.player.last_hits<goal*t/600
 const action=laneAction(hp,h.mana_percent??0,enemies.length,allies.length,Math.ceil(gap),reach,theirReach,
  screen?.hp??-1,!!hit,!!lost,!!(h.stunned||h.hexed||h.disarmed),!!(escape||h.silenced),!!spent,!!wait,!!behind,
  heroes[key].base_str<=20&&heroes[key].base_armor<=1)

 if(action==='retreat')return call('Отход','Разорви размен. Восстанови здоровье.',hit?'Потеряно '+(hit.hp-hp)+'% за '+(t-hit.t)+' с':'Осталось '+hp+'% здоровья',true)
 if(action==='numbers')return call('Отход','Отойди к башне. Дождись помощи.','Рядом '+(1+allies.length)+' против '+enemies.length,true)
 if(action==='fog')return call('Туман','Не преследуй. Держись за крипами.',heroes[lost.key].localized_name+' пропал рядом')
 if(action==='control')return call('Контроль','После контроля отойди к своим крипам.','Сейчас нельзя атаковать')
 if(action==='distance')return call('Дистанция',core?'Не лезь в размен. Добивай из укрытия.':'Не выходи вперёд. Прикрывай издалека.',escape?'Нет выхода · '+(book[me.key]?.abilities.find(a=>a.key===escape.name)?.name||escape.name):'Здоровье '+hp+'% · мана '+h.mana_percent+'%')
 if(action==='far')return farm('Враг далеко от тебя')
 if(action==='wait')return {...call('Жди',opening[1],spell.name),watch:{key,spell:spell.name}}
 if(action==='farm')return farm('Уже 20 с без добиваний')
 if(action==='low')return call('Размен','Ударь с места. Не гонись за ним.','Преимущество по доле здоровья')
 if(action==='aggro')return call('Дистанция',core?'Подтяни крипов агром. Не иди на размен.':'Играй из деревьев. Не открывайся первым.','У врага дальность выше на '+(theirReach-reach))
 if(action==='after_cast')return {...call('Размен','Если каст прошёл, дай удар и назад.','Не преследуй'),marked:true}
 if(action==='outside')return farm('Враг вне дальности атаки')
 if(['range','advantage','harass'].includes(action))
  return call('Размен','Дай одну тычку и вернись за крипов.',action==='range'?'Ты достаёшь с края базовой дальности':action==='advantage'?'Рядом численное преимущество':screen?'Есть запас здоровья':'Низкие стартовые сила и броня')
 return farm(matchup(me.key,key).rule)
}
class Scout{
 constructor(){this.track=[];this.roster=new Set;this.lane=new Map;this.last=null;this.warn=null}
 read({me,h,visible,missing,t,d,now=Date.now()/1000}){
  const foes=visible.filter(x=>x.team!==me.team),allies=visible.filter(x=>x.team===me.team)
  for(const k of (d.enemyPicks||[]))if(Object.hasOwn(heroes,k))this.roster.add(k)
  for(const x of foes){
   this.roster.add(x.key)
   if(t<720&&dist(x,me)<2350){
    const old=this.lane.get(x.key)
    this.lane.set(x.key,{last:t,count:(old?.count||0)+(old?.last===t?0:1)})
   }
  }
  const lane=[...this.lane].filter(([,v])=>t-v.last<65).sort((a,b)=>b[1].count-a[1].count).slice(0,2).map(([k])=>matchup(me.key,k))
  const result={lane,roster:[...this.roster],alert:null}
  if(!h.alive||d.map.paused||!Number.isFinite(me.x)||!Number.isFinite(me.y)){this.track=[];this.warn=null;return result}
  const prev=this.track.at(-1)
  if(prev&&(dist(me,prev)>850||now-prev.now>2))this.track=[]
  this.track=this.track.filter(v=>now-v.now<1.35)
  this.track.push({...me,now})
  const origin=this.track[0],dt=now-origin.now,length=dist(me,origin)
  const speed=dt?length/dt:0
  const forward=dt>.42&&speed>85&&speed<700
  const project=forward?Math.min(900,speed*2.4)/length:0
  const end={x:me.x+(me.x-origin.x)*project,y:me.y+(me.y-origin.y)*project}
  const threats=[...foes,...missing.filter(x=>!x.dead&&x.age<7)].filter(x=>dist(x,end)<1250&&dist(x,me)>dist(x,end)+160)
  const nearby=allies.filter(x=>dist(x,end)<1400).length
  const hp=h.health_percent,low=hp<=38,hit=this.last!=null&&this.last-hp>=5
  this.last=hp
  const inv='npc_dota_hero_invoker',sun=book[inv]?.abilities.find(a=>a.key==='invoker_sun_strike')
  const enemy=Object.values(d.minimap||{}).find(v=>v&&(v.name||v.unitname)===inv&&foes.some(f=>f.key===inv&&f.x===v.xpos&&f.y===v.ypos))
  const mana=Number.isFinite(enemy?.mana)?enemy.mana:null,need=sun?.mana?.[0]??175
  const risk=threats.length>nearby&&(threats.length>1||hp<58||threats.some(v=>heroes[v.key].roles.includes('Disabler')&&v.age))
  const surrounded=foes.filter(x=>dist(x,me)<1400).length>=2&&!allies.some(x=>dist(x,me)<1600)&&hp<75
  const blood=h.permanent_buffs&&JSON.stringify(h.permanent_buffs).includes('rupture')
  let alert=null
  if(!blood&&this.roster.has(inv)&&!missing.some(v=>v.key===inv&&v.dead)&&!h.magicimmune&&(mana==null||mana>=need)&&(low||h.health<=350)&&(forward||hit||h.stunned||dt>.8&&speed<50)){
   alert={kind:'Sun Strike',text:h.stunned?'После стана сразу в сторону! Возможен санстрайк.':'Мансуй! Смени направление, возможен санстрайк.',why:mana==null?'Мана Инвокера неизвестна. Стоимость: '+need+'.':'Видимая мана: '+mana+' / нужно '+need+'.',urgent:true}
  }else if(!blood&&forward&&risk){
   alert={kind:'Опасный маршрут',text:'Развернись! Отойди к союзникам.',why:'По курсу: '+threats.map(x=>heroes[x.key].localized_name+(x.age?' ('+x.age+' с назад)':'')).join(', ')+'. Рядом союзников: '+nearby+'.',urgent:true}
  }else if(!blood&&surrounded){
   alert={kind:'Один против двоих',text:'Отойди! Рядом двое противников, а ты один.',why:'В радиусе 1400 видны минимум два врага и нет союзника рядом.',urgent:true}
  }else if(low&&this.roster.has('npc_dota_hero_zuus')&&hit)alert={kind:'Zeus',text:'Возможен ульт Зевса. Восстанови здоровье!',urgent:true}
  if(alert)this.warn={alert,until:now+2.2}
  if(this.warn?.until>now)result.alert=this.warn.alert
  if(forward){result.end=end;result.risk=!!risk}
  return result
 }
}
module.exports={Scout,matchup,laneCall}
