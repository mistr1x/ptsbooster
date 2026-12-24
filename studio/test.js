const {test}=require('node:test'),a=require('node:assert/strict')
const {Match,rank,cost,demo,route}=require('./engine')
const {ask}=require('./brain')
const prefs={role:0}
test('last seen timer clears when an enemy returns or data expires',()=>{
 const m=new Match(),first=demo(600),lost=demo(609)
 m.tick(first,prefs)
 const s=m.tick(lost,prefs)
 a.equal(s.missing.find(v=>!v.dead).age,9);a.equal(s.missing.find(v=>!v.dead).x,2500)
 a.equal(m.tick(demo(625),prefs).missing.filter(v=>!v.dead).length,0)
 a.equal(m.tick(demo(675-1),prefs).missing.filter(v=>!v.dead).length,0)
})
test('mirror hero, no allies, no guessing without minimap',()=>{
 const m=new Match(),d=demo(600)
 d.minimap.b.name=d.hero.name;d.minimap.a.team=2
 m.tick(d,prefs);delete d.minimap.b;delete d.minimap.a;d.map.clock_time++
 a.equal(m.tick(d,prefs).missing.filter(v=>!v.dead).length,1)
 delete d.minimap;a.deepEqual(m.tick(d,prefs).missing,[])
})
test('new match and game clock reset clear tracking',()=>{
 const m=new Match();m.tick(demo(600),prefs);const d=demo(606);d.map.matchid='42'
 a.equal(m.tick(d,prefs).missing.filter(v=>!v.dead).length,0)
 m.tick(demo(625),prefs);a.equal(m.tick(demo(609),prefs).missing.filter(v=>!v.dead).length,0)
})
test('route excludes visited, enemy camps, danger, ancient camps at low level',()=>{
 let me={x:1200,y:-3880,team:2},a1=route(me,[],new Map,600,8)
 a.equal(a1.length,3);a.ok(a1.every(c=>c.team===2&&c.type!==3))
 const b=route(me,[{...a1[0],team:3}],new Map([[a1[1].id,10]]),600,8)
 a.ok(b.every(c=>!a1.slice(0,2).includes(c)))
 let d=demo(600);d.map.name='hero_demo_frostivus';a.equal(new Match().tick(d,prefs).path.length,0)
})
test('danger overrides model candidates, lane snapshot persists',()=>{
 const m=new Match(),d=demo(600);d.hero.health_percent=12
 const r=m.tick(d,prefs);a.ok(r.advice.urgent);a.equal(r.lane.lh,51)
 a.equal(m.tick(demo(633),prefs).lane.lh,51)
})
test('purchase uses components once',()=>{
 const bag=['boots'];a.ok(cost('power_treads',bag)<cost('power_treads',[]));a.equal(bag.length,0)
})
test('finished boots variants are recognised as owned',()=>{
 const d=demo(600);d.hero.name='npc_dota_hero_slark';d.items.slot0={name:'item_power_treads_agi'}
 const s=new Match().tick(d,prefs)
 a.notEqual(s.buy?.key,'power_treads');a.equal(s.times.find(v=>v.key==='power_treads').actual,600)
})
test('pool excludes picked heroes',()=>{
 const pool=['npc_dota_hero_slark','npc_dota_hero_axe']
 a.deepEqual(rank({role:0,pool,ally:[],enemy:[pool[1]]}).map(x=>x.key),[pool[0]])
})
test('ward suggestions differ from observations',()=>{
 const s=new Match().tick(demo(600),{role:4})
 a.equal(s.wards.length,1);a.ok(s.spots.length)
})
test('local Qwen returns one of the proposed actions',{skip:!process.env.CHECK_MODEL},async()=>{
 const s=new Match().tick(demo(600),prefs)
 a.ok(s.list.includes(await ask(s)))
})
test('voice returns non-silent samples',{timeout:15000},async()=>{
 const child=require('child_process').fork('voice.js',[],{execPath:require('path').resolve('runtime/node.exe'),windowsHide:true})
 try{
 const result=await new Promise((ok,fail)=>{child.once('message',ok);child.once('exit',()=>fail(Error('voice exited')));child.send({id:1,text:'Привет! Я Аки, твой тренер. Давай выиграем эту линию вместе!'})})
 const buf=Buffer.from(result.data,'base64'),floats=new Float32Array(buf.buffer,buf.byteOffset,buf.length/4)
 a.ok(floats.some(x=>Math.abs(x)>0.1))
 const rate=Math.round(result.rate*1.22),out=Buffer.alloc(44+floats.length*2)
 out.write('RIFF');out.writeUInt32LE(out.length-8,4);out.write('WAVEfmt ',8);out.writeUInt32LE(16,16);out.writeUInt16LE(1,20);out.writeUInt16LE(1,22);out.writeUInt32LE(rate,24);out.writeUInt32LE(rate*2,28);out.writeUInt16LE(2,32);out.writeUInt16LE(16,34);out.write('data',36);out.writeUInt32LE(out.length-44,40)
 floats.forEach((v,i)=>out.writeInt16LE(Math.round(Math.min(1,Math.max(-1,v))*32000),44+i*2))
 require('fs').writeFileSync('Aki.wav',out)
 }finally{child.kill()}
})

test('draft reads team picks and ignores bans',()=>{
 const draft=require('./draft')({player:{team_name:'dire'},draft:{team2:{pick0:{hero_id:1},ban0:{hero_id:3}},team3:{player0:{hero_id:2}}}},{role:0,pool:[]})
 a.deepEqual(draft.ally,['npc_dota_hero_axe'])
 a.deepEqual(draft.enemy,['npc_dota_hero_antimage'])
})
