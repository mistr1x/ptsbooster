const average=(a,f)=>a.length?a.reduce((t,v)=>t+f(v),0)/a.length:0
function laneCard(l,base,source){
 if(!l)return ''
 let score=0
 const rows=['lh','dn','deaths'].map((k,i)=>{
  const d=+(l[k]-base[k]).toFixed(1),good=d*(i===2?-1:1)
  score+=Math.sign(good)
  return '<div><strong>'+l[k]+'</strong> <i class="'+(good>=0?'green':'red')+'">'+(d>0?'↑ +'+d:d<0?'↓ '+d:'=')+'</i><span>'+['добиваний','денаев','смертей'][i]+'</span><span>ориентир '+base[k]+'</span></div>'
 })
 return '<div class="lineReport"><span>◇ &nbsp; Линия · 10:00 · '+escapeHTML(source)+'</span><h2>'+(score>0?'↑ Выше ориентира':score<0?'↓ Ниже ориентира':'На уровне ориентира')+'</h2><div class="columns">'+rows.join('')+'</div></div>'
}
let statsFilter=-1
function sampleStats(){
 return Array.from({length:25},(_,i)=>{
 const role=db.roles[i%5],win=i%2===1,goal=[60,55,45,15,10][i%5]
 return {role,id:Date.now()-i*86400000/2,hero:['Juggernaut','Invoker','Axe','Rubick','Crystal Maiden'][i%5],win,kda:[i%8+1,2+i%7,5+i%13],lh:150+i*3,gpm:320+i*8,t:2100+i*10,lane:{lh:Math.round(goal*(.6+(i*7%15)/20)),dn:i%10,deaths:i%3,goal},issues:Array(i%4).fill({})}
 })
}
function gameGrade(g){
 const [k,d,a]=g.kda,mins=Math.max(1,g.t/60)
 const scale=x=>Math.round(Math.max(0,Math.min(10,x)))
 const lane=g.lane
 return [scale(lane?7*lane.lh/Math.max(1,lane.goal):g.gpm/80),scale(10-d*24/mins),scale((k+a)*15/mins),scale(lane?lane.dn:0),scale(10-(g.issues?.length||0)*1.25)]
}
function calcScore(g){return Math.round((average(gameGrade(g),x=>x)-5)*20)}
function radarChart(list,prior){
 const labels=['Фарм','Выживание','Бои','Денаи','Темп']
 const avg=group=>labels.map((_,i)=>Math.round(average(group,g=>gameGrade(g)[i])))
 const pts=a=>a.map((v,i)=>{const r=i*Math.PI*2/5;return [136+Math.sin(r)*v*8,126-Math.cos(r)*v*8].join(',')}).join(' ')
 let shape=[2,4,6,8,10].map(v=>'<polygon points="'+pts(labels.map(()=>v))+'" stroke="#424754" fill="none"/>').join('')
 if(prior.length)shape+='<polygon points="'+pts(avg(prior))+'" fill="none" stroke="#ccc" stroke-dasharray="3 4"/>'
 const vals=avg(list)
 shape+='<polygon points="'+pts(vals)+'" stroke="#ff9d74" fill="#ec69564d"/>'
 shape+=labels.map((l,i)=>'<text x="'+[136,230,200,70,42][i]+'" y="'+[24,96,226,226,96][i]+'" text-anchor="middle" fill="#f3f1fa" font-size="12">'+l+'<tspan x="'+[136,230,200,70,42][i]+'" dy="16" font-weight="700">'+vals[i]+'</tspan></text>').join('')
 return '<svg viewBox="0 0 272 248">'+shape+'</svg>'
}
async function statistics(){
 const demo=data.mode==='demo',real=await tempo.history(),all=demo?sampleStats():real.filter(g=>g.win!=null)
 const games=all.filter(g=>statsFilter===-1||db.roles[statsFilter]===g.role)
 const ratio=a=>a.length?Math.round(a.filter(g=>g.win).length/a.length*100):0
 const group=key=>{
  const groups=Object.groupBy(games,g=>g[key])
  return Object.entries(groups).sort((a,b)=>b[1].length-a[1].length).map(([k,a])=>{
   const hero=Object.values(db.heroes).find(h=>h.localized_name===k)
   return '<div class="leader"><b>'+(hero?'<img src="'+marker(hero.name)+'"> ':'')+escapeHTML(k)+'</b><span>'+a.length+'</span><span>'+ratio(a)+'%</span></div>'
  }).join('')
 }
 $('filters').replaceChildren()
 ;['Все роли',...db.roles].forEach((n,i)=>button('filters',n,()=>{statsFilter=i-1;statistics()},statsFilter===i-1?'active':''))
 txt('sampleNote',demo?'ДЕМО · 25 вымышленных игр. В историю не записаны.':'Завершённые матчи, записанные на этом компьютере')
 if(!games.length){txt('statsBody','Нет завершённых матчей. Включи демо, чтобы посмотреть пример.');return}
 const week=games.filter(g=>Date.now()-g.id<604800000),prior=games.filter(g=>Date.now()-g.id>=604800000&&Date.now()-g.id<1209600000)
 const goals=[['Победы',week.filter(g=>g.win).length,4],['Линия по цели',week.filter(g=>g.lane&&g.lane.lh>=g.lane.goal).length,3],['Игры с тренером',week.length,5]]
 const bars=games.slice(0,25).reverse().map(g=>{
  const v=calcScore(g),c=g.win?'#67d9a8':'#fa5c79'
  return '<div title="'+escapeHTML(g.hero)+' · '+v+'"><i style="background:'+c+';height:'+Math.max(1,Math.abs(v)/2)+'%;'+(v>=0?'bottom':'top')+':50%"></i><em style="background:'+c+'"></em></div>'
 }).join('')
 const wr=ratio(games)
 html('statsBody','<div><article><h3>Навыки</h3>'+radarChart(week.length?week:games,prior)+'<p>Шкала 0–10. Пунктир — предыдущие 7 дней, если есть данные.</p></article><article><h3>Цели за 7 дней</h3>'+goals.map(([n,v,t])=>n+' · '+v+' / '+t+'<div class="goalbar"><div style="width:'+Math.min(100,v/t*100)+'%"></div></div>').join('')+'</article></div><div><article class="performance"><h3>Оценка игры · '+games.length+' матчей</h3><p>От −100 до +100 &nbsp; · &nbsp; <span class="green">● Победа</span> &nbsp; <span class="red">● Поражение</span></p><div class="line"><div class="ring" style="background:conic-gradient(#67d9a8 '+wr+'%,#a7495a 0)"><b>'+wr+'%</b></div><div class="bars">'+bars+'</div></div></article><div class="layout"><article><h3>Роли</h3>'+group('role')+'</article><article><h3>Герои</h3>'+group('hero')+'</article></div><p>Оценка Tempo усредняет фарм, смерти за минуту, участие в убийствах, денаи и частоту отмеченных эпизодов. Это ориентир для сравнения своих игр.</p></div>')
}
