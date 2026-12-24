use super::*;
use std::collections::{BTreeMap as Map,BTreeSet as Set};
pub const ROLES:[&str;5]=["Керри","Мид","Офлейн","Поддержка","Полная поддержка"];
pub fn n(v:&V)->i32{v.as_f64().unwrap_or_default() as i32}
pub fn st(v:&V)->&str{v.as_str().unwrap_or("")}
pub fn rows(v:&V)->impl Iterator<Item=&V>{v.as_array().into_iter().flatten().chain(v.as_object().into_iter().flat_map(|x|x.values()))}
pub fn clock(t:i32)->String{format!("{}{}:{:02}",if t<0{"−"}else{""},t.abs()/60,t.abs()%60)}
pub fn short(k:&str)->&str{k.trim_start_matches("npc_dota_hero_")}
fn item_key(k:&str)->String{
 let k=k.trim().trim_start_matches("item_");
 for suffix in ["_agi","_int","_str","_active"]{if let Some(v)=k.strip_suffix(suffix){return v.to_owned()}}
 k.to_owned()
}
fn team(v:&V)->i32{match st(v){"radiant"|"2"=>2,"dire"|"3"=>3,_=>n(v)}}
fn dist(a:&V,b:&V)->i32{((n(&a["x"])-n(&b["x"])) as f32).hypot((n(&a["y"])-n(&b["y"])) as f32) as i32}
pub struct Db{pub duels:V,pub heroes:V,pub items:V,pub book:V,pub meta:V,pub rules:V,pub camps:V,pub wards:V,pub ranks:V}
impl Db{
 pub fn load()->Self{
 let read=|s:&str|load(&root().join("assets").join(format!("{s}.json")));
 let mut heroes=json!({});for h in rows(&read("heroes")){heroes[st(&h["name"])]=h.clone()}
 let mut meta=json!({});for file in std::fs::read_dir(root().join("assets/meta")).into_iter().flatten().flatten(){let v=load(&file.path());if let Some(k)=v["key"].as_str(){meta[k]=v.clone()}}
 Self{duels:serde_json::from_str(include_str!("matchups.json")).unwrap(),heroes,meta,items:read("items"),book:read("knowledge"),camps:read("camps"),wards:read("wards"),ranks:read("ranks"),rules:serde_json::from_str(include_str!("rules.json")).unwrap()}
 }
 pub fn name<'a>(&'a self,k:&str)->&'a str{st(&self.heroes[k]["localized_name"])}
 pub fn tag(&self,k:&str,r:&str)->bool{rows(&self.heroes[k]["roles"]).any(|x|x==r)}
 pub fn picks(&self,role:usize,ally:&Set<String>,enemy:&Set<String>,pool:&Set<String>)->Vec<(String,i32)>{
 let mut tags=vec![["Carry","Nuker","Durable","Support","Support"][role]];
 if enemy.iter().any(|k|self.tag(k,"Escape")){tags.extend(["Disabler";3])}
 for tag in ["Initiator","Durable","Disabler"]{if !ally.iter().any(|k|self.tag(k,tag)){tags.push(tag)}}
 let mut list=Vec::new();for h in rows(&self.heroes){let k=st(&h["name"]);if ally.contains(k)||enemy.contains(k)||!pool.is_empty()&&!pool.contains(k){continue}
 let score=tags.iter().enumerate().filter(|(_,r)|self.tag(k,r)).map(|(i,_)|if i==0{5}else{1}).sum::<i32>();list.push((k.to_owned(),score))}
 list.sort_by_key(|x|-x.1);list.truncate(6);list
 }
 fn price(&self,k:&str,bag:&mut Vec<String>)->i32{
 if let Some(i)=bag.iter().position(|v|v==k){bag.remove(i);return 0}
 let item=&self.items[k];let mut cost=n(&item["cost"]);for c in rows(&item["components"]){cost-=n(&self.items[st(c)]["cost"])-self.price(st(c),bag)}cost.max(0)
 }
}
#[derive(Default)]
pub struct Game{
 pub s:V,pub enemy:Set<String>,pub ally:Set<String>,pub draft:bool,pub id:String,
 casts:Map<String,i32>,seen:Map<String,V>,used:Map<i32,i32>,bought:Map<String,i32>,lanes:[i32;3],guess:Option<usize>,frames:std::collections::VecDeque<V>,since:Option<(String,i32)>,last_pause:i32
}
impl Game{
 pub fn draft(&mut self,db:&Db,d:&V){
 if !self.draft{*self=Self::default();self.draft=true}
 fn walk(g:&mut Game,db:&Db,v:&V,side:i32,mine:i32){
 if !v.is_object()&&!v.is_array(){return}
 let mut k=st(&v["hero_name"]);if k.is_empty(){k=st(&v["hero"])}
 let id=n(&v["hero_id"]).max(n(&v["heroid"]));if id>0{if let Some(h)=rows(&db.heroes).find(|h|n(&h["id"])==id){k=st(&h["name"])}}
 if side>0&&mine>0&&!db.name(k).is_empty(){if side==mine{g.ally.insert(k.into());}else{g.enemy.insert(k.into());}}
 if let Some(o)=v.as_object(){for (key,x) in o{if !key.to_lowercase().contains("ban"){walk(g,db,x,match key.as_str(){"team2"|"radiant"=>2,"team3"|"dire"=>3,_=>side},mine)}}}else{for x in rows(v){walk(g,db,x,side,mine)}}
 }
 walk(self,db,&d["draft"],0,team(&d["player"]["team_name"]))
 }
 fn build(&mut self,db:&Db,d:&V,key:&str,r:usize,t:i32,o:&Settings)->(V,V,String){
 let mut bag=rows(&d["items"]).map(|v|item_key(st(&v["name"]))).filter(|k|db.items.get(k).is_some()).collect::<Vec<_>>();
 // Finished items satisfy their full recipe, but consumed parts cannot fund a second item.
 let mut owned=bag.iter().map(String::as_str).collect::<Vec<_>>();
 let mut visited=Set::new();
 while let Some(k)=owned.pop(){
 if k.is_empty()||!visited.insert(k){continue}
 self.bought.entry(k.to_owned()).or_insert(t);
 owned.extend(rows(&db.items[k]["components"]).filter_map(V::as_str));
 }
 let core=r<3;let atk=core&&(r==0||db.tag(key,"Carry")||db.heroes[key]["primary_attr"]=="agi");
 let slots=[if atk{"monkey_king_bar"}else if core{"bloodthorn"}else{"force_staff"},if atk{"skadi"}else if r==2{"shivas_guard"}else{"spirit_vessel"},if atk{"silver_edge"}else{"force_staff"},if atk{"maelstrom"}else if core{"shivas_guard"}else{"crimson_guard"},if core{"sphere"}else{"lotus_orb"},if r==2{"pipe"}else if core{"black_king_bar"}else{"glimmer_cape"},if core{"orchid"}else{"rod_of_atos"},if atk{"butterfly"}else{"ghost"},if core{"black_king_bar"}else{"force_staff"},if atk{"manta"}else{"lotus_orb"}];
 let mut scores=Map::new();let mut weights=Map::new();
 for k in &self.enemy{
 let mut counted=Set::new();
 for (i,rule) in rows(&db.rules["rules"]).enumerate(){
 let direct=st(&rule[2]).split_whitespace().any(|x|x==short(k));
 if !direct&&!(i>=5&&i<9&&db.tag(k,["Nuker","Escape","Carry","Disabler"][i-5])){continue}
 let item=slots[i];let w=if direct{n(&rule[1])+if i==0&&atk{7}else{0}}else{2};
 if counted.insert(item){let v=scores.entry(item).or_insert((0,vec![]));v.0+=w;v.1.push(format!("{} · {}",db.name(k),st(&rule[0])))}
 for option in st(&rule[3]).split_whitespace(){*weights.entry(option).or_insert(0)+=w}
 }}
 let mut ranked=scores.into_iter().collect::<Vec<_>>();ranked.sort_by_key(|v|-v.1.0);
 let mut plan=vec![];let mut reasons=vec![];
 let base=db.rules["builds"][short(key)].as_str().unwrap_or(st(&db.rules["plans"][r]));
 if !o.build.is_empty(){plan=o.build.iter().map(String::as_str).collect()}else{
 plan.extend(base.split_whitespace().take(1));
 for (k,(w,why)) in ranked.iter().filter(|x|x.1.0>=4).take(2){if *w>=4{plan.push(*k);reasons.push(format!("{}  /  {}",st(&db.items[*k]["dname"]),why.join(", ")))}}
 if core{plan.extend(rows(&db.meta[key]["timings"]).map(|v|st(&v["key"])).filter(|k|n(&db.items[*k]["cost"])>=1800))}
 plan.extend(base.split_whitespace())}
 let mut seen=Set::new();let mut times=vec![];let mut cost=0;let p=&d["player"];
 for k in plan.into_iter().filter(|k|seen.insert(*k)&&!db.items[*k].is_null()).take(6){
 let actual=self.bought.get(k);if actual.is_none(){cost+=db.price(k,&mut bag)}
 let left=(cost-n(&p["gold"])).max(0);let gpm=n(&p["gpm"]);let eta=if gpm>0{Some(t+left*60/gpm)}else{None};
 times.push(json!({"key":k,"actual":actual,"left":left,"eta":eta,"name":db.items[k]["dname"]}))
 }
 let tier=if o.tier>0{o.tier}else{1+[900,1500,2100,3000].iter().filter(|&&m|t>=m).count() as i32};
 let mut hints=vec![];
 self.s["tier"]=json!(tier);
 for field in ["neutral","enchants"]{
 let mut candidates=rows(&db.meta[key][field]).filter(|v|field=="enchants"||n(&v["tier"])==tier).collect::<Vec<_>>();
 let personal=candidates.iter().map(|v|st(&v["icon"])).collect::<Set<_>>();
 let mut known=personal.clone();
 if field=="neutral"&&!personal.is_empty(){
 for g in rows(&db.meta){for v in rows(&g[field]){
 if n(&v["tier"])==tier&&known.insert(st(&v["icon"])){candidates.push(v)}
 }}
 }
 let marked=|v:&&V|o.options.contains(st(&v["icon"]));
 if candidates.iter().any(marked){candidates.retain(marked)}
 let score=|v:&V|{
 let icon=st(&v["icon"]);
 let share=if personal.contains(icon){10+st(&v["share"]).trim_end_matches('%').parse::<f32>().unwrap_or(0.).round() as i32}else{0};
 20+share+weights.get(icon).unwrap_or(&0)*4
 };
 candidates.sort_by_key(|v|std::cmp::Reverse(score(v)));
 let best=candidates.first().map_or(1,|v|score(v));
 if let Some(v)=candidates.first(){hints.push(if personal.contains(st(&v["icon"])){format!("{} {}",st(&v["name"]),st(&v["win"]))}else{st(&v["name"]).to_string()})}
 self.s[if field=="neutral"{"priority"}else{"enchant"}]=V::Array(candidates.into_iter().take(if field=="neutral"{8}else{1}).map(|v|json!({"icon":v["icon"],"name":v["name"],"points":100*score(v)/best})).collect());
 }
 (json!(times),json!(reasons),hints.join("  ·  "))
 }

