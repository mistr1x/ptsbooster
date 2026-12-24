// Only window geometry and foreground title. No access to Dota's process or input.
const k=require('koffi'),u=k.load('user32.dll')
const front=u.func('void * GetForegroundWindow()')
const title=u.func('int GetWindowTextW(void *, void *, int)')
const client=u.func('int GetClientRect(void *, void *)')
const origin=u.func('int ClientToScreen(void *, void *)')
module.exports=function(){
 const w=front(),b=Buffer.alloc(512),r=Buffer.alloc(16),p=Buffer.alloc(8)
 if(!w||!/^Dota 2(?:$| -)/i.test(b.toString('utf16le',0,title(w,b,256)*2)))return null
 if(!client(w,r)||!origin(w,p))return null
 return {x:p.readInt32LE(),y:p.readInt32LE(4),width:r.readInt32LE(8),height:r.readInt32LE(12)}
}
