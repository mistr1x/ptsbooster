const {contextBridge,ipcRenderer:i}=require('electron')
contextBridge.exposeInMainWorld('tempo',{
 init:()=>i.invoke('init'),history:()=>i.invoke('history'),rank:o=>i.invoke('rank',o),ask:(q,id)=>i.invoke('ask',q,id),
 prefs:o=>i.send('prefs',o),action:k=>i.send('action',k),
 on:(k,fn)=>{if(['update','notice','audio','ended'].includes(k))i.on(k,(_,d)=>fn(d))}
})
