const fs=require('fs'),run=require('util').promisify(require('child_process').execFile)
const queue=Object.values(require('./assets/heroes.json')),out={}
async function worker(){
 while(queue.length){
 const hero=queue.shift()
 try{
 const raw=(await run('curl.exe',['-fsSL','--retry','2','--max-time','14','https://www.dota2.com/datafeed/herodata?language=russian&hero_id='+hero.id],{maxBuffer:3000000,windowsHide:true})).stdout
 const h=JSON.parse(raw).result.data.heroes[0]
 if(!h?.abilities?.length)throw Error()
 out[hero.name]={range:h.attack_range,speed:h.movement_speed,abilities:h.abilities.map(a=>({key:a.name,name:a.name_loc,desc:a.desc_loc?.replace(/<[^>]+>/g,' ').replace(/%[\w_]+%/g,'…').slice(0,800),mana:a.mana_costs,cd:a.cooldowns,range:a.cast_ranges,damage:a.damages,passive:!!(a.behavior&2)}))}
 }catch{console.log(hero.name)}
 }
}
Promise.all(Array.from({length:5},worker)).then(()=>{console.log(Object.keys(out).length);fs.writeFileSync('assets/knowledge.json',JSON.stringify(out))})
