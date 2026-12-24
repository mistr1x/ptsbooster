const widgets=[...document.querySelectorAll('.widget')]
let lastLayout='',edit=false,layout={},drag,options={},active='panel'
function renderLayout(skipGeometry=false){
 if(!skipGeometry)
 for(const w of widgets){
  const k=w.id,b=layout[k]||{},scale=(b.scale??(k==='radar'?100:options.scale||100))/100
  w.style.opacity=Math.max(edit?.35:0,(100-(b.fade??(k==='radar'?0:100-options.alpha)))/100)
  w.style.transform='scale('+scale+')'
  w.style.transformOrigin=b.x!=null?'top left':k==='radar'?'bottom '+(options.side==='Слева'?'left':'right'):'top right'
  if(b.x!=null)Object.assign(w.style,{left:Math.max(0,Math.min(innerWidth-w.offsetWidth*scale,b.x*innerWidth))+'px',right:'auto',bottom:'auto',top:Math.max(0,Math.min(innerHeight-w.offsetHeight*scale,b.y*innerHeight))+'px'})
  else if(k!=='radar'){
   w.style.left='';w.style.right='';w.style.top=k==='panel'?options.top+'vh':''
  }else w.style.top=''
  w.classList.toggle('picked',edit&&active===k)
  w.classList.toggle('disabled',!!b.hide&&!edit)
 }
 for(const [k,selector] of [['markers','.missing'],['paths','.track,.pin:not(.ward):not(.suggest)'],['vision','.ward,.suggest']]){
  const b=layout[k]||{}
  document.querySelectorAll('#radar '+selector).forEach(w=>{
    w.style.opacity=b.hide?0:(100-(b.fade||0))/100*Number(w.dataset.layer??1)
    if(!w.classList.contains('track'))w.style.scale=(b.scale||100)/100
  })
 }
}
function select(k){
 active=k;$('target').value=k
 const b=layout[k]||{}
 $('opacity').value=b.fade??(widgets.slice(1).some(w=>w.id===k)?100-options.alpha:0)
 $('zoom').value=b.scale||100;$('hide').checked=!!b.hide;renderLayout()
}
for(const [id,n] of [...widgets.map(w=>[w.id,w.dataset.name]),['markers','Иконки врагов'],['paths','Маршрут'],['vision','Варды']])$('target').add(new Option(n,id))
$('target').onchange=e=>select(e.target.value)
function persist(){tempo.prefs({layout:structuredClone(layout)})}
for(const [id,prop] of [['opacity','fade'],['zoom','scale'],['hide','hide']]){
 $(id).oninput=e=>{(layout[active]??={})[prop]=id==='hide'?e.target.checked:+e.target.value;renderLayout()}
 $(id).onchange=persist
}
for(const w of widgets)w.onpointerdown=e=>{
 if(!edit)return
 select(w.id);const r=w.getBoundingClientRect()
 drag={k:w.id,x:e.clientX-r.left,y:e.clientY-r.top}
 w.setPointerCapture(e.pointerId)
}
window.onpointermove=e=>{
 if(!drag)return
 const b=layout[drag.k]??={}
 b.x=(e.clientX-drag.x)/innerWidth;b.y=(e.clientY-drag.y)/innerHeight
 renderLayout()
}
window.onpointerup=window.onpointercancel=()=>{if(drag){drag=null;persist()}}
$('reset').onclick=()=>{layout={};select(active);persist()}
$('close').onclick=()=>{persist();tempo.action('edit')}
window.onkeydown=e=>{if(edit&&e.key==='Escape')$('close').click()}
tempo.on('update',async d=>{
 await ready
 const {s,advice,prefs,mode,draft,editing}=d
 options=prefs
 if(!edit||!editing)layout=prefs.layout||{}
 const began=!edit&&editing
 edit=editing;$('editor').hidden=!edit;document.body.classList.toggle('editing',edit)
 radar(s,prefs,true)
 const g=guidance(d),buy=s?.buy
 html('lineCard',laneCard(s?.lane||{lh:49,dn:6,deaths:0},s?.benchmark||{lh:60,dn:8,deaths:1},s?.source||'пример'))
 const display={lineCard:s?.lane&&s.t<625,panel:s||draft,shop:s&&!prefs.compact,enemy:s&&prefs.mapLabels&&prefs.missing&&s.missing.length,level:s&&prefs.showGuide&&d.meta,neutrals:s&&prefs.showStats&&g.neutral,radar:s}
 for(const w of widgets)w.hidden=!edit&&!display[w.id]
 txt('kind',draft?'ДРАФТ':(mode==='demo'?'ДЕМО · ':advice?.ai?'ИИ · ':'')+(advice?.kind||'Тренер').toUpperCase())
 txt('why',advice?.why||'');$('panel').classList.toggle('urgent',!!advice?.urgent)
 $('panel').classList.toggle('laning',!!advice?.lane)
 txt('clock',s?clock(s.t):'00:00')
 txt('tip',draft?draft.options.map(p=>db.heroes[p.key].localized_name).join(' · '):advice?.text||'Здесь появится совет по матчу.')
 html('gold',buy?item(buy.key)+'<b>'+escapeHTML(buy.name)+'</b><span class="grow"></span><span class="coin">'+(buy.left?'ещё '+buy.left+' ◈':'готово')+'</span>':'План покупок')
 $('gold').title=s?.response?.why?.[buy?.key]||'';txt('slotReason',($('gold').title||'').split(', ')[0]);html('times',(s?.times||[]).filter(v=>v.actual==null).slice(0,5).map(v=>'<div class="timed">'+item(v.key)+timeLabel(v)+'</div>').join(''))
 if(edit&&!$('lost').textContent)txt('lost','Враг пропал · 8 с')
 txt('skill',g.skill);txt('talent',g.talent)
 txt('tier','ТИР '+g.tier+' · WR ОТДЕЛЬНО');txt('neutral',[g.neutral||'Предмет и чары',g.reason].filter(Boolean).join(' · '))
 if(began)select(active)
 const signature=JSON.stringify([innerWidth,innerHeight,prefs.layout,prefs.alpha,prefs.scale,prefs.top,prefs.size,prefs.x,prefs.y,prefs.side,widgets.map(w=>w.hidden),edit])
 renderLayout(!edit&&lastLayout===signature)
 lastLayout=signature
})
