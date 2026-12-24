const {test}=require('node:test'),a=require('node:assert/strict')
const {Match,demo,rank}=require('./engine'),{RoleTracker,mainIssue}=require('./analysis')
test('review leads with repeated high impact mistake',()=>{
 const issues=[{title:'Покупка отложена',t:900},{title:'Смерть №2',t:800},{title:'Смерть без поддержки',t:600}]
 const result=mainIssue(issues)
 a.equal(result.title,'Смерти')
 a.equal(result.count,2)
 a.equal(result.issue.t,800)
})
test('draft explains counter to mobile enemies',()=>{
 const picks=rank({role:3,pool:['npc_dota_hero_lion','npc_dota_hero_omniknight'],ally:[],enemy:['npc_dota_hero_slark']})
 a.equal(picks[0].key,'npc_dota_hero_lion')
 a.ok(picks[0].reasons.includes('контроль против мобильных героев'))
})
test('all five roles use side, lane and last hits, not player slot',()=>{
 for(const team of [2,3])for(let role=0;role<5;role++){
  const track=new RoleTracker()
  const safe=role===0||role===4
  const side=(safe?1:-1)*(team===2?1:-1)
  const h={alive:true,xpos:role===1?150:5300*side,ypos:role===1?200:-5300*side}
  for(let t=0;t<=100;t++)track.update(h,{last_hits:role<3?10:1},t,team,[])
  a.equal(track.guess.role,role)
 }
})
test('observed death stores map, trail, and inventory timestamp',()=>{
 const m=new Match(),first=demo(600),next=demo(608),o={role:0}
 m.tick(first,o);next.player.deaths++;next.hero.alive=false;next.hero.health_percent=0
 const s=m.tick(next,o)
 a.ok(s.issues.some(v=>v.title.includes('Смерть')&&v.trail.length>0))
 a.equal(s.times[0].actual,600)
 a.ok(s.times[2].eta>s.times[1].eta)
})
test('skull time from confirmed respawn only',()=>{
 const m=new Match(),o={role:0};m.tick(demo(600),o)
 const d=demo(610);delete d.minimap.fallen
 const s=m.tick(d,o)
 a.equal(s.missing.find(x=>x.dead).age,20);a.equal(s.missing.find(x=>!x.dead).age,10)
})
test('cached stats separate pick and win rates',()=>{
 for(const h of ['slark','juggernaut','phantom_assassin']){
  const v=require('./meta').cached('npc_dota_hero_'+h)
  a.equal(v.talents.length,4);a.ok(v.skills.length>=4)
  a.ok(v.neutral.length&&v.enchants.length&&v.timings.length)
  a.ok(v.talents.every(t=>t.opts.length===2))
 }
})
test('three distinct Piper models', {timeout:30000},async()=>{
 const child=require('child_process').fork('voice.js',[],{execPath:require('path').resolve('runtime/node.exe'),windowsHide:true})
 const samples=new Set()
 try{for(const voice of ['Ирина','Денис','Руслан']){
 const r=await new Promise((ok,fail)=>{child.once('message',ok);child.once('exit',()=>fail(Error('voice exited')));child.send({id:1,voice,text:'Проверка голоса.'})})
 samples.add(r.data.length);a.ok(r.data.length>5000)
 }}finally{child.kill()}
 a.equal(samples.size,3)
})
test('movement into two opponents triggers retreat, moving away does not',()=>{
 const {Scout}=require('./tactics')
 function run(dir){
 const sc=new Scout(),arg={me:{x:0,y:0,team:2,key:'npc_dota_hero_slark'},h:{health_percent:80,alive:true},visible:['axe','lion'].map(k=>({key:'npc_dota_hero_'+k,team:3,x:1600,y:0})),missing:[],t:130,d:{map:{}},now:1}
 sc.read(arg);return sc.read({...arg,me:{...arg.me,x:300*dir},now:2})
 }
 a.equal(run(1).alert.kind,'Опасный маршрут')
 a.equal(run(-1).alert,null)
 a.equal(run(1).lane.length,2)
})
test('outnumbered hero gets a warning while stationary',()=>{
 const {Scout}=require('./tactics')
 const base={me:{x:0,y:0,team:2,key:'npc_dota_hero_slark'},h:{health_percent:60,alive:true},visible:['axe','lion'].map(k=>({key:'npc_dota_hero_'+k,team:3,x:1000,y:0})),missing:[],t:130,d:{map:{}},now:1}
 a.equal(new Scout().read(base).alert.kind,'Один против двоих')
 a.equal(new Scout().read({...base,visible:[...base.visible,{key:'npc_dota_hero_crystal_maiden',team:2,x:600,y:0}]}).alert,null)
})
test('Invoker mana is optional and unknown is labeled',()=>{
 const d=demo(602);d.hero.health_percent=23;d.minimap.a.name='npc_dota_hero_invoker'
 const run=mana=>{d.minimap.a.mana=mana;const m=new Match();m.scout.read;d.hero.stunned=true;return m.tick(d,prefsForTest()).scout.alert}
 function prefsForTest(){return {role:0}}
 a.equal(run(120),null);a.match(run(undefined).why,/неизвестна/);a.equal(run(175).kind,'Sun Strike')
})
test('adaptive counters persist through fog and respect manual plans',()=>{
 const m=new Match(),d=demo(602),o={role:0}
 d.minimap={pa:{...d.minimap.a,name:'npc_dota_hero_phantom_assassin'}}
 const a1=m.tick(d,o)
 a.equal(a1.buy.key,'monkey_king_bar')
 a.ok(a1.response.neutral.serrated_shiv.score>0)
 d.minimap={};d.map.clock_time=680
 a.equal(m.tick(d,o).buy.key,'monkey_king_bar')
 d.items.slot1={name:'item_monkey_king_bar'}
 a.notEqual(m.tick(d,o).buy?.key,'monkey_king_bar')
 a.deepEqual(m.tick(d,{...o,build:'blink lotus_orb'}).plan,['blink','lotus_orb'])
})
test('same support answers healing and magic differently',()=>{
 const vs=k=>{const d=demo(930);d.minimap={a:{...d.minimap.a,name:'npc_dota_hero_'+k}};return new Match().tick(d,{role:4}).response}
 a.equal(vs('huskar').choices[0].key,'spirit_vessel')
 a.equal(vs('zuus').choices[0].key,'glimmer_cape')
 a.ok(vs('huskar').neutral.vile_phial.score>0)
})
function lanePacket(enemy,range){
 const d=demo(120)
 d.player.last_hits=4
 d.hero.name='npc_dota_hero_sniper'
 d.hero.health_percent=98
 d.minimap={a:{...d.minimap.a,name:'npc_dota_hero_'+enemy,xpos:d.hero.xpos+range,ypos:d.hero.ypos}}
 return d
}
test('lane only reacts to unambiguous estimates, damage overrides trade',()=>{
 const {estimate,Vision}=require('./vision')
 const m=new Match(),d=lanePacket('pudge',400),vision=new Vision(),run=t=>{d.map.clock_time=t;return m.tick(d,{role:0},null,vision).advice}
 const tip=run(120)
 a.equal(tip.watch.spell,'Meat Hook')
 const key=tip.watch.key
 a.equal(estimate(key,38,120),undefined)
 vision.id=m.started;vision.value={key,hp:32,mp:42,now:Date.now()}
 vision.cast={spell:estimate(key,38,120,3),until:Date.now()+2400}
 a.match(run(121).text,/Если каст/)
 d.hero.health_percent=79
 a.equal(run(122).urgent,true)
 vision.value.now-=1000
 a.equal(run(127).watch.spell,'Meat Hook')
 d.map.clock_time=700
 a.equal(run(700).lane,undefined)
})
test('lane adapts to range, role, missing vision and escape cooldown',()=>{
 const d=lanePacket('ursa',460),run=(role=0)=>new Match().tick(d,{role}).advice
 a.match(run().text,/тычку/)
 d.minimap.a.xpos+=700
 a.match(run().text,/Добивай/)
 a.match(run(4).text,/кору/)
 d.minimap.a.xpos-=700
 d.hero.name='npc_dota_hero_slark'
 d.abilities={a:{name:'slark_pounce',can_cast:false,level:1,cooldown:5}}
 a.match(run().why,/Pounce/)
 delete d.minimap
 a.equal(run().lane,undefined)
})
