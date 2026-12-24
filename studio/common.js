const $=id=>document.getElementById(id),txt=(id,s)=>{if($(id).textContent!==s)$(id).textContent=s}
const escapeHTML=x=>String(x).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')
const clock=t=>(t<0?'−':'')+String(Math.floor(Math.abs(t)/60)).padStart(2,'0')+':'+String(Math.abs(t)%60).padStart(2,'0')
const marker=k=>'assets/markers/'+k.slice(14)+'.png'
const avatar=k=>'assets/heroes/'+k.slice(14)+'.png'
let db,data
const ready=tempo.init().then(x=>db=x)
function html(id,s){if($(id).dataset.last!==s){$(id).innerHTML=s;$(id).dataset.last=s}}
function item(k,c=''){
 return '<div class="item '+c+'" title="'+escapeHTML(db.items[k])+'">'+(db.icons.includes(k)?'<img src="assets/icons/'+k+'.png">':escapeHTML(db.items[k]))+'</div>'
}
function radar(s,o,hud,target="radar"){
 let out='',trail=[],map=$(target)
 if(!s){html(target,'');if(target==='radar')txt('lost','');return}
 if(hud){
  if(o.layout?.radar?.x!=null){map.style.width=map.style.height=o.size+'vh'}else Object.assign(map.style,{height:o.size+'vh',width:o.size+'vh',left:o.side==='Слева'?o.x+'px':'auto',right:o.side==='Справа'?o.x+'px':'auto',bottom:o.y+'px'})
 }else map.classList.toggle('training',!s.normal)
 const frost=s.mapName==='hero_demo_frostivus',training=s.mapName==='hero_demo_main'
 if(!hud)map.style.backgroundImage=frost?'url(assets/frost.png)':''
 const [left,top,width]=frost?[4416,3968,7999.488]:training?[5312,4448,8896.512]:[9472,9472,18944]
 const x=v=>100*(v.x+left)/width,y=v=>100*(top-v.y)/width
 const pos=v=>'left:'+x(v)+'%;top:'+y(v)+'%;'
 const pin=(v,extra,n)=>'<div class="pin '+extra+'" style="'+pos(v)+'">'+n+'</div>'
 if(s.trail?.length){out+='<svg class="track" viewBox="0 0 100 100"><polyline points="'+s.trail.map(v=>x(v)+','+y(v)).join(' ')+'" stroke="#ffe383" fill="none" stroke-width="1.2"/></svg>'}
 if(o.route&&s.path.length){
  trail=[s.me,...s.path].map(v=>x(v)+','+y(v)).join(' ')
  out+='<svg class="track" viewBox="0 0 100 100"><polyline points="'+trail+'" fill="none" stroke="#291724" stroke-width="1.5"/><polyline points="'+trail+'" fill="none" stroke="#ffce5c" stroke-dasharray="2 1" stroke-width=".85"/></svg>'
  s.path.forEach((v,i)=>out+=pin(v,'',i+1))
 }
 if(o.suggest)for(const v of s.spots)out+=pin(v,'suggest','◇')
 if(o.ganks&&s.gank)out+=pin(s.gank,'gank','⚔')
 if(o.wards)for(let w of s.wards)out+=pin(w,'ward '+(w.sentry?'sentry ':'')+(w.team!==s.me.team?'enemy':''),w.sentry?'S':'O')
 if(o.forecast&&s.scout?.end&&target==='radar'){
  const dest=s.scout.end,c=s.scout.risk?'#ff4461':'#88ebfa'
  out+='<svg class="forecast" viewBox="0 0 100 100"><line x1="'+x(s.me)+'" y1="'+y(s.me)+'" x2="'+x(dest)+'" y2="'+y(dest)+'" stroke="'+c+'" stroke-width="1" stroke-dasharray="1 0.6"/><circle cx="'+x(dest)+'" cy="'+y(dest)+'" r="1.2" fill="'+c+'"/></svg>'
 }
 const lost=o.missing?s.missing.filter(v=>!v.dead||o.showDeaths!==false):[]
 for(const v of [...(hud?[]:[s.me,...s.visible]),...lost]){
   if(!db.heroes[v.key]||!Number.isFinite(v.x))continue
   out+='<div title="'+escapeHTML(db.heroes[v.key].localized_name)+'" class="unit '+(s.me.team===v.team?'':'enemy')+(v.age||v.dead?' missing':'')+(v.dead?' dead':'')+'" style="'+pos(v)+'background-image:url('+marker(v.key)+')">'+(v.age||v.dead?'<em>'+(v.dead?'<svg viewBox="0 0 24 24"><path fill="none" stroke="currentColor" stroke-width="2" d="M8 21v-4a8 8 0 1 1 8 0v4z"/><circle cx="9" cy="11" r="2"/><circle cx="15" cy="11" r="2"/></svg>':'')+(v.dead&&!v.until?'':v.age)+'</em>':'')+'</div>'
 }
 html(target,out)
 if(target==='radar'){
  for(const [selector,alpha] of [['.missing',o.ghostAlpha],['.track,.pin:not(.ward):not(.suggest):not(.gank)',o.routeAlpha],['.ward,.suggest',o.wardAlpha],['.forecast',o.forecastAlpha]]){
   map.querySelectorAll(selector).forEach(el=>{el.dataset.layer=String((alpha??100)/100);el.style.opacity=el.dataset.layer})
  }
 }
 if(target==='radar')txt('lost',lost.map(v=>db.heroes[v.key].localized_name+(v.dead?' · погиб'+(v.until?' '+v.age+' с':''):' · '+v.age+' с')).join('   /   '))
}
