let tierChoice=0,selected=new Set,guideKey='',levelChoice=0
function timeLabel(r){
 if(!r)return ''
 return '<span class="'+(r.actual!=null?'acquired':'')+'">'+(r.actual!=null?'✓ '+clock(r.actual):r.eta==null?'—':'≈ '+clock(r.eta))+'</span>'
}
function guidance({s,meta:m,metaLoading,prefs}){
 const empty=metaLoading?'Загружаю статистику…':'Нет данных по герою'
 if(!s||!m||m.key!==s.me.key)return {skill:s?empty:'Ждём героя',talent:'',neutral:'',tier:1}
 const lvl=s.level||1
 const rows=m.skills.flatMap((v,i)=>v.levels.map((l,j)=>({...v,l,j,i}))).sort((a,b)=>a.l-b.l)
 const has=v=>{
  const name=v.name.toLowerCase().replace(/[^a-z0-9]/g,'')
  const ability=s.trained?.find(a=>a.key.replaceAll('_','').endsWith(name))
  return ability?ability.level>v.j:v.l<lvl
 }
 const next=rows.find(v=>!has(v)&&v.l>=Math.min(lvl,18)-3)||rows.find(v=>v.l>lvl)
 const skill=next?'Ур. '+next.l+' · '+next.hotkey+'  '+next.name:'Порядок завершён'
 const tal=m.talents.slice().reverse().find(x=>!s.talentTaken?.[[10,15,20,25].indexOf(x.level)])
 const opt=tal?.opts.slice().sort((a,b)=>b.share-a.share)[0]
 const talent=opt?'Талант '+tal.level+' · '+opt.name+' ('+opt.share+'% выборов)':''
 const choices=prefs.choices?.key===m.key?prefs.choices:{}
 const tier=choices.tier||([0,900,1500,2100,3000].filter(t=>s.t>=t).length||1)
 const weights=s.response?.neutral||{}
 const score=v=>(weights[v.icon]?.score||0)+(parseFloat(v.share)||0)/100
 const order=rows=>{const marked=rows.filter(v=>choices.selected?.includes(v.icon));return (marked.length?marked:rows.slice()).sort((a,b)=>score(b)-score(a))}
 const best=order(m.neutral.filter(v=>v.tier===tier))[0],charm=order(m.enchants)[0]
 const label=v=>v?v.name+' '+(v.win||'—'):''
 const reason=[...new Set([best,charm].map(v=>weights[v?.icon]?.why[0]).filter(Boolean))].join(' · ')
 return {skill,talent,tier,reason,neutral:[label(best),label(charm)].filter(Boolean).join(' · '),rows}
}
function showGuide(d){
 const {s,meta:m}=d
 if(!s||!m||m.key!==s.me.key){txt('guideBody',guidance(d).skill);return}
 if(guideKey!==m.key){guideKey=m.key;levelChoice=0;const v=d.prefs.choices?.key===m.key?d.prefs.choices:{};tierChoice=v.tier||0;selected=new Set(v.selected||[])}
 const g=guidance(d),e=escapeHTML,level=levelChoice||s.level
 const row=(v)=>'<button data-option="'+e(v.icon)+'" class="choice '+(selected.has(v.icon)?'active':'')+'"><b>'+e(v.name)+'</b><span>'+e(v.share)+' выб.</span><strong>'+e(v.win||'—')+' WR</strong></button>'
 const talent=m.talents.slice().reverse().map(v=>'<div class="tal"><b>'+v.level+'</b>'+v.opts.map(k=>'<div class="'+(k.share===Math.max(...v.opts.map(o=>o.share))?'best':'')+'">'+e(k.name)+' · '+k.share+'%</div>').join('')+'</div>').join('')
 const line=g.rows.map(v=>'<button title="'+e(v.name)+'" data-lvl="'+v.l+'" class="'+(level===v.l?'active':'')+'">'+v.l+'<br>'+e(v.hotkey)+'</button>').join('')
 const pick=g.rows.find(v=>v.l===level)
 const table='<div class="layout"><div><h3>Артефакты</h3>'+m.neutral.filter(v=>v.tier===g.tier).map(row).join('')+'</div><div><h3>Чары</h3>'+m.enchants.map(row).join('')+'</div></div>'
 const bench=m.timings.map(t=>'<span>'+e(db.items[t.key]||t.key.replaceAll('_',' '))+' · '+t.min+' мин</span>').join('')
 html('guideBody','<small>DOTAFUEL · '+e(m.patch||'')+' · DIVINE+ · '+e(m.games||'—')+' ИГР В ТАБЛИЦЕ ПРЕДМЕТОВ</small><h2>'+e(s.hero)+' · '+e(g.skill)+'</h2><p>Популярный порядок. Нажми уровень, чтобы посмотреть способность.</p><div class="steps">'+line+'</div><p>'+(pick?e(pick.name)+' · уровень способности '+(pick.j+1):'На этом уровне нет записи')+'</p><h3>Таланты · частота выбора</h3>'+talent+'<h3>Ориентиры покупок</h3><div class="bench">'+bench+'</div><h3>Нейтральные предметы</h3><p>Отметь доступные варианты. Рекомендация с учётом состава — '+e(g.neutral||'нет данных')+' '+e(g.reason||'по частоте выбора')+'. WR — винрейт в играх с этим вариантом отдельно. Для сочетаний и персонального прогноза данных нет.</p><div class="steps">'+[1,2,3,4,5].map(i=>'<button data-tier="'+i+'" class="'+(i===g.tier?'active':'')+'">Тир '+i+'</button>').join('')+'<button data-tier="0">Сбросить</button></div>'+table+'<p>Показаны варианты, для которых есть статистика. Число игр для каждого варианта не опубликовано. Данные от '+new Date(m.date).toLocaleDateString()+' · dotafuel.com/heroes/'+e(m.slug)+'</p>')
}
function guideClick(ev){
 const el=ev.target.closest('button')
 if(!el)return
 if(el.dataset.tier!==undefined){tierChoice=+el.dataset.tier;selected.clear()}
 if(el.dataset.lvl)levelChoice=+el.dataset.lvl
 const v=el.dataset.option
 if(v){if(selected.has(v))selected.delete(v);else selected.add(v)}
 data.prefs.choices={key:guideKey,tier:tierChoice,selected:[...selected]};tempo.prefs({choices:data.prefs.choices});showGuide(data)
}
$('guideBody')?.addEventListener('click',guideClick)
function renderIssues(s){
 const issues=s.issues||[],e=escapeHTML
 const main=s.mainIssue||issues.length&&{title:issues[0].title,count:1,issue:issues[0]}
 $('mistakes').innerHTML='<small>РАЗБОР · '+e(s.hero)+'</small><h2>Эпизоды для проверки · '+issues.length+'</h2>'+(main?'<div class="mainIssue"><small>ГЛАВНЫЙ ЭПИЗОД</small><h3>'+e(main.title)+(main.count>1?' · '+main.count+' раза':'')+'</h3><p>'+e(main.issue.reason)+'</p><strong>'+e(main.issue.action)+'</strong></div>':'')+'<div class="steps" id="moments"></div><div id="episode"></div><div class="bench">'+(s.times||[]).filter(v=>v.actual!=null).map(v=>'<span>'+e(v.name)+' · '+clock(v.actual)+'</span>').join('')+'</div>'
 function choose(n){
  const v=issues[n],f=v.frame
  $('episode').innerHTML='<div class="layout"><div><h2>'+e(v.title)+'</h2><p>'+e(v.reason)+'</p><h3>'+e(v.action)+'</h3><p>Снимок '+clock(f.t)+' · золотая линия — последние перемещения. Это разбор по GSI, без видеоповтора.</p></div><div id="replay"></div></div>'
  radar({...s,...f,trail:v.trail,spots:[],path:[],wards:[],gank:null},{missing:true},false,'replay')
  ;[...$('moments').children].forEach((x,i)=>x.classList.toggle('active',n===i))
 }
 issues.forEach((v,i)=>button('moments',clock(v.t)+' · '+v.title,()=>choose(i)))
 if(issues.length)choose(Math.max(0,issues.indexOf(main.issue)))
 else txt('episode','Пока нет эпизодов с достаточными данными.')
}
