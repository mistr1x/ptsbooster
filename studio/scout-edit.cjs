const fs=require('fs');const edit=(n,f)=>fs.writeFileSync(n,f(fs.readFileSync(n,'utf8')))
edit('engine.js',s=>"const {Scout}=require('./tactics')\n"+s.replace("constructor(){this.analyst","constructor(){this.scout=new Scout;this.analyst")
.replace("const advice=list[0]",`const scout=this.scout.read({me,h,visible,missing,t,d})
  if(o.safety!==false&&scout.alert)list.unshift(scout.alert)
  else if(t<660&&scout.lane.length&&!list[0].urgent&&h.alive&&hp>50){
   const lane=scout.lane[Math.floor(Math.max(t,0)/20)%scout.lane.length]
   list.unshift({kind:'Линия · '+lane.name,text:Math.floor(Math.max(t,0)/40)%2?lane.rule:lane.edge,urgent:false})
  }
  const advice=list[0]`)
.replace("const result={times","const result={scout,times"))
edit('main.js',s=>s.replace("let prefs={rank:", "let prefs={safety:true,forecast:true,showDeaths:true,mapLabels:true,ghostAlpha:100,routeAlpha:87,wardAlpha:95,forecastAlpha:85,rank:")
.replace("     draft=null\n     lastTime","     if(draft)d.enemyPicks=draft.enemy\n     draft=null\n     lastTime")
.replace("choice.text!==said&&now-(speechTimes.get(choice.text)||0)>45000&&now-spoke>(choice.urgent?4500:20000)","(choice.text!==said||choice.urgent)&&now-(speechTimes.get(choice.text)||0)>(choice===s.scout.alert?13000:45000)&&now-spoke>(choice===s.scout.alert?1200:choice.urgent?4500:20000)")
.replace("()=>({prefs,ranks,heroes", "()=>({book:require('./assets/knowledge.json'),prefs,ranks,heroes"))
edit('common.js',s=>s.replace("const lost=o.missing?s.missing:[]",`if(o.forecast&&s.scout?.end&&target==='radar'){
  const dest=s.scout.end,c=s.scout.risk?'#ff4461':'#88ebfa'
  out+='<svg class="forecast" viewBox="0 0 100 100"><line x1="'+x(s.me)+'" y1="'+y(s.me)+'" x2="'+x(dest)+'" y2="'+y(dest)+'" stroke="'+c+'" stroke-width="1" stroke-dasharray="1 0.6"/><circle cx="'+x(dest)+'" cy="'+y(dest)+'" r="1.2" fill="'+c+'"/></svg>'
 }
 const lost=o.missing?s.missing.filter(v=>!v.dead||o.showDeaths!==false):[]`)
.replace("if(target==='radar')txt('lost',lost.map",`if(target==='radar'){
  for(const [selector,alpha] of [['.missing',o.ghostAlpha],['.track,.pin:not(.ward):not(.suggest):not(.gank)',o.routeAlpha],['.ward,.suggest',o.wardAlpha],['.forecast',o.forecastAlpha]]){
   map.querySelectorAll(selector).forEach(el=>{el.dataset.layer=String((alpha??100)/100);el.style.opacity=el.dataset.layer})
  }
 }
 if(target==='radar')txt('lost',lost.map`).replace("if(o.wards&&o.suggest)","if(o.suggest)"))
edit('hud.js',s=>s.replace("w.style.opacity=b.hide?0:(100-(b.fade||0))/100","w.style.opacity=b.hide?0:(100-(b.fade||0))/100*Number(w.dataset.layer??1)")
.replace("enemy:s&&prefs.missing","enemy:s&&prefs.mapLabels&&prefs.missing")
.replace("txt('clock',s?", "txt('why',advice?.why||'');$('panel').classList.toggle('urgent',!!advice?.urgent)\n txt('clock',s?"))
edit('hud.html',s=>s.replace('<h3 id="tip"></h3>','<h3 id="tip"></h3><div id="why"></div>'))
edit('index.html',s=>s.replace('<article id="hints">','<article id="matchup"></article><article id="hints">')
.replace('<div id="adjust"></div>', '<div id="adjust"></div><h3>Слои миникарты</h3><div id="layers"></div>'))
edit('ui.js',s=>s.replace("control('switches','missing'",`control('switches','safety','Предупреждения об опасности')
 control('layers','forecast','Направление движения')
 control('layers','showDeaths','Погибшие герои')
 control('layers','mapLabels','Список пропавших')
 control('layers','ghostAlpha','Враги, %','0 100 1')
 control('layers','routeAlpha','Маршрут, %','0 100 1')
 control('layers','wardAlpha','Обзор, %','0 100 1')
 control('layers','forecastAlpha','Путь, %','0 100 1')
 control('switches','missing'`)
.replace("txt('detail',s?s.spells", "drawScout(s);txt('detail',advice?.why|| (s?s.spells").replace("Показать или скрыть оверлей')","Показать или скрыть оверлей'))")
+`
let scoutSelection=''
function drawScout(s){
 const info=s?.scout,rows=info?.lane||[]
 const key=scoutSelection||rows[0]?.key||info?.roster[0]
 const known=db.book[key]
 const vs=rows.map(x=>'<div class="event"><img width="24" src="'+marker(x.key)+'"><div><b>'+escapeHTML(x.name)+'</b><p>'+escapeHTML(x.edge)+' '+escapeHTML(x.rule)+'</p></div></div>').join('')
 const keys=[...new Set([...(info?.roster||[]),...Object.keys(db.book)])]
 const detail=known?known.abilities.map(a=>'<details><summary>'+escapeHTML(a.name)+' · мана '+(a.mana?.join('/')||'—')+' · КД '+(a.cd?.join('/')||'—')+'</summary><p>'+escapeHTML(a.desc||'')+'</p></details>').join(''):''
 const token=[s?.id,key,rows.map(r=>r.key).join(),info?.roster.join()].join('|')
 if($('matchup').dataset.token===token)return
 $('matchup').dataset.token=token
 html('matchup','<small>СОПЕРНИКИ НА ЛИНИИ</small>'+(vs||'<p>Пока нет наблюдений за соперником на линии.</p>')+'<select id="inspect"><option value="">Авто · по обзору</option>'+keys.map(k=>'<option value="'+k+'" '+(scoutSelection===k?'selected':'')+'>'+(info?.roster.includes(k)?'◆ ':'')+escapeHTML(db.heroes[k].localized_name)+'</option>').join('')+'</select>'+(known?'<p>'+escapeHTML(db.heroes[key].localized_name)+' · базовые значения, без предметов</p>'+detail:''))
 $('inspect').onchange=e=>{scoutSelection=e.target.value;drawScout(data.s)}
}
`)
edit('extra.css',s=>s+'\n.forecast{position:absolute;inset:0;width:100%;height:100%;pointer-events:none}.panel.urgent{border-color:#ff5b6d;background:linear-gradient(115deg,#51192bf7,#21151df5)}#why{font-size:12px;color:#ffccad}#why:not(:empty){margin-top:5px}#matchup select{width:100%;margin-top:10px}summary{cursor:pointer;padding:7px 0;color:#ddd9ee}#matchup .event{align-items:flex-start}#matchup .event p{margin:4px 0}\n')

