const fs=require('fs'),path=require('path'),{execFile}=require('child_process'),run=require('util').promisify(execFile)
const heroes=require('./engine').heroes
const folder=path.join(__dirname,'assets/meta')
const slug=key=>heroes[key].localized_name.toLowerCase().replace(/['’]/g,'').replace(/[^a-z0-9]+/g,'-')
function parse(key,items,builds){
 const {load}=require('cheerio'),d=load(items),c=load(builds)
 const clean=e=>e.text().replace(/\s+/g,' ').trim()
 const section=($,name)=>$('h3').filter((i,n)=>clean($(n))===name).first().parent().parent()
 const rows=name=>section(d,name).find('div.truncate').toArray().map(el=>{
  const n=d(el),row=n.parent().parent(),p=clean(row).match(/[\d.]+%|–/g)||[]
  return {name:clean(n),tier:Number(clean(row).match(/Tier (\d+)/)?.[1])||0,share:p.at(-2),win:p.at(-1),icon:row.html()?.match(/items\/([a-z0-9_]+)\.png/)?.[1]}
 }).filter(x=>x.name&&x.share)
 const skills=[],talents=[],timings=[]
 section(c,'Skill order').find('div.grid').each((_,e)=>{
   const cells=c(e).children(),leaf=cells.first().find('*').toArray().filter(x=>!c(x).children().length&&clean(c(x))).map(x=>clean(c(x)))
   const levels=cells.slice(1).toArray().map(x=>Number(clean(c(x)))).filter(Boolean)
   if(leaf[2]&&levels.length)skills.push({hotkey:leaf[0],name:leaf[2],levels})
 })
 section(c,'Talents').find('div.grid').each((_,el)=>{
   const cells=c(el).children(),level=Number(clean(cells.eq(1)))
   if(!level)return
   const opts=[0,2].map(i=>{let s=clean(cells.eq(i));return {name:s.replace(/\s+\d+%$/,'').trim(),share:Number(s.match(/(\d+)%$/)?.[1])||0}})
   talents.push({level,opts})
 })
 section(c,'Item build').find('*').each((_,el)=>{
  const e=c(el)
  if(e.children().length||!/^\d+ min$/.test(clean(e)))return
  const k=e.parent().html().match(/items\/([a-z0-9_]+)\.png/)?.[1]
  if(k)timings.push({key:k,min:parseInt(clean(e))})
 })
 const patch=clean(d('main')).match(/patch (\d+\.\d+[a-z]?)/i)?.[1]
 const games=clean(d('main')).match(/([\d,]+) Divine\+ games, all positions/)?.[1]
 const result={key,slug:slug(key),games,patch,date:Date.now(),neutral:rows('Neutral items'),enchants:rows('Enchantments'),skills,talents,timings}
 if(!skills.length&&!result.neutral.length)throw Error('Нет данных')
 return result
}
function cached(key){
 try{return JSON.parse(fs.readFileSync(path.join(folder,slug(key)+'.json')))}catch{return null}
}
async function loadMeta(key){
 const old=cached(key)
 if(old&&Date.now()-old.date<86400000)return old
 const get=async page=>(await run('curl.exe',['--max-time','14','-fsSL','https://dotafuel.com/heroes/'+slug(key)+'/'+page],{maxBuffer:3000000,windowsHide:true})).stdout
 const parts=await Promise.all([get('items'),get('builds')])
 const m=parse(key,...parts)
 fs.mkdirSync(folder,{recursive:true});fs.writeFileSync(path.join(folder,m.slug+'.json'),JSON.stringify(m))
 return m
}
module.exports={loadMeta,cached,parse}
if(require.main===module)loadMeta('npc_dota_hero_'+process.argv[2]).then(m=>console.log(m.skills,m.talents.at(-1),m.neutral.slice(0,1),m.enchants.slice(0,1),m.timings,m.games))
