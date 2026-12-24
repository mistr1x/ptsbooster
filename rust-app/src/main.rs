#![windows_subsystem="windows"]
#![recursion_limit="256"]
mod media;mod capture;mod vision;mod lane;mod game;mod services;mod voice;mod ui;
use game::*;
use eframe::egui::{self,*};
use serde_json::{Value as V,json};
use std::{path::{Path,PathBuf},time::{Instant,Duration},sync::mpsc::{self,Receiver,Sender},collections::{HashMap,BTreeSet},fs};
fn root()->PathBuf{Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("studio")}
fn data()->PathBuf{PathBuf::from(std::env::var_os("APPDATA").unwrap()).join("Tempo Rust")}
fn now()->u64{std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis()as u64}
fn load(p:&Path)->V{fs::read(p).ok().and_then(|b|serde_json::from_slice(&b).ok()).unwrap_or_default()}
fn save(k:&str,v:&impl serde::Serialize)->bool{
 let path=data().join(k);let tmp=path.with_extension("tmp");
 serde_json::to_vec(v).ok().is_some_and(|bytes|fs::write(&tmp,bytes).is_ok()&&fs::rename(tmp,path).is_ok())
}
#[derive(serde::Serialize,serde::Deserialize,Clone,PartialEq)]
#[serde(default)]
struct HudLayout{glass:f32,blur:bool,pos:[Option<[f32;2]>;8],opacity:[f32;8],scale:[f32;8],show:[bool;8],history:bool}
impl Default for HudLayout{fn default()->Self{Self{glass:0.87,blur:true,pos:[None;8],opacity:[1.;8],scale:[1.;8],show:[true;8],history:true}}}
#[derive(serde::Serialize,serde::Deserialize,Clone,PartialEq)]
#[serde(default)]
struct Settings{
 layout:HudLayout,
 auto:bool,role:usize,goal:i32,rank:usize,tier:i32,voice:usize,volume:f32,vision:bool,bar:usize,safety:bool,hud:bool,right:bool,
 layers:[bool;5],alpha:[f32;5],pos:[[f32;2];6],opacity:[f32;6],scale:[f32;6],show:[bool;6],pool:BTreeSet<String>,build:Vec<String>,options:BTreeSet<String>,account:String
}
impl Default for Settings{fn default()->Self{Self{layout:HudLayout::default(),auto:true,role:0,goal:0,rank:0,tier:0,voice:1,volume:0.45,vision:true,bar:0,safety:true,hud:false,right:false,layers:[true;5],alpha:[1.,0.9,0.8,0.8,1.],pos:[[0.78,0.11],[0.78,0.25],[0.78,0.41],[0.78,0.53],[0.02,0.15],[0.,0.74]],opacity:[0.96;6],scale:[1.;6],show:[true;6],pool:Default::default(),build:vec![],options:Default::default(),account:String::new()}}}
fn foreground(previous:Option<Rect>)->Option<Rect>{
 use windows_sys::Win32::{UI::WindowsAndMessaging::*,Foundation::*,Graphics::Gdi::*};
 unsafe{let w=GetForegroundWindow();let mut b=[0;160];let len=GetWindowTextW(w,b.as_mut_ptr(),160);let title=String::from_utf16_lossy(&b[..len as usize]);if title=="Tempo Island"{
 let mut pid=0;GetWindowThreadProcessId(w,&mut pid);
 if pid==std::process::id(){return previous}
 }
 if title!="Dota 2"&&!title.starts_with("Dota 2 -"){return None}
 let mut r:RECT=std::mem::zeroed();let mut p:POINT=std::mem::zeroed();if GetClientRect(w,&mut r)==0||ClientToScreen(w,&mut p)==0||r.right<400{return None}
 Some(Rect::from_min_size(pos2(p.x as _,p.y as _),vec2(r.right as _,r.bottom as _)))}
}
enum Event{Caption(String,Instant),Chat(String),Meta(String,Option<V>),Stratz(Result<V,String>),Hot(i32)}
struct App{
 expanded:bool,player:media::Player,cover_key:String,
 clip_rects:Vec<Rect>,last_clip:(usize,Vec<[i32;4]>),
 db:Db,game:Game,o:Settings,rx:Option<Receiver<V>>,tx:Sender<Event>,ev:Receiver<Event>,caption:Option<(String,Instant)>,speech:Sender<(usize,f32,String)>,glass:std::sync::Arc<std::sync::Mutex<Option<ColorImage>>>,screen:(mpsc::SyncSender<(String,usize,bool)>,std::sync::Arc<std::sync::Mutex<(Instant,V)>>),
 page:usize,demo:bool,editing:bool,active:usize,history:Vec<V>,record:usize,issue:usize,last:Instant,said:String,spoken:Instant,saved:Instant,
 textures:HashMap<String,TextureHandle>,status:String,search:String,hero_filter:String,hero_selected:String,group:usize,query:String,chat:Vec<String>,thinking:bool,token:String,remote:V,requested:String,online:bool,filter:usize,game_rect:Option<Rect>,prev_voice:usize,preview:bool,notice:String
}
impl App{
 fn new(cc:&eframe::CreationContext)->Self{
 ui::style(&cc.egui_ctx);
 let _=fs::create_dir_all(data());
 let (tx,ev)=mpsc::channel();let shortcut=tx.clone();let ctx=cc.egui_ctx.clone();
 let preview=std::env::args().any(|a|a=="--preview");
 if !preview{std::thread::spawn(move||unsafe{
 use windows_sys::Win32::UI::{Input::KeyboardAndMouse::*,WindowsAndMessaging::*};
 for id in [69,84,86]{RegisterHotKey(std::ptr::null_mut(),id,MOD_ALT|MOD_SHIFT|MOD_NOREPEAT,id as u32);}
 let mut msg:MSG=std::mem::zeroed();while GetMessageW(&mut msg,std::ptr::null_mut(),0,0)>0{if msg.message==WM_HOTKEY{let _=shortcut.send(Event::Hot(msg.wParam as i32));ctx.request_repaint()}}
 });}
 let mut db=Db::load();
 for (k,v) in load(&data().join("guides.json")).as_object().into_iter().flatten(){if !db.heroes[k].is_null(){db.meta[k]=v.clone()}}
 let mut history=load(&data().join("matches.json"));if !history.is_array(){history=load(&data().parent().unwrap().join("tempo-studio/records.json"))}
 let saved=load(&data().join("settings.json"));
 let legacy=saved["layout"].is_null();
 let mut o:Settings=serde_json::from_value(saved).unwrap_or_default();
 if legacy{o.layout.show[..6].copy_from_slice(&o.show);o.layout.opacity[..6].copy_from_slice(&o.opacity);}
 // Keep the user’s saved HUD toggle when updating the desktop executable.
 o.role=o.role.min(4);o.voice=o.voice.min(4);o.rank=o.rank.min(8);
 let glass=std::sync::Arc::new(std::sync::Mutex::new(None));let shortcut_tx=tx.clone();let mut app=Self{expanded:false,player:media::Player::start(preview),cover_key:String::new(),clip_rects:vec![],last_clip:Default::default(),db,game:Game::default(),o,rx:None,tx,ev,caption:None,speech:voice::start(shortcut_tx,cc.egui_ctx.clone()),screen:vision::start(glass.clone()),glass,page:0,demo:false,editing:false,active:0,history:history.as_array().cloned().unwrap_or_default(),record:0,issue:0,last:Instant::now(),said:String::new(),spoken:Instant::now()-Duration::from_secs(60),saved:Instant::now(),textures:Default::default(),status:String::new(),search:String::new(),hero_filter:String::new(),hero_selected:String::new(),group:2,query:String::new(),chat:vec![],thinking:false,token:String::new(),remote:load(&data().join("stratz.json")),requested:String::new(),online:false,filter:0,game_rect:None,prev_voice:1,preview,notice:String::new()};
 if preview||std::env::args().any(|a|a=="--demo"){app.demo()}if !preview{app.connect()}app
 }
 fn connect(&mut self){match services::listen(){Ok(rx)=>{self.rx=Some(rx);self.status.clear()},Err(e)=>self.status=e}}
 fn demo(&mut self){
 self.demo=!self.demo;self.game=Game::default();if self.demo{
 let mut d=sample();self.game.tick(&self.db,&d,&self.o,&V::Null);d["map"]["clock_time"]=json!(608);d["minimap"].as_object_mut().unwrap().remove("pa");self.game.tick(&self.db,&d,&self.o,&V::Null)}
 }
 fn record(&mut self){
 let s=&self.game.s;if self.demo||s.is_null()||st(&s["mapName"]).contains("demo"){return}
 self.history.retain(|v|v["id"]!=s["id"]);self.history.insert(0,s.clone());self.history.truncate(100);if !save("matches.json",&self.history){self.notice="Не удалось записать историю".into()}self.saved=Instant::now()
 }
 fn speak(&self,text:&str){let _=self.speech.send((self.o.voice,self.o.volume,text.into()));}
 fn update_data(&mut self){
 while let Ok(event)=self.ev.try_recv(){match event{
 Event::Caption(text,end)=>self.caption=Some((text,end)),
 Event::Chat(s)=>{self.chat.push(s);self.thinking=false},
 Event::Hot(69)=>self.editing=!self.editing,Event::Hot(84)=>self.o.hud=!self.o.hud,
 Event::Hot(86)=>{if self.o.voice==0{self.o.voice=self.prev_voice}else{self.prev_voice=self.o.voice;self.o.voice=0}},Event::Hot(_)=>(),
 Event::Meta(k,v)=>if let Some(v)=v{self.db.meta[k]=v;save("guides.json",&self.db.meta);}else{self.notice="Статистика героя пока недоступна".into()},
 Event::Stratz(result)=>{self.online=false;match result{Ok(v)=>{self.remote=v;save("stratz.json",&self.remote);
 for g in &mut self.history{if let Some(m)=rows(&self.remote).find(|m|m["match"].is_number()&&m["match"].to_string()==g["match"].to_string().trim_matches('"')&&self.db.heroes[st(&g["me"]["key"])]["id"]==m["heroId"]){g["win"]=m["win"].clone();g["stratz_role"]=m["role"].clone();}}
 save("matches.json",&self.history);self.notice="История STRATZ обновлена".into()},Err(e)=>self.notice=e}}
 }}
 if !self.editing{self.game_rect=foreground(self.game_rect)}
 while let Some(d)=self.rx.as_ref().and_then(|r|r.try_recv().ok()){
 let gs=st(&d["map"]["game_state"]);
 if gs.ends_with("HERO_SELECTION"){if !self.game.draft{self.record();self.demo=false}self.game.draft(&self.db,&d);self.last=Instant::now();continue}
 if self.db.name(st(&d["hero"]["name"])).is_empty()||gs.ends_with("DISCONNECT"){if !self.demo&&!self.game.s.is_null(){self.record();self.page=2;self.game=Game::default()}continue}
 if self.demo{self.demo=false;self.game=Game::default()}
 self.last=Instant::now();
 if self.o.account.is_empty(){if let Some(id)=d["player"]["accountid"].as_u64().or_else(||d["player"]["accountid"].as_str().and_then(|v|v.parse().ok())).filter(|id|*id>0){self.o.account=id.to_string()}}
 let mut screen=V::Null;if self.o.vision&&self.game_rect.is_some()&&!self.editing{let a=self.screen.1.lock().unwrap();if a.0.elapsed().as_millis()<650{screen=a.1.clone()}}
 let finished=self.game.s["win"].is_boolean();
 self.game.tick(&self.db,&d,&self.o,&screen);
 let s=&self.game.s;let key=st(&s["me"]["key"]);if key.is_empty(){continue}
 if self.requested!=key{
 self.requested=key.into();self.o.options.clear();self.o.tier=0;
 let (k,name,tx)=(key.to_string(),self.db.name(key).to_string(),self.tx.clone());
 let cached=self.db.meta[key].clone();
 let abilities=rows(&self.db.book[key]["abilities"]).map(|a|st(&a["key"]).to_owned()).collect::<Vec<_>>();
 let items=rows(&s["times"]).map(|v|st(&v["key"]).to_owned()).collect::<Vec<_>>();
 std::thread::spawn(move||{
 let meta=if cached.is_null(){let value=services::meta(&k,&name);let _=tx.send(Event::Meta(k,value.clone()));value.unwrap_or_default()}else{cached};
 services::cache_icons(&meta,abilities,items);
 });}
 let target=st(&s["target"]);
 if self.o.vision&&(!target.is_empty()||n(&s["level"])<30)&&self.game_rect.is_some()&&!self.editing&&s["paused"]!=true&&s["hp"]!=0{let _=self.screen.0.try_send((target.to_string(),self.o.bar,self.o.hud&&self.o.layout.blur));}
 let tip=st(&s["tip"]);if self.o.voice>0&&self.o.volume>0.&&self.game_rect.is_some()&&s["paused"]!=true&&tip!=self.said&&self.spoken.elapsed().as_millis()>if s["urgent"]==true{1300}else{8000}{self.speak(tip);self.said=tip.into();self.spoken=Instant::now()}
 if !finished&&s["win"].is_boolean(){self.record();self.page=2;self.record=0;self.issue=0;if !self.online&&!self.o.account.is_empty()&&services::token(None).is_some(){self.sync()}}else if self.saved.elapsed().as_secs()>15{self.record()}
 }
 if !self.demo&&self.last.elapsed().as_secs()>15&&(!self.game.s.is_null()||self.game.draft){self.record();self.game=Game::default()}
 }
}
impl Drop for App{fn drop(&mut self){if !self.preview{self.record();save("settings.json",&self.o);}}}
fn sample()->V{json!({"map":{"clock_time":600,"name":"dota","matchid":"demo"},"hero":{"name":"npc_dota_hero_juggernaut","level":10,"ability_points":1,"xpos":1450,"ypos":-3880,"health_percent":76,"mana_percent":52,"alive":true},"player":{"team_name":"radiant","last_hits":51,"denies":7,"kills":3,"deaths":1,"assists":4,"gold":1380,"gpm":479},"items":{"slot0":{"name":"item_phase_boots"}},"minimap":{"pa":{"name":"npc_dota_hero_phantom_assassin","team":3,"xpos":-2800,"ypos":1700},"lion":{"name":"npc_dota_hero_lion","team":3,"xpos":1950,"ypos":-3780},"ward":{"unitname":"npc_dota_observer_wards","team":2,"xpos":2500,"ypos":-2100}}})}
fn main()->eframe::Result{
 let mut options=eframe::NativeOptions::default();
 let mut viewport=ViewportBuilder::default().with_transparent(true).with_title("Tempo • Rust").with_inner_size([1240.,820.]).with_min_inner_size([1040.,710.]);
 if let Ok(img)=image::open(root().join("assets/markers/juggernaut.png")){viewport=viewport.with_icon(IconData{width:img.width(),height:img.height(),rgba:img.to_rgba8().into_raw()})}
 options.viewport=viewport;eframe::run_native("Tempo Rust",options,Box::new(|cc|Ok(Box::new(App::new(cc)))))
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn pressure_over_farm(){
 let db=Db::load();let o=Settings::default();let mut game=Game::default();let mut d=sample();
 d["map"]["clock_time"]=json!(1568);d["map"]["radiant_score"]=json!(30);d["map"]["dire_score"]=json!(4);
 d["minimap"]=json!({"ally":{"name":"npc_dota_hero_lion","team":2,"xpos":2400,"ypos":0}});
 game.tick(&db,&d,&o,&V::Null);
 assert_eq!(game.s["call"]["kind"],"Сбор");assert!(rows(&game.s["path"]).next().is_none());
 assert_eq!(game.s["tip"],game.s["objective"]);
 d["hero"]["health_percent"]=json!(20);
 game.tick(&db,&d,&o,&V::Null);assert_eq!(game.s["call"]["kind"],"Назад");
 }
 #[test]fn upgraded_items_cover_components(){
 let db=Db::load();let mut game=Game::default();let mut d=sample();let mut o=Settings::default();
 d["items"]=json!({"slot0":{"name":"item_yasha_and_kaya"}});
 d["player"]["gold"]=json!(0);
 o.build=["yasha","kaya","boots_of_elves","manta"].map(String::from).to_vec();
 game.tick(&db,&d,&o,&V::Null);
 let due=rows(&game.s["times"]).filter(|v|v["actual"].is_null()).collect::<Vec<_>>();
 assert_eq!(due.len(),1);assert_eq!(due[0]["key"],"manta");assert_eq!(due[0]["left"],db.items["manta"]["cost"]);
 }
 #[test]fn finished_boots_variants_are_owned(){
 let db=Db::load();let mut game=Game::default();let mut d=sample();let o=Settings::default();
 d["items"]=json!({"slot0":{"name":"item_power_treads_agi"}});
 game.tick(&db,&d,&o,&V::Null);
 assert_ne!(rows(&game.s["times"]).find(|v|v["actual"].is_null()).map(|v|st(&v["key"])),Some("power_treads"));
 }
 #[test]fn every_lane_pair(){
 let db=Db::load();let o=Settings::default();let mut d=sample();
 d["minimap"]=json!({"foe":{"team":3,"xpos":1700,"ypos":-3880}});
 let mut count=0;
 for enemy in db.heroes.as_object().unwrap().keys(){
 let rule=&db.duels[short(enemy)];
 assert!(!st(&rule[1]).is_empty(),"{enemy}");
 let spell=rows(&db.book[enemy]["abilities"]).find(|a|a["key"]==rule[0]).expect("threat");
 d["minimap"]["foe"]["name"]=json!(enemy);
 for hero in db.heroes.as_object().unwrap().keys().filter(|h|*h!=enemy){
 d["hero"]["name"]=json!(hero);
 let mut g=Game::default();
 g.tick(&db,&d,&o,&V::Null);
 let advice=st(&g.s["matchup"]);
 assert!(advice.contains(db.name(enemy))&&advice.contains(st(&spell["name"])),"{hero} vs {enemy}: {advice}");
 assert_ne!(g.s["call"]["kind"],"Атака");count+=1;
 }}
 assert_eq!(count,128*127);
 }
 #[test]fn combat_signals(){
 let db=Db::load();let mut d=sample();let o=Settings::default();let mut g=Game::default();
 d["minimap"]=json!({"foe":{"name":"npc_dota_hero_lion","team":3,"xpos":1510,"ypos":-3880,"health_percent":8,"mana":0}});
 g.tick(&db,&d,&o,&V::Null);assert_eq!(g.s["call"]["kind"],"Атака");
 d["hero"]["health_percent"]=json!(20);
 g.tick(&db,&d,&o,&V::Null);assert_eq!(g.s["call"]["kind"],"Назад");
 }
 #[test]fn coaching_hud(){
 let db=Db::load();let mut game=Game::default();let mut d=sample();let o=Settings::default();
 let plus=json!({"plus":[-132,44]});
 d["hero"]["ability_points"]=json!(0);d["hero"]["level"]=json!(1);
 d["map"]["clock_time"]=json!(111);
 game.tick(&db,&d,&o,&plus);
 assert_eq!(game.s["skill"],"");assert_eq!(game.s["talent"],"");assert!(game.s["button_x"].is_null());
 assert!(st(&game.s["rune"]).contains("Вода"));
 d["hero"]["ability_points"]=json!(1);
 game.tick(&db,&d,&o,&plus);
 assert_eq!(game.s["button_x"],-132);assert_eq!(game.s["talent"],"");
 d["hero"]["level"]=json!(10);d["map"]["clock_time"]=json!(601);
 game.tick(&db,&d,&o,&plus);
 assert!(!st(&game.s["talent"]).is_empty());assert!(game.s["rune"].is_null());
 d["hero"]["ability_points"]=V::Null;
 game.tick(&db,&d,&o,&V::Null);
 assert_eq!(game.s["skill"],"");assert_eq!(game.s["talent"],"");
 }
 #[test]fn hud_team_perspective(){
 let db=Db::load();let mut game=Game::default();let mut d=sample();
 d["map"]["radiant_score"]=json!(12);d["map"]["dire_score"]=json!(3);
 for side in ["radiant","dire"]{
 d["player"]["team_name"]=json!(side);
 game.tick(&db,&d,&Settings::default(),&V::Null);
 assert_eq!(n(&game.s["chance"])>50,side=="radiant");
 assert_eq!(game.s["priority"][0]["points"],100);
 assert!(rows(&game.s["priority"]).count()<=8);
 }
 }
 #[test]fn match_lifecycle(){
 let db=Db::load();let mut game=Game::default();let mut d=sample();let o=Settings::default();
 game.tick(&db,&d,&o,&V::Null);assert_eq!(game.s["times"][1]["key"],"monkey_king_bar");assert_eq!(game.s["lane"]["lh"],51);
 assert!(st(&game.s["tip"]).contains("Лиона"));assert!(game.s["path"].as_array().unwrap().len()>0);
 d["map"]["clock_time"]=json!(604);d["minimap"].as_object_mut().unwrap().remove("pa");game.tick(&db,&d,&o,&V::Null);
 assert_eq!(game.s["missing"][0]["t"],600);assert_eq!(game.s["times"][1]["key"],"monkey_king_bar");
 d["map"]["clock_time"]=json!(605);d["player"]["deaths"]=json!(2);d["hero"]["alive"]=json!(false);game.tick(&db,&d,&o,&V::Null);
 assert_eq!(game.s["issues"][0]["title"],"Смерть");assert_eq!(game.s["issues"][0]["frame"]["t"],604);
 d["map"]["matchid"]=json!("new");d["map"]["clock_time"]=json!(0);game.tick(&db,&d,&o,&V::Null);assert_eq!(game.s["missing"],json!([]));assert_eq!(game.s["issues"],json!([]))
 }
 #[test]fn draft_excludes_bans_and_picks(){
 let mut g=Game::default();let db=Db::load();g.draft(&db,&json!({"player":{"team_name":"radiant"},"draft":{"team3":{"pick":{"hero_id":2},"ban":{"hero_id":1}}}}));
 assert_eq!(g.enemy.len(),1);assert!(g.enemy.contains("npc_dota_hero_axe"));assert!(!db.picks(2,&g.ally,&g.enemy,&Default::default()).iter().any(|a|g.enemy.contains(&a.0)));
 }
 #[test]fn local_model(){let answer=services::ask("Кратко, как улучшить фарм?".into(),json!({"hero":"Juggernaut","role":"Керри","lh":35,"t":600}));assert!(!answer.starts_with("Не удалось")&&answer.len()>10)}
 #[test]fn fetch_guide(){let m=services::meta("npc_dota_hero_axe","Axe").unwrap();assert!(rows(&m["skills"]).count()>=3&&rows(&m["talents"]).count()==4);assert!(rows(&m["skills"]).any(|s|s["hotkey"]=="Q"&&s["name"]=="Berserker's Call"),"{}",m["skills"]);assert!(save("guide-axe.json",&m))}
}