 pub fn tick(&mut self,db:&Db,d:&V,o:&Settings,screen:&V){
 let (h,m,p)=(&d["hero"],&d["map"],&d["player"]);let key=st(&h["name"]);let side=team(&p["team_name"]);let t=n(&m["clock_time"]);
 if db.name(key).is_empty()||!(2..=3).contains(&side)||!m["clock_time"].is_number(){return}
 let id=format!("{}:{}:{}",m["name"],m["matchid"],key);
 if id!=self.id||t<n(&self.s["t"])-5{
 if !self.draft{*self=Self::default()}
 self.id=id;self.draft=false;
 self.s=json!({"id":now(),"match":m["matchid"],"hero":db.name(key),"mapName":m["name"],"issues":[],"events":[],"t":t,"win":null})
 }
 let x=n(&h["xpos"]);let y=n(&h["ypos"]);let me=json!({"key":key,"x":x,"y":y,"team":side});
 let hp=n(&h["health_percent"]);let mp=n(&h["mana_percent"]);let alive=h["alive"]==true;
 let lh=n(&p["last_hits"]);let dn=n(&p["denies"]);let deaths=n(&p["deaths"]);let kda=json!([p["kills"],deaths,p["assists"]]);
 if t>n(&self.s["t"])&&(0..=360).contains(&t)&&alive{
 let safe=if side==2{0}else{2};
 if (x-y).abs()<2300&&x.abs()<3800&&y.abs()<3800{self.lanes[1]+=1}else if x-y>2400&&(x>4200||y< -4300){self.lanes[safe]+=1}else if y-x>2400&&(y>4200||x< -4300){self.lanes[2-safe]+=1}
 let (lane,&count)=self.lanes.iter().enumerate().max_by_key(|v|v.1).unwrap();
 if t>=60&&count>=25&&100*count>55*self.lanes.iter().sum::<i32>(){
 let core=lh*600>=t*if db.tag(key,"Support"){24}else{16};self.guess=Some(if lane==1||core{lane}else if lane==0{4}else{3})}}
 let role=if o.auto{self.guess.unwrap_or(o.role)}else{o.role};let goal=if o.goal>0{o.goal}else{[60,55,45,15,10][role]};
 let mut visible=vec![];let mut wards=vec![];
 if !d["minimap"].is_object(){self.seen.clear()}
 for v in rows(&d["minimap"]){
 let k=v["name"].as_str().unwrap_or(st(&v["unitname"]));let tm=team(&v["team"]);
 if tm==0||v["visible"]==false||!v["xpos"].is_number()||!v["ypos"].is_number(){continue}
 let mut u=json!({"key":k,"x":v["xpos"],"y":v["ypos"],"team":tm,"t":t,"hp":v["health_percent"],"mana":v["mana"],"level":v["level"]});
 if k.contains("ward_")||st(&v["unitname"]).contains("ward"){wards.push(u);continue}
 if db.name(k).is_empty()||tm==side&&(k==key||v["alive"]==false||n(&v["respawn_seconds"])>0){continue}
 if tm!=side{self.enemy.insert(k.into());if v["alive"]==false||n(&v["respawn_seconds"])>0||v["image"]=="minimap_hero_dead"{
 u["dead"]=json!(true);if n(&v["respawn_seconds"])>0{u["until"]=json!(t+n(&v["respawn_seconds"]))}
 self.seen.insert(k.into(),u);continue}
 self.seen.insert(k.into(),u.clone());}else{self.ally.insert(k.into());}
 visible.push(u)}
 self.seen.retain(|_,u|if u["until"].is_number(){n(&u["until"])>t}else{t-n(&u["t"])<=45});
 let missing=self.seen.values().filter(|v|v["dead"]==true||t>n(&v["t"])).cloned().collect::<Vec<_>>();
 let mut foes=visible.iter().filter(|v|n(&v["team"])!=side).collect::<Vec<_>>();foes.sort_by_key(|v|dist(v,&me));
 let friends=visible.iter().filter(|v|n(&v["team"])==side).collect::<Vec<_>>();
 let near=foes.iter().filter(|v|dist(v,&me)<1650).count() as i32;
 let help=friends.iter().filter(|v|dist(v,&me)<1250).count() as i32;
 let lost=missing.iter().any(|v|v["dead"]!=true&&t-n(&v["t"])<=10&&dist(v,&me)<2300);
 let normal=m["name"]=="dota"||m["name"]=="start";let mut path:Vec<V>=vec![];let mut spots=vec![];
 if normal&&alive&&t>=50&&h["xpos"].is_number(){
 for c in rows(&db.camps){if dist(c,&me)<380{self.used.insert(n(&c["id"]),t/60);}}
 let mut at=&me;
 for _ in 0..3{
 if let Some(c)=rows(&db.camps).filter(|c|n(&c["team"])==side&&!path.contains(*c)&&self.used.get(&n(&c["id"]))!=Some(&(t/60))&&(n(&h["level"])>=11||n(&c["type"])!=3)&&!foes.iter().any(|v|dist(c,v)<1900)).min_by_key(|c|dist(c,at)){path.push(c.clone());at=c}}
 spots=rows(&db.wards).filter(|c|n(&c["team"])==side&&!wards.iter().any(|v|n(&v["team"])==side&&dist(v,c)<1250)&&!foes.iter().any(|v|dist(v,c)<1700)).collect();spots.sort_by_key(|c|dist(c,&me));spots.truncate(2)}
 let (times,reasons,neutral)=self.build(db,d,key,role,t,o);
 let old=self.frames.iter().rev().find(|f|t-n(&f["t"])>=2&&t-n(&f["t"])<=4);
 let hit=old.is_some_and(|f|n(&f["hp"])-hp>=12);
 let mut end=V::Null;let mut danger=false;
 if let Some(prev)=self.frames.back(){let dt=t-n(&prev["t"]);let z=&prev["me"];let speed=dist(&me,z);
 if dt==1&&(85..700).contains(&speed){end=json!({"x":x+2*(x-n(&z["x"])),"y":y+2*(y-n(&z["y"]))});
 danger=foes.iter().filter(|v|dist(v,&end)<1250&&dist(v,&end)+160<dist(v,&me)).count() as i32>help+if hp<58{0}else{1};}}
 let mut tip=if role<3{"Добивай крипов. Не преследуй героя."}else{"Прикрой кора сбоку. Оставь ему добивания."};
 let mut why=String::new();let mut urgent=false;
 let mut duel=String::new();let mut push=false;let mut back=false;let mut target="";let mut enemy_hp=0;
 if near>0&&t<660{
 let f=foes[0];target=st(&f["key"]);let gap=dist(f,&me);let reach=n(&db.book[key]["range"]);let theirs=n(&db.book[target]["range"]);
 let op=&db.rules["openings"][short(target)];let rule=&db.duels[short(target)];
 let spell=rows(&db.book[target]["abilities"]).find(|a|a["key"]==rule[0]);
 let range=spell.and_then(|v|rows(&v["range"]).map(n).max()).unwrap_or_default();
 let dry=spell.is_some_and(|v|f["mana"].is_number()&&rows(&v["mana"]).map(n).min().is_some_and(|cost|n(&f["mana"])<cost));
 let watch=spell.is_some()&&!dry&&gap<=range.clamp(500,1200)+110;
 let mut cast=false;why=db.name(target).to_owned();
 if screen["key"]==target&&foes.iter().filter(|v|dist(v,&me)<2400).count()==1{
 enemy_hp=n(&screen["hp"]);why+=&format!("  ·  ≈ {enemy_hp}% HP");
 let drop=n(&screen["drop"]);
 if drop>=10{let hero=&db.heroes[target];let level=n(&f["level"]);let base=n(&hero["base_mana"])+12*n(&hero["base_int"]);
 let upper=base+100+12*(hero["int_gain"].as_f64().unwrap_or(0.)*(if level>0{level-1}else{(1+t/48).clamp(1,11)}) as f64) as i32;
 let options=rows(&db.book[target]["abilities"]).filter(|a|a["passive"]!=true&&!(level>0&&level<6&&matches!(st(&a["key"]),"pudge_dismember"|"lion_finger_of_death"|"lina_laguna_blade"|"axe_culling_blade"))&&rows(&a["mana"]).any(|c|n(c)*100>=base*(drop-2)&&n(c)*100<=upper*(drop+3))).collect::<Vec<_>>();
 if let [v]=options.as_slice(){why+=&format!("  ·  возможно {}",st(&v["name"]));cast=spell==Some(*v)&&short(target)!="juggernaut"}else{why+="  ·  расход маны"} }}
 if f["hp"].is_number(){enemy_hp=n(&f["hp"])}
 if cast{
 let cd=spell.and_then(|v|rows(&v["cd"]).map(n).filter(|v|*v>0).min()).unwrap_or(0);
 self.casts.entry(target.into()).or_insert((t+cd.min(7)-2).max(t));
 }
 self.casts.retain(|_,until|*until>t);
 cast=self.casts.contains_key(target);
 let escape=rows(&d["abilities"]).any(|a|n(&a["level"])>0&&a["can_cast"]==false&&matches!(st(&a["name"]),"slark_pounce"|"antimage_blink"|"mirana_leap"|"juggernaut_blade_fury"|"weaver_shukuchi"|"faceless_void_time_walk"|"morphling_waveform"|"queenofpain_blink"|"phantom_lancer_doppelwalk"));
 let behind=role<3&&lh*600<goal*t&&self.frames.iter().rev().find(|v|t-n(&v["t"])>=20).is_some_and(|v|lh==n(&v["lh"])&&deaths==n(&v["kda"][1]));
 let code=crate::lane::lane_action(hp,mp,near,help,gap,reach,theirs,enemy_hp,hit,lost,h["stunned"]==true||h["hexed"]==true||h["disarmed"]==true,escape||h["silenced"]==true,cast,watch,behind,n(&db.heroes[target]["base_str"])<=20&&n(&db.heroes[target]["base_armor"])<=1);
 let action=unsafe{std::ffi::CStr::from_ptr(code)}.to_str().unwrap();
 urgent=matches!(action,"retreat"|"numbers"|"fog");
 tip=match action{"wait" if op[1].is_string()=>st(&op[1]),"numbers"=>"Отойди под башню. У противника перевес.","retreat"=>"Прерви размен и восстанови здоровье.","fog"=>"Не преследуй. Рядом пропал враг.","control"=>"После контроля отойди к своим крипам.","distance"=>"Держи дистанцию. Не входи в размен.","after_cast"=>"Если каст прошёл, дай удар и назад.","range"|"advantage"|"low"|"harass"=>"Дай одну тычку и вернись за крипов.","aggro" if role<3=>"Перетяни крипов агром. Не лезь в размен.",_=>tip};
 let opponents=foes.iter().take_while(|v|dist(v,&me)<1650).take(2).map(|v|db.name(st(&v["key"]))).collect::<Vec<_>>().join(" + ");
 let enemy=opponents.as_str();
 let danger_spell=spell.map_or("контроль",|v|st(&v["name"]));
 let ready=rows(&d["abilities"]).filter(|a|a["can_cast"]==true&&n(&a["level"])>0&&a["passive"]!=true)
 .filter_map(|a|rows(&db.book[key]["abilities"]).find(|v|v["key"]==a["name"]&&v["passive"]!=true))
 .filter(|v|rows(&v["range"]).map(n).max().unwrap_or_default().max(325)>=gap&&
 (rows(&v["damage"]).any(|v|n(v)>0)||["урон","оглуш","замедл","обездвиж"].iter().any(|w|st(&v["desc"]).contains(w))))
 .next();
 let poor=h["silenced"]==true||h["disarmed"]==true||hp<55||hit||lost||near>help+1||escape||h["stunned"]==true||h["hexed"]==true;
 let low=(1..=22).contains(&enemy_hp);
 back=poor||watch&&!cast&&gap<420&&reach>theirs+100;
 push=low&&!poor&&alive&&near==1&&hp>=65&&(!watch||cast)&&
 ((ready.is_some()&&mp>=20)||(gap<=reach&&enemy_hp<=10));
 let edge=if reach>=theirs+90{"Бей с края дистанции"}else if reach+90<=theirs{"Подтяни крипов агром"}else if n(&db.book[key]["speed"])>n(&db.book[target]["speed"]){"Удар и отход на скорости"}else{"Бей в момент добивания"};
 let edge=if let Some(spell)=ready.filter(|_|mp>=25&&!behind&&!watch){
 format!("{} → удар и назад",st(&spell["name"]))
 }else{edge.into()};
 duel=if back{format!("{enemy} · Отойди. Опасен {danger_spell}. {}",st(&rule[1]))}
 else if push{format!("{enemy} ≈{enemy_hp}% · Шанс добить. {}. Не ныряй под башню.",ready.map_or("Атака",|v|st(&v["name"])))}
 else if dry{format!("{enemy} · Не хватает маны на {danger_spell}. {edge}.")}
 else if cast{format!("{enemy} · Похоже, {danger_spell} потрачен. {edge}.")}
 else if watch{format!("{enemy} · Выжди {danger_spell}. {}. {edge}.",st(&rule[1]))}
 else{format!("{enemy} · {edge}. Берегись {danger_spell}.")};
 }else if t>=660{tip=if role<3{"Забери безопасную волну и сместись в лес."}else{"Поставь обзор на входе в лес с прикрытием."}}
 let inv="npc_dota_hero_invoker";
 let sun=self.enemy.contains(inv)&&!missing.iter().any(|v|v["key"]==inv&&v["dead"]==true)&&!foes.iter().any(|v|v["key"]==inv&&v["mana"].is_number()&&n(&v["mana"])<175);
 if !alive{duel.clear();tip="Проверь линии и телепорт до возрождения.";why.clear()}
 else if sun&&hp<=38&&(hit||h["stunned"]==true||!end.is_null())&&h["magicimmune"]!=true{tip="Смени направление! Возможен санстрайк.";urgent=true}
 else if danger&&o.safety{tip="Развернись! По пути перевес врага.";urgent=true}
 else if hp<=30||near>=2&&help==0&&hp<75{tip="Отойди к команде. Не продолжай драку.";urgent=true}
 else if hp<65&&near>0&&rows(&d["items"]).take(6).any(|v|v["name"]=="item_black_king_bar"&&v["can_cast"]==true){tip="БКБ готов. Проверь угрозу контроля.";urgent=true}
 else if lost&&near==0{tip="Враг пропал рядом. Не выходи за волну.";urgent=true}
 else if (48..54).contains(&(t%60))&&rows(&db.camps).any(|c|dist(&me,c)<950)&&near==0{tip="Подготовь отвод для стака."}
 let team_lead=match (m["radiant_score"].as_i64(),m["dire_score"].as_i64()){
 (Some(a),Some(b))=>Some((a-b) as i32*if side==2{1}else{-1}),_=>None};
 let personal=n(&p["kills"])-deaths;
 let lead=team_lead.map_or(personal as f32+0.25*n(&p["assists"]) as f32,|v|v as f32);
 let ahead=lead>=6.||personal>=5&&team_lead.unwrap_or(0)>=0||
 (n(&h["level"])>=25&&t<2100&&n(&p["gpm"])>=720&&team_lead.unwrap_or(0)>=0);
 let regroup=friends.iter().copied().max_by_key(|ally|(
 friends.iter().filter(|other|dist(ally,other)<1500).count(),-dist(&me,ally)));
 let together=help>=2;
 let mut rally=false;
 if t>=660{
 if urgent||!alive{path.clear();}
 else if near>help+1||hp<45{
 tip="Отойди к команде. Не продолжай драку.";urgent=true;path.clear();
 }else if ahead||together||near>0||regroup.is_some_and(|a|friends.iter().filter(|f|dist(a,f)<1500).count()>=3){
 path.clear();
 if hp<65||mp<15{
 tip="Восстанови ресурсы перед сбором с командой.";
 }else{
 rally=true;
 tip=if near>0&&help==0{"Не заходи один. Дождись команды."}
 else if near>0{"Сыграй с командой по ближайшей цели. Не гонись за спину."}
 else if together{"Протолкните волну и давите ближайшую башню вместе."}
 else if ahead{"У тебя перевес. Соберись с командой и давите башню."}
 else{"Подойди к союзникам и помоги на линии."};
 }
 }
 }
 self.s["objective"]=json!(if t>=660||!alive{tip}else{""});
 if push&&!urgent{tip="Дай одну тычку и вернись за крипов.";}
 if back&&!urgent{tip="Держи дистанцию. Не входи в размен.";}
 self.s["matchup"]=json!(duel);
 self.s["call"]=if !alive||!h["xpos"].is_number(){V::Null}
 else if urgent||back{
 let base=if side==2{-7000.0}else{7000.0};
 let dx=base-x as f32;let dy=base-y as f32;let scale=(850./dx.hypot(dy).max(1.)).min(1.);
 json!({"x":x+(dx*scale)as i32,"y":y+(dy*scale)as i32,"kind":"Назад"})
 }else if push{json!({"x":foes[0]["x"],"y":foes[0]["y"],"kind":"Атака"})}
 else if rally{
 regroup.filter(|v|dist(v,&me)>550).map_or(V::Null,|v|json!({"x":v["x"],"y":v["y"],"kind":"Сбор"}))
 }
 else if near==0&&t>=660&&normal&&!(ahead||together||hp<65||mp<15){
 let dest=if role>=3{spots.first().copied()}else{path.first()};
 dest.map_or(V::Null,|v|json!({"x":v["x"],"y":v["y"],"kind":if role>=3{"Обзор"}else{"Фарм"}}))
 }else{V::Null};
 let frame=json!({"t":t,"me":me,"hp":hp,"lh":lh,"kda":kda,"visible":visible,"missing":missing,"near":near,"help":help});
 let mut issues=vec![];
 if let Some(last)=self.frames.back(){
 if deaths>n(&last["kda"][1]){let f=self.frames.iter().rev().find(|v|n(&v["hp"])>0&&t-n(&v["t"])<=6).unwrap_or(last);
 let alone=n(&f["near"])>=2&&n(&f["help"])==0;
 issues.push((if alone{"Смерть без поддержки"}else{"Смерть"},format!("До смерти было {}% HP, врагов рядом {}, союзников {}.",f["hp"],f["near"],f["help"]),if alone{"Отходи при появлении второго врага."}else{"Проверь, где можно было выйти из драки."},f))}
 }
 if self.s["lane"].is_null()&&(600..=610).contains(&t){
 self.s["lane"]=json!({"lh":lh,"dn":dn,"deaths":deaths,"goal":goal});
 if lh<goal{issues.push(("Недобор на линии",format!("До цели не хватило {} добиваний.",goal-lh),"Проверяй фарм каждые две минуты.",&frame))}}
 if role<3&&t>=300&&t-self.last_pause>=120&&self.frames.iter().any(|f|(60..=62).contains(&(t-n(&f["t"])))&&lh-n(&f["lh"])<=1&&kda==f["kda"]){self.last_pause=t;issues.push(("Пауза в фарме","За минуту не больше одного добивания.".into(),"Забирай лагерь по пути между волнами.",&frame))}
 let next=rows(&times).find(|v|v["actual"].is_null());
 if let Some(v)=next.filter(|v|v["left"]==0&&alive){let k=st(&v["name"]);if self.since.as_ref().is_none_or(|a|a.0!=k){self.since=Some((k.into(),t))}else if t-self.since.as_ref().unwrap().1>=70{issues.push(("Покупка отложена",format!("На {k} хватает больше минуты."),"Проверь курьера и резерв на выкуп.",&frame));self.since=None}}else{self.since=None}
 for (title,reason,action,f) in issues{
 let trail=self.frames.iter().filter(|v|t-n(&v["t"])<=12).map(|v|&v["me"]).collect::<Vec<_>>();
 let list=self.s["issues"].as_array_mut().unwrap();list.insert(0,json!({"t":t,"title":title,"reason":reason,"action":action,"frame":f,"trail":trail}));list.truncate(45)}
 if self.frames.back().is_none_or(|v|v["t"]!=t){self.frames.push_back(frame);while self.frames.len()>72{self.frames.pop_front();}}
 if self.s["tip"]!=tip{let events=self.s["events"].as_array_mut().unwrap();events.insert(0,json!({"t":t,"text":tip}));events.truncate(120)}
 let level=n(&h["level"]);let meta=&db.meta[key];
 let points=h["ability_points"].as_i64().or_else(||h["skill_points"].as_i64());
 let spent=rows(&d["abilities"]).filter(|a|a["ultimate"]==true||rows(&meta["skills"]).any(|v|a["name"]==ability_key(db,key,v))).map(|a|n(&a["level"])).sum::<i32>()
 + (1..=8).filter(|i|h[format!("talent_{i}")]==true).count() as i32;
 let available=alive&&level>0&&points.map_or(spent<level&&rows(&screen["plus"]).next().is_some(),|p|p>0);
 let mut guide=vec![];
 if available{
 for skill in rows(&meta["skills"]){
 let id=ability_key(db,key,skill);
 let rank=rows(&d["abilities"]).find(|a|a["name"]==id).map_or(0,|a|n(&a["level"]));
 if let Some(l)=rows(&skill["levels"]).nth(rank as usize).filter(|l|n(l)<=level){
 let hotkey=st(&skill["hotkey"]);
 let offset=button_offset(hotkey,&screen["plus"]);
 if offset.is_some()||points.is_some(){guide.push((n(l),format!("{hotkey}  ·  {}",st(&skill["name"])),offset,id));}
 }
 }
 }
 guide.sort();
 let skill=guide.first().map(|(l,s,_,_)|format!("Ур. {l}   {s}")).unwrap_or_default();
 let talent=rows(&meta["talents"]).filter(|v|{let l=n(&v["level"]);let i=(l-10)/5*2+1;
 available&&l>=10&&l<=level&&h[format!("talent_{i}")]!=true&&h[format!("talent_{}",i+1)]!=true}).min_by_key(|v|n(&v["level"])).and_then(|v|rows(&v["opts"]).max_by_key(|a|n(&a["share"])).map(|a|format!("{}  ·  {}",v["level"],st(&a["name"])))).unwrap_or_default();
 if matches!(st(&m["win_team"]),"radiant"|"dire"){self.s["win"]=json!(team(&m["win_team"])==side)}
 // Approximate advantage only. Use personal performance when the feed omits team scores.
 self.s["chance"]=json!(if let Some(win)=self.s["win"].as_bool(){if win{100}else{0}}else{(50.+35.*(lead/16.).tanh()).round() as i32});
 self.s["button_x"]=json!(guide.first().and_then(|v|v.2));
 self.s["ability"]=json!(guide.first().map(|v|v.3));
 self.s["rune"]=json!(if alive&&!urgent&&t>=0&&t<600{
 [120,180,240,360,480,540,600].into_iter().find(|time|(1..=12).contains(&(time-t))).map(|time|{
 let name=match time{120|240=>"Вода",180|540=>"Богатство",360=>"Усиление и богатство",_=>"Усиление"};
 format!("{name} через {} с. Забери, если безопасно.",time-t)
 })
 }else{None});
 let fresh=json!({"t":t,"level":level,"me":me,"visible":visible,"missing":missing,"path":path,"spots":spots,"wards":wards,"end":end,"danger":danger,"tip":tip,"why":why,"urgent":urgent,"target":target,"hp":hp,"mp":mp,"lh":lh,"dn":dn,"role":ROLES[role],"position":role,"goal":goal,"gpm":p["gpm"],"gold":p["gold"],"kda":kda,"times":times,"reasons":reasons,"neutral":neutral,"skill":skill,"talent":talent,"paused":m["paused"]});
 self.s.as_object_mut().unwrap().extend(fresh.as_object().unwrap().clone())
 }
}

fn ability_key<'a>(db:&'a Db,key:&str,v:&V)->&'a str{
 rows(&db.book[key]["abilities"]).find(|a|st(&a["name"]).eq_ignore_ascii_case(st(&v["name"]).trim())).map_or("",|a|st(&a["key"]))
}
fn button_offset(hotkey:&str,plus:&V)->Option<i32>{
 let candidates=match hotkey{"Q"=>[-132,-108,-162],"W"=>[-44,-65,-97],"E"=>[44,21,-32],"R"=>[132,151,162],_=>return None};
 rows(plus).map(n).filter(|x|(hotkey=="E"&&x.abs()<=9)||candidates.iter().any(|a|(a-x).abs()<=9)).next()
}
