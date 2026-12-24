
use super::*;
fn wave(v:usize,volume:f32,i:usize)->Option<Vec<u8>>{
 let name=match v{3=>"denis",4=>"ruslan",_=>"irina"};
 let pcm=fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("voices/{name}{i}.pcm"))).ok()?;
 let rate:u32=if v==1{26901}else{22050};
 let count=pcm.len() as u32;
 let mut w=b"RIFF".to_vec();w.extend((count+36).to_le_bytes());w.extend(b"WAVEfmt ");w.extend(16u32.to_le_bytes());w.extend([1,0,1,0]);w.extend(rate.to_le_bytes());w.extend((rate*2).to_le_bytes());w.extend([2,0,16,0]);w.extend(b"data");w.extend(count.to_le_bytes());
 for x in pcm.chunks_exact(2){w.extend(((i16::from_le_bytes([x[0],x[1]])as f32*volume)as i16).to_le_bytes())}Some(w)
}
pub fn start(events:Sender<Event>,ctx:Context)->Sender<(usize,f32,String)>{
 let (tx,rx)=mpsc::channel::<(usize,f32,String)>();
 std::thread::spawn(move||{
 let lines:Vec<String>=serde_json::from_str(include_str!("../voices/lines.json")).unwrap();
 let mut playing:Option<Vec<u8>>=None;
 while let Ok(mut msg)=rx.recv(){for m in rx.try_iter(){msg=m}
 let (v,volume,s)=msg;
 if let Some(i)=lines.iter().position(|a|*a==s){if let Some(w)=wave(v,volume,i){
 // PlaySound keeps reading the buffer until playback stops or is replaced.
 unsafe{if windows_sys::Win32::Media::Audio::PlaySoundW(w.as_ptr().cast(),std::ptr::null_mut(),4|2|1)!=0{let rate=u32::from_le_bytes(w[28..32].try_into().unwrap());
 let end=Instant::now()+Duration::from_secs_f64((w.len()-44) as f64/rate as f64);
 let _=events.send(Event::Caption(s,end));ctx.request_repaint();playing=Some(w)}}}}
 }
 unsafe{windows_sys::Win32::Media::Audio::PlaySoundW(std::ptr::null(),std::ptr::null_mut(),0);}drop(playing)
 });tx
}
#[test]fn audio(){let lines:Vec<String>=serde_json::from_str(include_str!("../voices/lines.json")).unwrap();for v in [1,2,3,4]{for i in 0..lines.len(){let w=wave(v,0.5,i).unwrap();assert!(w.len()>5000&&w[44..].iter().any(|b|*b!=0))}}}
