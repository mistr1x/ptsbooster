const {heroes,rank}=require('./engine')
const names=new Map(Object.values(heroes).map(h=>[h.id,h.name]))
function picks(d,prefs){
 const self=({radiant:2,dire:3})[d.player?.team_name]
 if(!self||!d.draft)return null
 const ally=new Set(),enemy=new Set()
 function walk(obj,side){
  if(!obj||typeof obj!=='object')return
  const name=names.get(Number(obj.hero_id??obj.heroid))||obj.hero_name||obj.hero
  if(side&&Object.hasOwn(heroes,name))(side===self?ally:enemy).add(name)
  for(const [k,v] of Object.entries(obj)){
   if(/ban/i.test(k))continue
   const next=({team2:2,team3:3,radiant:2,dire:3})[k.toLowerCase()]
   walk(v,next||side)
  }
 }
 walk(d.draft)
 if(!ally.size&&!enemy.size)return null
 const groups={ally:[...ally],enemy:[...enemy]}
 return {...groups,options:rank({...groups,role:prefs.role,pool:prefs.pool}).slice(0,4)}
}
module.exports=picks
