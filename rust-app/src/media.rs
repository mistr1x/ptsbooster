use super::*;
use windows::{core::{Interface,Result},Media::Control::{GlobalSystemMediaTransportControlsSessionManager as Manager,GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,GlobalSystemMediaTransportControlsSessionMediaProperties as Properties}, Storage::Streams::DataReader,Win32::{Media::Audio::{*,Endpoints::IAudioMeterInformation},System::{Com::*,WinRT::*}}};

#[derive(Default,Clone)]
pub struct Track{
 pub title:String,pub artist:String,pub line:String,pub volume:Option<f32>,pub peaks:[f32;9],
 pub seconds:i32,pub duration:i32,pub progress:f32,pub playing:bool,pub cover:Option<std::sync::Arc<ColorImage>>,
}
pub struct Player{pub tx:Sender<i32>,pub state:std::sync::Arc<std::sync::Mutex<Track>>}
fn lyrics(text:&str)->Vec<(i64,String)>{
 let mut lines=vec![];
 for row in text.lines(){
 let mut rest=row.trim_start_matches('\u{feff}');
 let mut stamps=vec![];
 while let Some((tag,tail))=rest.strip_prefix('[').and_then(|v|v.split_once(']')){
 rest=tail;
 if let Some((m,s))=tag.split_once(':'){
 if let (Ok(m),Ok(s))=(m.parse::<u32>(),s.parse::<f64>()){
 if (0.0..60.).contains(&s){stamps.push(m as i64*60000+(s*1000.).round() as i64)}
 }}
 }
 for time in stamps{lines.push((time,rest.trim().to_owned()));}
 }
 lines.sort_by_key(|v|v.0);lines
}
fn read_lines(artist:&str,title:&str)->Vec<(i64,String)>{
 let dir=PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join("Music");
 for stem in [format!("{artist} - {title}"),title.to_owned()]{
 let clean:String=stem.chars().filter(|c|!r#"<>:"/\|?*"#.contains(*c)).collect();
 let p=dir.join(format!("{clean}.lrc"));
 if p.metadata().is_ok_and(|m|m.len()<512000){if let Ok(text)=fs::read_to_string(p){return lyrics(&text)}}
 }vec![]
}
fn cover(props:&Properties)->Result<Option<std::sync::Arc<ColorImage>>>{
 let stream=props.Thumbnail()?.OpenReadAsync()?.join()?;
 let size=stream.Size()?;
 if size==0||size>4000000{return Ok(None)}
 let reader=DataReader::CreateDataReader(&stream)?;
 let len=reader.LoadAsync(size as u32)?.join()?;
 let mut bytes=vec![0;len as usize];reader.ReadBytes(&mut bytes)?;
 Ok(image::load_from_memory(&bytes).ok().map(|img|{
 let img=img.thumbnail(96,96).to_rgba8();
 std::sync::Arc::new(ColorImage::from_rgba_unmultiplied([img.width()as _,img.height()as _],img.as_raw()))
 }))
}
fn mixer(app:&str)->Result<Vec<(ISimpleAudioVolume,Option<IAudioMeterInformation>)>>{
 use windows_sys::Win32::{System::Threading::*,Foundation::CloseHandle};
 let mut channels=vec![];
 unsafe{
 let devices:IMMDeviceEnumerator=CoCreateInstance(&MMDeviceEnumerator,None,CLSCTX_ALL)?;
 let device=devices.GetDefaultAudioEndpoint(eRender,eMultimedia)?;
 let sessions:IAudioSessionManager2=device.Activate(CLSCTX_ALL,None)?;
 let list=sessions.GetSessionEnumerator()?;
 for i in 0..list.GetCount()?{
 let Ok(s)=list.GetSession(i).and_then(|s|s.cast::<IAudioSessionControl2>())else{continue};
 let Ok(pid)=s.GetProcessId()else{continue};
 let handle=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,0,pid);
 if handle.is_null(){continue}
 let mut buf=[0u16;512];let mut len=512;
 let ok=QueryFullProcessImageNameW(handle,0,buf.as_mut_ptr(),&mut len);
 CloseHandle(handle);
 if ok==0{continue}
 let path=String::from_utf16_lossy(&buf[..len as usize]);
 let exe=Path::new(&path).file_stem().and_then(|x|x.to_str()).unwrap_or("").to_ascii_lowercase();
 let yandex=app.eq_ignore_ascii_case("ru.yandex.desktop.music")&&matches!(exe.to_lowercase().as_str(),"яндекс музыка"|"yandex music"|"yandexmusic");
 if !yandex&&(exe.len()<3||!app.to_ascii_lowercase().split(|c:char|!c.is_ascii_alphanumeric()).any(|x|x==exe)){continue}
 if let Ok(vol)=s.cast::<ISimpleAudioVolume>(){channels.push((vol,s.cast().ok()));}
 }
 }
 Ok(channels)
}
impl Player{
 pub fn start(preview:bool)->Self{
 let (tx,rx)=mpsc::channel::<i32>();let state=std::sync::Arc::new(std::sync::Mutex::new(Track::default()));
 let output=state.clone();
 if !preview{std::thread::spawn(move||{
 if unsafe{RoInitialize(RO_INIT_MULTITHREADED)}.is_err(){return}
 let Ok(manager)=Manager::RequestAsync().and_then(|v|v.join())else{return};
 let mut track=Track::default();let mut app=String::new();let mut lines=vec![];let mut audio:Vec<(ISimpleAudioVolume,Option<IAudioMeterInformation>)>=vec![];
 let mut tick=0u64;
 loop{
 let command=match rx.recv_timeout(Duration::from_millis(if track.playing{55}else{380})){
 Ok(c)=>Some(c),Err(mpsc::RecvTimeoutError::Disconnected)=>break,_=>None};
 let Ok(session)=manager.GetCurrentSession()else{*output.lock().unwrap()=Track::default();track=Track::default();tick=0;continue};
 let source=session.SourceAppUserModelId().map(|v|v.to_string()).unwrap_or_default();
 if app!=source{app=source;audio.clear();tick=0;track=Track::default();}
 if let Some(c)=command{
 let c=if c>=1000{rx.try_iter().last().unwrap_or(c)}else{c};
 match c{
 1=>{let _=session.TrySkipNextAsync().and_then(|a|a.join());},
 -1=>{let _=session.TrySkipPreviousAsync().and_then(|a|a.join());},
 1000..=1100=>{for (channel,_) in &audio{unsafe{let _=channel.SetMasterVolume((c-1000) as f32/100.,std::ptr::null());}}},
 _=>{}
 }
 if c.abs()==1{tick=0;}
 }
 if tick%16==0||!track.playing{
 track.playing=session.GetPlaybackInfo().and_then(|p|p.PlaybackStatus()).is_ok_and(|s|s==Status::Playing);
 if let Ok(props)=session.TryGetMediaPropertiesAsync().and_then(|a|a.join()){
 let title=props.Title().map(|v|v.to_string()).unwrap_or_default();
 let artist=props.Artist().map(|v|v.to_string()).unwrap_or_default();
 if title!=track.title||artist!=track.artist{
 track.title=title;track.artist=artist;track.cover=cover(&props).ok().flatten();
 lines=read_lines(&track.artist,&track.title);track.line.clear();track.progress=0.;tick=0;
 }
 }
 }
 if tick%85==0||audio.is_empty()&&tick%12==0{audio=mixer(&app).unwrap_or_default();}
 if tick%3==0{
 if let Ok(time)=session.GetTimelineProperties(){
 let mut pos=time.Position().map_or(0,|t|t.Duration/10000);
 let end=time.EndTime().map_or(0,|t|t.Duration/10000);
 if track.playing{if let Ok(at)=time.LastUpdatedTime(){let elapsed=now() as i64+11644473600000-at.UniversalTime/10000;
 if (0..86400000).contains(&elapsed){pos+=elapsed}}}
 track.seconds=(pos.max(0)/1000)as i32;track.duration=(end.max(0)/1000)as i32;
 track.progress=if end>0{(pos as f32/end as f32).clamp(0.,1.)}else{0.};
 track.line=lines.iter().rev().find(|v|v.0<=pos).map(|v|v.1.clone()).unwrap_or_default();
 }}
 track.volume=audio.first().and_then(|a|unsafe{a.0.GetMasterVolume().ok()});
 let peak=audio.iter().filter_map(|a|unsafe{a.1.as_ref()?.GetPeakValue().ok()}).fold(0f32,f32::max);
 track.peaks.rotate_left(1);track.peaks[8]=(peak*14.).sqrt().clamp(0.,1.);
 *output.lock().unwrap()=track.clone();tick+=1;
 }
 });}
 Self{tx,state}
 }
}
#[test]fn lrc_timing(){assert_eq!(lyrics("[00:02.30][01:01.5]A\n[00:01.02]B"),vec![(1020,"B".into()),(2300,"A".into()),(61500,"A".into())]);}
