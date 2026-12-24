const {spawn}=require('node:child_process')
const path=require('node:path')
const book=require('./assets/knowledge.json')
const heroes=Object.fromEntries(Object.values(require('./assets/heroes.json')).map(h=>[h.name,h]))
function opponent(s){
 if(!s?.mapOk||s.paused||s.hp<=0||s.t<0||s.t>=660)return
 const near=s.visible.filter(v=>v.team!==s.me.team&&Math.hypot(v.x-s.me.x,v.y-s.me.y)<2400)
 if(near.length===1&&Math.hypot(near[0].x-s.me.x,near[0].y-s.me.y)<1650)return near[0].key
}
// The bar shows a fraction. Allow for uncertain level, mana items and quantization.
const ultimate=new Set(['pudge_dismember','lion_finger_of_death','lina_laguna_blade','axe_culling_blade','mirana_invis','crystal_maiden_freezing_field'])
function estimate(key,drop,t,level){
 const h=heroes[key]
 if(!h||drop<10)return
 const maxLevel=level||Math.min(12,2+Math.floor(t/48))
 const low=(h.base_mana+12*(h.base_int+h.int_gain*((level||1)-1)))*(drop-2)/100
 const high=(h.base_mana+12*(h.base_int+h.int_gain*(maxLevel-1))+100)*(drop+3)/100
 const matches=book[key]?.abilities.filter(a=>!a.passive&&!(level<6&&ultimate.has(a.key))&&a.mana?.some(cost=>cost>0&&cost>=low&&cost<=high))
 return matches?.length===1?matches[0].name:undefined
}
class Vision{
 constructor(notify){this.notify=notify;this.next=0}
 clear(){this.key=null;this.value=null;this.cast=null}
 stop(){this.clear();this.child?.kill();this.child=null;this.pending=null}
 start(){
  const child=this.child=spawn(path.join(__dirname,'native','target','release','tempo-vision.exe'),[],{windowsHide:true,stdio:['pipe','pipe','ignore']})
  const fail=()=>{
   if(child!==this.child)return
   this.stop();this.next=Date.now()+60000;this.notify('Зрение недоступно. Тренер работает по GSI.')
  }
  child.on('error',fail);child.on('exit',fail);child.stdin.on('error',fail)
  require('node:readline').createInterface({input:child.stdout}).on('line',line=>{
   if(child!==this.child)return
   const req=this.pending;this.pending=null
   if(!req)return
   const [hp,mp,drop,count,us]=line.split(' ').map(Number),now=Date.now()
   if(us>16000||now-req.now>450){this.clear();this.next=now+10000;return}
   if(us>5000)this.next=now+600
   if(this.key!==req.key||count!==1||!(hp>0&&hp<=100&&mp>=0&&mp<=100)){this.value=null;this.cast=null;return}
   if(drop>0)this.cast={spell:estimate(req.key,drop,req.t,req.level),until:now+2400}
   this.value={key:req.key,hp,mp,now}
  })
 }
 poll(s,prefs){
  const key=prefs.vision&&opponent(s),now=Date.now()
  if(!key){this.clear();return}
  if(this.pending&&now-this.pending.now>1800){this.stop();this.next=now+30000;return}
  if(this.pending||now<this.next)return
  if(!this.child)this.start()
  const reset=key!==this.key||this.id!==s.id||this.width!==prefs.barWidth
  if(reset)this.clear()
  this.key=key;this.width=prefs.barWidth;this.id=s.id
  this.pending={key,t:s.t,now,level:s.visible.find(v=>v.key===key)?.level}
  this.child.stdin.write((reset?'!':'')+this.width+'\n')
 }
 read(s){
  const now=Date.now(),v=this.value
  if(!v||s?.id!==this.id||v.key!==opponent(s)||now-v.now>650)return
  const cast=this.cast?.until>now?this.cast:null
  return {key:v.key,hp:v.hp,mp:v.mp,spell:cast?.spell,spent:!!cast}
 }
}
module.exports={Vision,estimate,opponent}
