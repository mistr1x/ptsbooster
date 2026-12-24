const fs=require('fs'), {execFile}=require('child_process'),run=require('util').promisify(execFile)
const queue=Object.values(require('./assets/heroes.json')).map(h=>h.name.slice(14))
async function worker(){while(queue.length){let k=queue.pop();try{await run('curl.exe',['-fsSL','--retry','1','--max-time','20','https://cdn.cloudflare.steamstatic.com/apps/dota2/images/dota_react/heroes/icons/'+k+'.png','-o','assets/markers/'+k+'.png'])}catch{console.log(k)}}}
Promise.all(Array.from({length:6},worker))

