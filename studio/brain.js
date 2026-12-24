const {execFile}=require('node:child_process'),path=require('path')
const exe=path.join(__dirname,'runtime/llama/llama-completion.exe')
const model=path.join(__dirname,'runtime/qwen.gguf')
const book=require('./assets/knowledge.json')
const {heroes}=require('./engine')
function facts(s,q){
 const keys=[s.me.key,...s.scout?.roster||[]]
 const text=q.toLowerCase()
 const skill=Object.entries(book).flatMap(([k,v])=>v.abilities.filter(a=>a.name?.length>3&&text.includes(a.name.toLowerCase())).map(a=>[k,a]))[0]
 if(skill&&!keys.includes(skill[0]))keys.push(skill[0])
 const known=Object.keys(book).find(k=>text.includes(heroes[k].localized_name.toLowerCase()))
 if(known&&!keys.includes(known))keys.push(known)
 const info=keys.map(k=>heroes[k].localized_name+': дальность '+book[k].range+', скорость '+book[k].speed+', '+book[k].abilities.map(v=>v.name).join(', ')).join('; ')
 const details=skill?skill[1].desc+' Мана: '+skill[1].mana.join('/')+' КД: '+skill[1].cd.join('/'):''
 return 'Базовые характеристики: '+info+' '+details+' Текущая мана и перезарядки врагов неизвестны.'
}
function context(s){
 const tip=s.advice?.lane?'На линии сейчас: '+s.advice.text+' '+s.advice.why:''
 return [s.hero,s.role,tip,...(s.scout?.lane||[]).map(x=>'На линии '+x.name+'. '+x.edge+' '+x.rule),'минута '+Math.floor(s.t/60),'уровень '+s.level,'здоровье '+s.hp+'%','мана '+s.mp+'%','добиваний '+s.lh,'K/D/A '+s.kda.join('/'),'золото '+s.gold,'GPM '+s.gpm,'пропали '+s.missing.length,'следующая покупка '+(s.buy?.name||'нет'),s.lane?'цель на 10 минуте '+s.lane.goal+', факт '+s.lane.lh:''].join(', ')
}
function ask(s,question){
 const pick=!question
 const prompt='<|im_start|>system\nТы тренер Dota 2. '+(pick?'Выбери одно наиболее полезное действие по данным игрока. Ответь только номером варианта.':'Ответь по-русски в двух коротких предложениях. Назови конкретное действие и причину. Используй только известные данные. Не придумывай события.')+'<|im_end|>\n<|im_start|>user\n'+context(s)+'\n'+(pick?'':facts(s,question)+'\n')+(pick?s.list.map((x,i)=>i+1+'. '+x.text).join('\n'):('События: '+s.events.filter(e=>e.kind!=='Темп').slice(0,6).map(e=>Math.floor(e.t/60)+' мин '+e.text).join('; ')+' Вопрос: '+question).replace(/[<>]/g,'').slice(-850))+' /no_think<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n'
 const args=['-m',model,'-c','2048','-t','2','-n',pick?'2':'144','--temp','0.2','--no-display-prompt','-no-cnv','-p',prompt]
 if(pick)args.push('--grammar','root ::= [1-'+s.list.length+']')
 return new Promise((resolve,reject)=>execFile(exe,args,{windowsHide:true,timeout:45000,encoding:'utf8'},(err,out)=>{
  if(err)return reject(new Error('Qwen недоступна. Проверьте файлы в runtime.'))
  const a=out.split('[end of text]')[0].replace(/<\|.*?\|>/g,'').trim()
  if(pick&&!s.list[+a-1]||!a)return reject(new Error('Модель не вернула ответ'))
  resolve(pick?s.list[+a-1]:a)
 }))
}
module.exports={ask}
