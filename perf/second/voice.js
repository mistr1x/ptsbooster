const os=require('os');os.setPriority(0,os.constants.priority.PRIORITY_BELOW_NORMAL)
const s=require('sherpa-onnx-node')
let v,current
process.on('message',({text,id,voice})=>{
 const model=({'Денис':'denis','Руслан':'ruslan'})[voice]||'irina'
 if(!v||model!==current){
  const name='ru_RU-'+model+'-medium',p=__dirname+'/runtime/vits-piper-'+name+'/'
  v=new s.OfflineTts({model:{vits:{model:p+name+'.onnx',tokens:p+'tokens.txt',dataDir:p+'espeak-ng-data',noiseScale:0.667,noiseScaleW:0.8,lengthScale:1},numThreads:1,provider:'cpu',debug:0},maxNumSentences:1,silenceScale:0.85})
  current=model
 }
 const a=v.generate({text,sid:0,speed:voice==='Аниме'?0.94:0.99})
 process.send({id,data:Buffer.from(a.samples.buffer).toString('base64'),rate:a.sampleRate})
})
