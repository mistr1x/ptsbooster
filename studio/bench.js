const fs=require('fs'),run=require('util').promisify(require('child_process').execFile)
async function get(k){return JSON.parse((await run('curl.exe',['-fsSL','--max-time','10','https://api.opendota.com/api/'+k],{maxBuffer:10e6,windowsHide:true})).stdout)}
async function main(){
 const ids=await get('parsedMatches'),r={},used=[]
 for(const {match_id} of ids.slice(0,55)){
  await new Promise(res=>setTimeout(res,1400))
  try{
   const a=await get('matches/'+match_id)
   if(a.lobby_type!==7||a.duration<720)continue
   let count=0
   for(const p of a.players){
    const rank=Math.floor(p.rank_tier/10),idx=p.times?.indexOf(600)
    if(!(rank>=1&&rank<=8&&idx>=0&&p.lh_t?.[idx]!=null&&p.dn_t?.[idx]!=null&&[1,2,3].includes(p.lane_role)))continue
    const peers=a.players.filter(x=>x.isRadiant===p.isRadiant&&x.lane_role===p.lane_role).sort((a,b)=>b.lh_t[idx]-a.lh_t[idx])
    if(peers.length>2||p.lane_role===2&&peers.length!==1)continue
    const core=peers[0]===p,role=p.lane_role===2?1:p.lane_role===1?core?0:4:core?2:3
    const k=rank+'-'+role,v=r[k]??={n:0,lh:0,dn:0,deaths:0}
    const deaths=p.deaths_log?.filter(x=>x.time<=600).length
    if(deaths==null)continue
    v.n++;v.lh+=p.lh_t[idx];v.dn+=p.dn_t[idx];v.deaths+=deaths;count++
   }
   if(count)used.push(match_id)
   fs.writeFileSync('assets/ranks.json',JSON.stringify({date:Date.now(),used,r}))
  }catch(e){if(e.message.includes('429'))break}
 }
 console.log(used.length,Object.keys(r).length)
}
main()
