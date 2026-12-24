use super::*;
use std::io::{Read,Write};
use std::process::{Command,Stdio};
use std::os::windows::process::CommandExt;
use windows_sys::Win32::Security::Credentials::*;
pub fn listen()->Result<std::sync::mpsc::Receiver<V>,String>{
 let server=tiny_http::Server::http("127.0.0.1:39172").map_err(|_|"Порт GSI занят. Закрой предыдущую Tempo и подключись снова.".to_owned())?;
 let (tx,rx)=std::sync::mpsc::sync_channel(10);
 std::thread::spawn(move||for mut req in server.incoming_requests(){
 let mut ok=false;
 if req.method()==&tiny_http::Method::Post&&req.url()=="/gsi"&&!req.headers().iter().any(|h|h.field.equiv("Origin"))&&req.body_length().unwrap_or_default()<=2_000_000{
 let mut bytes=vec![];if req.as_reader().take(2_000_001).read_to_end(&mut bytes).is_ok()&&bytes.len()<=2_000_000{
 if let Ok(d)=serde_json::from_slice::<V>(&bytes){if d["map"].is_object()&&(d["provider"]["appid"].is_null()||d["provider"]["appid"]==570){ok=tx.try_send(d).is_ok()}}}}
 let _=req.respond(tiny_http::Response::empty(if ok{200}else{400}));});Ok(rx)
}
fn cmd(file:impl AsRef<std::ffi::OsStr>)->Command{let mut c=Command::new(file);c.creation_flags(0x08000000|0x4000);c}
pub fn ask(question:String,s:V)->String{
 let runtime=root().join("runtime");
 let facts=json!({"hero":s["hero"],"role":s["role"],"time":s["t"],"advice":s["tip"],"why":s["why"],"hp":s["hp"],"lh":s["lh"],"gpm":s["gpm"],"kda":s["kda"],"line":s["lane"],"items":s["times"],"errors":rows(&s["issues"]).take(5).map(|v|(&v["t"],&v["reason"])).collect::<Vec<_>>()});
 let prompt=format!("<|im_start|>system\nТы тренер Dota 2. Ответь кратко по-русски, объясни действие и причину. Не придумывай события.<|im_end|>\n<|im_start|>user\n{facts}\n{} /no_think<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n",question.replace(['<','>'],""));
 let out=cmd(runtime.join("llama/llama-completion.exe")).arg("-m").arg(runtime.join("qwen.gguf")).args(["-c","3072","-t","2","-n","180","--temp","0.2","--no-display-prompt","-no-cnv","-p",&prompt]).output();
 out.ok().filter(|o|o.status.success()).map(|o|String::from_utf8_lossy(&o.stdout).split("[end of text]").next().unwrap_or("").trim().to_owned()).filter(|s|!s.is_empty()).unwrap_or("Не удалось получить ответ от локальной Qwen.".into())
}
pub fn token(input:Option<&str>)->Option<String>{
 let mut name="Tempo Rust STRATZ\0".encode_utf16().collect::<Vec<_>>();
 unsafe{
 if let Some(key)=input{
 if key.is_empty(){CredDeleteW(name.as_ptr(),CRED_TYPE_GENERIC,0);return None}
 if key.len()>2500||!key.bytes().all(|c|c.is_ascii_alphanumeric()||b"._-".contains(&c)){return None}
 let mut c:CREDENTIALW=std::mem::zeroed();c.Type=CRED_TYPE_GENERIC;c.TargetName=name.as_mut_ptr();c.CredentialBlob=key.as_ptr() as _;c.CredentialBlobSize=key.len()as u32;c.Persist=CRED_PERSIST_LOCAL_MACHINE;
 return (CredWriteW(&c,0)!=0).then(String::new)
 }
 let mut ptr=std::ptr::null_mut();
 if CredReadW(name.as_ptr(),CRED_TYPE_GENERIC,0,&mut ptr)==0{return std::env::var("STRATZ_TOKEN").ok()}
 let cred=&*ptr;let s=if cred.CredentialBlobSize>0{String::from_utf8(std::slice::from_raw_parts(cred.CredentialBlob,cred.CredentialBlobSize as usize).to_vec()).ok()}else{None};
 CredFree(ptr.cast());s
 }
}
pub fn stratz(account:u64)->Result<V,String>{
 let key=token(None).filter(|k|!k.is_empty()&&k.bytes().all(|c|c.is_ascii_alphanumeric()||b"._-".contains(&c))).ok_or("Сохрани ключ STRATZ в настройках.")?;
 let q=format!("{{player(steamAccountId:{account}){{matches(request:{{take:30}}){{id durationSeconds startDateTime players{{steamAccountId heroId position isVictory kills deaths assists networth}}}}}}}}");
 let err="STRATZ не ответил. Проверь подключение и ключ.";
 let mut child=cmd("curl.exe").args(["-q","--max-time","14","-fsS","-A","STRATZ_API","-H","Content-Type: application/json","-H","@-","--data-binary",&json!({"query":q}).to_string(),"https://api.stratz.com/graphql"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|_|err)?;
 writeln!(child.stdin.take().unwrap(),"Authorization: Bearer {key}").map_err(|_|err)?;
 let v:V=serde_json::from_slice(&child.wait_with_output().map_err(|_|err)?.stdout).map_err(|_|err)?;
 let list=v["data"]["player"]["matches"].as_array().ok_or("Нет истории STRATZ. Проверь доступ к профилю и формат запроса.")?;
 Ok(V::Array(list.iter().filter_map(|m|{let p=rows(&m["players"]).find(|p|p["steamAccountId"].as_u64()==Some(account))?;Some(json!({"match":m["id"],"heroId":p["heroId"],"role":p["position"],"win":p["isVictory"],"t":m["durationSeconds"],"kda":[p["kills"],p["deaths"],p["assists"]],"net":p["networth"]}))}).collect()))
}
pub fn meta(k:&str,name:&str)->Option<V>{
 use scraper::{Html,Selector,ElementRef};
 fn clean(e:ElementRef)->String{e.text().collect::<Vec<_>>().join(" ").split_whitespace().collect::<Vec<_>>().join(" ")}
 fn section<'a>(h:&'a Html,name:&str,selector:&str)->Vec<ElementRef<'a>>{
 h.select(&Selector::parse("h3").unwrap()).find(|e|clean(*e)==name).and_then(|e|e.parent()?.parent()).and_then(ElementRef::wrap).map(|e|e.select(&Selector::parse(selector).unwrap()).collect()).unwrap_or_default()
 }
 let slug=name.to_lowercase().replace(['\'','’'],"").replace(' ',"-");
 let fetch=|page:&str|{let out=cmd("curl.exe").args(["-q","-fsSL","--max-time","12","--max-filesize","3500000",&format!("https://dotafuel.com/heroes/{slug}/{page}")]).output().ok()?;out.status.success().then(||Html::parse_document(&String::from_utf8_lossy(&out.stdout)))};
 let items=fetch("items")?;let builds=fetch("builds")?;
 let icon=|s:String|s.split("items/").nth(1).unwrap_or("").split(".png").next().unwrap_or("").chars().take_while(|c|c.is_ascii_alphanumeric()||*c=='_').collect::<String>();
 let options=|section_name:&str|section(&items,section_name,"div.truncate").into_iter().filter_map(|v|{
 let row=ElementRef::wrap(v.parent()?.parent()?)?;let s=clean(row);let pct=s.split_whitespace().filter(|w|w.ends_with('%')||*w=="–").collect::<Vec<_>>();if pct.len()<2{return None}
 let tier=s.split("Tier ").nth(1).and_then(|s|s.chars().next()?.to_digit(10)).unwrap_or(0);
 Some(json!({"name":clean(v),"icon":icon(row.html()),"tier":tier,"share":pct[pct.len()-2],"win":pct.last()}))
 }).collect::<Vec<_>>();
 let mut skills=vec![];let mut talents=vec![];let mut times=vec![];
 for row in section(&builds,"Skill order","div.grid"){
 let cells=row.children().filter_map(ElementRef::wrap).collect::<Vec<_>>();let Some(c)=cells.first()else{continue};
 let parts=c.text().map(str::trim).filter(|s|!s.is_empty()).collect::<Vec<_>>();
 let levels=cells.iter().skip(1).filter_map(|e|clean(*e).parse::<i32>().ok()).collect::<Vec<_>>();
 if let Some(i)=parts.iter().position(|v|matches!(*v,"Q"|"W"|"E"|"R"|"D"|"F")){
 if let Some(name)=parts[i+1..].iter().find(|x|**x!=parts[i]){if !levels.is_empty(){skills.push(json!({"name":name,"hotkey":parts[i],"levels":levels}))}}
 }
 }
 for row in section(&builds,"Talents","div.grid"){
 let c=row.children().filter_map(ElementRef::wrap).map(clean).collect::<Vec<_>>();if c.len()<3{continue}
 if let Ok(level)=c[1].parse::<i32>(){let opts=[0,2].map(|i|{let (name,p)=c[i].rsplit_once(' ').unwrap_or((&c[i],"0"));json!({"name":name,"share":p.trim_end_matches('%').parse::<f32>().unwrap_or_default()})});talents.push(json!({"level":level,"opts":opts}))}}
 for e in section(&builds,"Item build","*"){if let Some(min)=clean(e).strip_suffix(" min").and_then(|v|v.parse::<i32>().ok()){let key=icon(ElementRef::wrap(e.parent()?)?.html());if !key.is_empty(){times.push(json!({"key":key,"min":min}))}}}
 if skills.is_empty()||talents.is_empty(){return None}
 Some(json!({"key":k,"skills":skills,"talents":talents,"timings":times,"neutral":options("Neutral items"),"enchants":options("Enchantments")}))
}

pub fn cache_icons(meta:&V,abilities:Vec<String>,items:Vec<String>){
 let dir=root().join("assets/icons");
 let options=rows(&meta["neutral"]).chain(rows(&meta["enchants"])).map(|v|st(&v["icon"]).to_owned());
 for (folder,key) in abilities.into_iter().map(|k|("abilities",k)).chain(items.into_iter().chain(options).map(|k|("items",k))){
 if key.is_empty()||!key.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){continue}
 let path=dir.join(format!("{key}.png"));
 if path.exists(){continue}
 let url=format!("https://cdn.cloudflare.steamstatic.com/apps/dota2/images/dota_react/{folder}/{key}.png");
 if let Ok(out)=cmd("curl.exe").args(["-q","-fsS","--max-time","4","--max-filesize","524288",&url]).output(){
 if out.status.success()&&out.stdout.starts_with(b"\x89PNG"){let _=fs::write(path,out.stdout);}
 }
 }
}
