const db=require('./assets/items.json'),book=require('./assets/knowledge.json')
const heroes=Object.fromEntries(Object.values(require('./assets/heroes.json')).map(x=>[x.name,x]))
const rules=[
 ['уклонение',9,'phantom_assassin windrunner brewmaster','serrated_shiv enhancement_alert'],
 ['восстановление здоровья',7,'huskar alchemist necrolyte morphling dazzle oracle enchantress omniknight abaddon io wisp chen witch_doctor warlock undying lifestealer life_stealer timber_shredder','vile_phial mind_breaker enhancement_alert'],
 ['опасная пассивка',7,'bristleback spectre huskar viper tidehunter centaur','serrated_shiv prophets_pendulum enhancement_brawny'],
 ['иллюзии и призывы',7,'phantom_lancer naga_siren chaos_knight terrorblade broodmother meepo lycan beastmaster furion','gunpowder_gauntlets defiant_shell enhancement_quickened'],
 ['направленный контроль',8,'doom_bringer legion_commander bane shadow_shaman lion batrider beastmaster bloodseeker','mind_breaker safety_bubble enhancement_brawny'],
 ['магический урон',5,'zuus lina lion skywrath_mage invoker leshrac tinker pugna phoenix queenofpain ancient_apparition','dandelion_amulet safety_bubble prophets_pendulum enhancement_brawny'],
 ['мобильность',5,'storm_spirit ember_spirit void_spirit puck antimage queenofpain morphling weaver faceless_void','mind_breaker enhancement_fleetfooted enhancement_nimble'],
 ['физический урон',4,'ursa troll_warlord drow_ranger sniper templar_assassin slardar phantom_assassin clinkz','defiant_shell safety_bubble enhancement_quickened enhancement_brawny'],
 ['контроль',5,'axe centaur sand_king magnataur earthshaker enigma tidehunter tiny silencer','prophets_pendulum safety_bubble enhancement_brawny'],
 ['сильное замедление',4,'venomancer viper jakiro crystal_maiden','enhancement_nimble enhancement_fleetfooted safety_bubble']
].map(([reason,weight,ids,options])=>({reason,weight,ids:ids.split(' '),options:options.split(' ')}))
const profiles={}
for(const [key,h] of Object.entries(heroes)){
 const tags=h.roles,desc=book[key].abilities.map(v=>v.desc).join(' ')
 const flags=[false,false,false,false,false,tags.includes('Nuker')&&/магическ/i.test(desc),tags.includes('Escape'),tags.includes('Carry'),tags.includes('Disabler'),/замедля/i.test(desc)]
 const found=rules.flatMap((rule,i)=>rule.ids.includes(key.slice(14))||flags[i]?[i]:[])
 profiles[key]=found
}
function adapt({key,role,base,scout,owned,bag,manual,t,meta,allies}){
 const self=heroes[key],core=role<3,attack=core&&(role===0||self.primary_attr==='agi'||self.roles.includes('Carry')),ranged=self.attack_type==='Ranged'
 const counters=[attack?'monkey_king_bar':core?'bloodthorn':'force_staff',attack?'skadi':role===2?'shivas_guard':'spirit_vessel',attack?'silver_edge':'force_staff',attack?'maelstrom':core?'shivas_guard':'crimson_guard',core?'sphere':'lotus_orb',role===2?'pipe':core?'black_king_bar':'glimmer_cape',core?'orchid':'rod_of_atos',attack?'butterfly':role===2?'crimson_guard':'ghost',core?'black_king_bar':'force_staff',attack?'manta':core?'lotus_orb':'force_staff']
 const slots={},neutral={},lane=new Set(scout.lane.map(v=>v.key))
 const help=(k,n,reason)=>{const a=neutral[k]??={score:0,why:[]};a.score+=n;a.why.push(reason)}
 const support=allies.some(k=>heroes[k]?.roles.includes('Support'))
 for(const enemy of scout.roster){
  const name=heroes[enemy]?.localized_name
  if(!name)continue
  if(heroes[enemy].attack_type==='Ranged')help('enhancement_fleetfooted',1,name+' · сближение')
  else help('enhancement_nimble',1,name+' · держать дистанцию')
  const used=new Set
  for(const i of profiles[enemy]){
   const rule=rules[i],slot=counters[i]
   const reason=name+' · '+rule.reason
   const score=(rule.ids.includes(enemy.slice(14))?rule.weight:2)+(i===0&&attack?7:0)+(t<720&&lane.has(enemy)?2:0)
   if(!used.has(slot)&&db[slot]?.cost){
    const v=slots[slot]??={key:slot,score:0,why:[]}
    v.score+=score;v.why.push(reason);used.add(slot)
   }
   for(const k of rule.options)help(k,score*(owned.has(slot)?.45:1),reason)
  }
 }
 if(attack){help('possessed_mask',3,'лечение от атак');help('enhancement_alert',3,'скорость атак');help('imp_claw',2,'урон с руки')}
 if(ranged)help('enhancement_alert',2,'дальность атаки')
 if(!support&&allies.length)help('safety_bubble',2,'нет замеченной поддержки')
 if(!core)help('enhancement_fleetfooted',4,'смена позиции')
 if(!attack)help('enhancement_quickened',3,'мобильность и мана')
 for(const v of Object.values(slots)){
  if(db[v.key].components?.some(k=>bag.includes(k)))v.score+=2
  if(v.key==='force_staff'&&ranged&&attack&&owned.has('hurricane_pike'))v.score=0
 }
 const choices=Object.values(slots).filter(x=>x.score>0).sort((a,b)=>b.score-a.score)
 const available=choices.filter(x=>!owned.has(x.key)&&x.score>=4)
 const planned=meta?.key===key&&core?meta.timings.map(v=>v.key).filter(k=>db[k]?.cost>=1800&&!k.includes('shard')):[]
 const preferred=planned.length>=2?[base[0],...planned,...base.slice(1)]:base
 const why=Object.fromEntries(choices.map(v=>[v.key,v.why.join(', ')]))
 if(manual)return {plan:base,why,neutral,choices:available.slice(0,3)}
 const bought=[...owned].filter(k=>preferred.includes(k)||slots[k])
 const keep=preferred.filter(k=>!owned.has(k))
 const opening=keep.filter(k=>/boots|treads/.test(k)).slice(0,1)
 const first=keep.find(k=>!opening.includes(k))
 if(first&&t<900&&bought.every(k=>/boots|treads/.test(k))&&(available[0]?.score||0)<10)opening.push(first)
 const picks=available.filter(v=>!opening.includes(v.key)).slice(0,2).map(v=>v.key)
 const plan=[...new Set([...bought,...opening,...picks,...keep])].slice(0,Math.max(6,bought.length+2))
 return {plan,why,neutral,choices:available.slice(0,3)}
}
module.exports=adapt
