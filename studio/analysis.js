
const distance=(a,b)=>Math.hypot(a.x-b.x,a.y-b.y)
class RoleTracker{
 constructor(){this.lanes=[0,0,0];this.last=-1;this.guess=null}
 update(h,p,t,side,tags){
  if(t===this.last||t<0||t>360||!h.alive)return this.guess
  this.last=t
  const x=h.xpos,y=h.ypos
  if(!Number.isFinite(x)||!Number.isFinite(y))return this.guess
  // Ignore spawn and rotations through the jungle.
  if(Math.abs(x-y)<2300&&Math.abs(x)<3800&&Math.abs(y)<3800)this.lanes[1]++
  else if((x>4200||y< -4300)&&x-y>2400)this.lanes[side===2?0:2]++
  else if((y>4200||x< -4300)&&y-x>2400)this.lanes[side===2?2:0]++
  const max=Math.max(...this.lanes),i=this.lanes.indexOf(max),total=this.lanes.reduce((a,b)=>a+b)
  if(t<60||max<25||max/total<0.56)return this.guess
  const farm=p.last_hits/Math.max(1,t/60)
  const core=farm>=2.4||farm>=1.6&&!tags.includes('Support')
  const role=i===1?1:i===0?(core?0:4):(core?2:3)
  if(this.guess&&t<120&&role!==this.guess.role)return this.guess
  this.guess={role,lane:['лёгкая','центр','сложная'][i],farm:Math.round(farm*10)/10,share:Math.round(100*max/total)}
  return this.guess
 }
}
class Analyst{
 constructor(){this.frames=[];this.issues=[];this.buyTimes={};this.since=null;this.last=null;this.lastFarm=-999;this.warned=new Set}
 tick(s){
  const {t,me,visible,missing,hp,mp,lh,gold,kda,buy}=s
  if(this.last?.t===t&&this.last.kda[1]===kda[1])return
  const frame={t,me,visible,missing,hp,mp,lh,gold,kda}
  const prior=this.frames.at(-1),push=(title,reason,action,f=frame)=>{
    this.issues.unshift({t,title,reason,action,frame:f,trail:this.frames.filter(a=>a.t>=t-12).map(a=>a.me)})
    this.issues.length=Math.min(45,this.issues.length)
  }
  if(this.last&&kda[1]>this.last.kda[1]){
    const f=this.frames.findLast(a=>a.hp>0&&a.t>=t-6)||frame
    const near=f.visible.filter(v=>distance(v,f.me)<1800),allies=near.filter(v=>v.team===me.team).length,enemies=near.length-allies
    const isolated=enemies>=2&&!allies
    push(isolated?'Смерть без поддержки':'Смерть №'+kda[1],
      'В последнем снимке в радиусе 1800 видно врагов: '+enemies+', союзников: '+allies+'. Здоровье: '+f.hp+'%.',
      isolated?'Отходи к команде, когда второй враг появляется на краю обзора.':'Проверь, был ли путь отступления до потери здоровья. По GSI причина смерти неизвестна.',f)
  }
  if(!this.lane&&s.lane){
    this.lane=true
    if(s.lane.lh<s.lane.goal)push('Недобор на линии','К десятой минуте не хватило '+(s.lane.goal-s.lane.lh)+' добиваний до цели '+s.lane.goal+'.','На следующей линии проверяй счётчик каждые две минуты. Приоритет — дальний крип.')
  }
  const old=this.frames.findLast(a=>a.t<=t-60)
  if(s.normal&&s.position<3&&t>=300&&old&&t-old.t<=64&&lh-old.lh<=1&&kda.every((v,i)=>v===old.kda[i])&&t-this.lastFarm>=120){
    push('Пауза в фарме','За минуту добиваний: '+(lh-old.lh)+'. Участий в убийствах за этот период нет.','Проверь, можно ли было собрать волну или лагерь по пути. Драка за объект может оправдать паузу.')
    this.lastFarm=t
  }
  if(buy&&!buy.left&&s.normal&&t>0&&hp>0){
    if(this.since?.key!==buy.key)this.since={key:buy.key,t}
    if(t-this.since.t>=70&&!this.warned.has(buy.key)){
     push('Покупка отложена','На '+buy.name+' хватает золота больше минуты.','Проверь доступ к магазину и курьеру. Если копишь на выкуп, сохраняй резерв.')
     this.warned.add(buy.key)
    }
  }else this.since=null
  if(!prior||t>prior.t)this.frames.push(frame)
  this.frames=this.frames.filter(a=>a.t>=t-70)
  this.last=frame
 }
}
function timings(plan,bag,analyst,t,gpm,gold,db,cost,owned){
 let total=0
 const inventory=bag.slice()
 return plan.map(k=>{
  if(owned.has(k)&&analyst.buyTimes[k]==null)analyst.buyTimes[k]=t
  const actual=analyst.buyTimes[k]??null
  if(actual==null)total+=cost(k,inventory)
  const left=Math.max(0,total-gold)
  return {key:k,name:db[k].dname,actual,left,eta:actual!=null?null:left===0?t:gpm>0?t+Math.ceil(left*60/gpm):null}
 })
}
function mainIssue(issues=[]){
 const groups=new Map
 for(const issue of issues){
  const kind=issue.title.startsWith('Смерть')?'Смерти':issue.title
  const group=groups.get(kind)||{title:kind,count:0,issue}
  group.count++
  groups.set(kind,group)
 }
 const weight=kind=>kind==='Смерти'?4:kind==='Недобор на линии'?3:kind==='Пауза в фарме'?2:1
 return [...groups.values()].sort((a,b)=>b.count*weight(b.title)-a.count*weight(a.title)||b.issue.t-a.issue.t)[0]||null
}
module.exports={RoleTracker,Analyst,timings,mainIssue}
