use super::*;
const INK:Color32=Color32::from_rgb(16,15,16);
const RIM:Color32=Color32::from_rgb(92,81,62);
const SAND:Color32=Color32::from_rgb(228,202,145);

fn bold(size:f32)->FontId{
 static FOUND:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
 if *FOUND.get_or_init(||Path::new("C:/Windows/Fonts/segoeuib.ttf").exists()){FontId::new(size,FontFamily::Name("hud".into()))}else{FontId::proportional(size)}
}
fn surface(p:&Painter,r:Rect,rad:u8,border:Color32,blur:bool){
 if blur{
 let shadow=epaint::Shadow{offset:[0,2],blur:9,spread:0,color:Color32::from_black_alpha(95)};
 p.add(shadow.as_shape(r,rad));
 }
 p.rect_filled(r,rad,Color32::from_rgb(23,22,25));
 p.rect_stroke(r,rad,(1.,border),StrokeKind::Inside);
}
fn words(p:&Painter,r:Rect,text:&str,size:f32,c:Color32,lines:usize){
 let mut job=egui::text::LayoutJob::simple(text.into(),bold(size),c,r.width());
 job.wrap.max_rows=lines;
 p.with_clip_rect(r).galley(r.min,p.layout_job(job),c);
}
fn wave(p:&Painter,at:Pos2,z:f32,c:Color32){
 for (i,h) in [4.,11.,17.,8.,13.,5.].into_iter().enumerate(){
 let a=at+vec2(i as f32*3.4,0.)*z;
 p.line_segment([a-vec2(0.,h*z/2.),a+vec2(0.,h*z/2.)],(1.7*z,c));
 }
}

impl App{
 fn icon(&mut self,ui:&Ui,r:Rect,key:&str,name:&str,alpha:f32){
 let file=format!("icons/{key}.png");
 if !key.is_empty()&&(self.textures.contains_key(&file)||root().join("assets").join(&file).is_file()){
 if !self.textures.contains_key(&file){self.pic(ui,&file,r,Color32::TRANSPARENT);}
 if let Some(tex)=self.textures.get(&file){
 Image::new((tex.id(),r.size())).corner_radius((r.height()*0.26)as u8).tint(Color32::WHITE.gamma_multiply(alpha)).paint_at(ui,r);
 }
 }else{
 let letters:String=name.split_whitespace().filter_map(|s|s.chars().next()).take(3).collect();
 ui.painter().rect_filled(r,5,EDGE);
 ui.painter().text(r.center(),Align2::CENTER_CENTER,letters,bold(r.height()*0.43),FG);
 }
 }
 /* music island removed */
 /*
 let track=self.player.state.lock().unwrap().clone();
 if track.title.is_empty()||self.editing{self.expanded=false;return}
 let k=game.height()/1080.;
 let size=vec2(406.,195.)*k;
 let anchor=self.island_center(game.size(),k);
 let origin=game.min+(anchor-vec2(size.x/2.,0.)).clamp(Vec2::ZERO,(game.size()-size).max(Vec2::ZERO));
 let view=ViewportBuilder::default().with_title("Tempo Island").with_position(origin).with_inner_size(size).with_decorations(false).with_resizable(false).with_taskbar(false).with_transparent(true).with_always_on_top().with_active(false);
 root.show_viewport_immediate(ViewportId::from_hash_of("tempo_music"),view,|ctx,_|{
 unsafe{
 use windows_sys::Win32::UI::WindowsAndMessaging::*;
 let hwnd=FindWindowW(std::ptr::null(),"Tempo Island\0".encode_utf16().collect::<Vec<_>>().as_ptr());
 let mut pid=0;GetWindowThreadProcessId(hwnd,&mut pid);
 if pid!=std::process::id(){return}
 let style=GetWindowLongW(hwnd,GWL_EXSTYLE);
 let desired=style|(WS_EX_LAYERED|WS_EX_NOACTIVATE) as i32;
 if desired!=style{SetWindowLongW(hwnd,GWL_EXSTYLE,desired);}
 let(mut key,mut alpha,mut flags)=(0,0,0);
 if GetLayeredWindowAttributes(hwnd,&mut key,&mut alpha,&mut flags)==0||flags!=LWA_COLORKEY{
 if SetLayeredWindowAttributes(hwnd,0,255,LWA_COLORKEY)==0{ctx.send_viewport_cmd(ViewportCommand::Visible(false));return}
 }
 }
 self.island(ctx,ctx.screen_rect(),k);
 });
 }
 fn island_center(&self,size:Vec2,k:f32)->Vec2{
 self.o.layout.island_pos.map_or(vec2(size.x/2.,85.*k),|a|vec2(a[0],a[1])*size+vec2(177.*k,0.))
 }
 fn island(&mut self,ctx:&Context,bounds:Rect,k:f32){
 let edit=self.editing;
 let track=self.player.state.lock().unwrap().clone();
 let key=format!("{}|{}",track.artist,track.title);
 if self.cover_key!=key{
 self.textures.remove("media_cover");
 if let Some(img)=track.cover{self.textures.insert("media_cover".into(),ctx.load_texture("cover",img,TextureOptions::LINEAR));}
 self.cover_key=key;
 }
 let expanded=self.expanded;
 let t=ctx.animate_bool_with_time(Id::new("island_open"),expanded,0.24);
 let width=220.+180.*t;
 let height=46.+143.*t;
 let size=vec2(width,height)*k;
 let anchor=if edit||self.preview{self.island_center(bounds.size(),k)}else{vec2(bounds.width()/2.,2.*k)};
 let start=(anchor-vec2(size.x/2.,0.)).clamp(Vec2::ZERO,(bounds.size()-size).max(Vec2::ZERO));
 let r=Rect::from_min_size(bounds.min+start,size);
 let at=|x,y|r.min+vec2(x,y)*k;
 let rect=|x,y,w,h|Rect::from_min_size(at(x,y),vec2(w,h)*k);
 let p=ctx.layer_painter(LayerId::new(Order::Foreground,Id::new("now_playing")));
 let radius=((23.+10.*t)*k)as u8;
 p.rect_filled(r,radius,Color32::from_rgb(5,5,7));
 p.rect_stroke(r,radius,(1.,Color32::from_rgb(50,49,53)),StrokeKind::Inside);
 let art_size=32.+30.*t;
 let art=rect(7.+11.*t,7.+10.*t,art_size,art_size);
 let mut accent=Color32::from_rgb(253,149,174);
 if let Some(tex)=self.textures.get("media_cover"){
 let mut mesh=epaint::RectShape::filled(art,(9.*k)as u8,Color32::WHITE);
 mesh.brush=Some(std::sync::Arc::new(epaint::Brush{fill_texture_id:tex.id(),uv:Rect::from_min_max(Pos2::ZERO,pos2(1.,1.))}));
 p.add(mesh);
 if let Some(img)=self.player.state.lock().unwrap().cover.as_ref(){
 if let Some(col)=img.pixels.iter().step_by(59).max_by_key(|c|c.r().max(c.g()).max(c.b())-c.r().min(c.g()).min(c.b())){
 accent=Color32::from_rgb(col.r().saturating_add(60),col.g().saturating_add(60),col.b().saturating_add(60));
 }}
 }else{
 p.rect_filled(art,9,Color32::from_rgb(102,42,76));p.text(art.center(),Align2::CENTER_CENTER,"♪",FontId::proportional(21.*k),FG);
 }
 let time=ctx.input(|i|i.time);
 let text=|area:Rect,s:&str,sz:f32,c:Color32|{
 let g=p.layout_no_wrap(s.to_owned(),bold(sz*k),c);
 let gap=28.*k;
 let offset=if g.size().x>area.width(){((time as f32)*28.*k)%(g.size().x+gap)}else{0.};
 let clip=p.with_clip_rect(area);
 let pos=area.left_center()-vec2(offset,g.size().y/2.);
 if offset>0.{clip.galley(pos+vec2(g.size().x+gap,0.),g.clone(),c);}
 clip.galley(pos,g,c);
 };
 let title=if track.title.is_empty(){"Dynamic Island"}else{&track.title};
 let sub=if track.title.is_empty(){"Нет активного плеера"}else if t<0.5&&!track.line.is_empty(){&track.line}else{&track.artist};
 text(rect(48.+45.*t,6.+13.*t,121.+111.*t,17.+9.*t),title,13.+5.*t,FG);
 text(rect(48.+45.*t,23.+22.*t,121.+111.*t,16.+6.*t),sub,11.+3.*t,Color32::from_gray(172));
 for (j,peak) in track.peaks.iter().enumerate(){
 let v=if track.playing{*peak}else{0.};
 let bar=3.+v*(13.+9.*t)*(0.65+0.35*(time as f32*10.+j as f32*1.6).sin());
 p.rect_filled(rect(width-43.-14.*t+j as f32*3.65,23.+20.*t-bar/2.,2.55,bar),2,accent);}
 if edit{self.clip_rects.push(r.expand(3.));}
 let header=Rect::from_min_size(r.min,vec2(r.width(),(46.+36.*t)*k));
 let hover=ctx.input(|i|i.pointer.hover_pos().is_some_and(|pt|header.contains(pt)));
 if hover{ctx.set_cursor_icon(CursorIcon::PointingHand);}
 if edit{
 Area::new(Id::new("move_island")).fixed_pos(header.min).movable(false).order(Order::Foreground).show(ctx,|ui|{
 let (_,drag)=ui.allocate_exact_size(header.size(),Sense::click_and_drag());
 if drag.dragged(){
 let pos=(anchor+ui.input(|a|a.pointer.delta())-vec2(177.*k,0.))/bounds.size();
 self.o.layout.island_pos=Some([pos.x,pos.y]);}
 if drag.clicked(){self.expanded=!expanded;}
 });
 }else if hover&&ctx.input(|i|i.pointer.primary_clicked()){self.expanded=!expanded;}
 if t>0.94{
 if !track.line.is_empty(){text(rect(20.,79.,360.,20.),&track.line,14.,accent);}
 let cy=if track.line.is_empty(){93.}else{108.};
 let info=|x,y,s:&str|{p.text(at(x,y),Align2::CENTER_CENTER,s,bold(12.*k),Color32::from_gray(185));};
 info(40.,cy,&clock(track.seconds));info(361.,cy,&clock(track.duration));
 p.rect_filled(rect(69.,cy-2.,262.,4.),2,Color32::from_gray(56));
 if track.progress>0.{p.rect_filled(rect(69.,cy-2.,262.*track.progress,4.),2,FG);}
 let y=144.;
 for dir in [-1,1]{
 let x=if dir<0{45.}else{108.};let d=dir as f32;
 let hit=ctx.input(|i|i.pointer.hover_pos().is_some_and(|pt|pt.distance(at(x,y))<25.*k));
 if hit{p.circle_filled(at(x,y),23.*k,Color32::from_gray(42));ctx.set_cursor_icon(CursorIcon::PointingHand);}
 p.add(Shape::convex_polygon(vec![at(x-9.*d,y-10.),at(x+6.*d,y),at(x-9.*d,y+10.)],FG,Stroke::NONE));
 p.line_segment([at(x+9.*d,y-9.),at(x+9.*d,y+9.)],(3.*k,FG));
 if hit&&ctx.input(|i|i.pointer.primary_clicked()){let _=self.player.tx.send(dir);}
 }
 let volume=rect(167.,y-17.,202.,34.);
 p.rect_filled(volume,17,Color32::from_gray(44));
 if let Some(v)=track.volume{
 if v>0.{p.rect_filled(rect(167.,y-17.,202.*v,34.),17,FG);}
 p.text(volume.center(),Align2::CENTER_CENTER,format!("{} %",(v*100.).round() as i32),bold(14.*k),if v>0.53{Color32::from_gray(10)}else{Color32::from_gray(165)});
 if let Some(pt)=ctx.input(|i|i.pointer.interact_pos()).filter(|pt|volume.contains(*pt)){
 ctx.set_cursor_icon(CursorIcon::PointingHand);
 if ctx.input(|i|i.pointer.primary_down()||i.pointer.primary_clicked()){
 let value=((pt.x-volume.left())/volume.width()*100.).round() as i32;
 if value!=(v*100.).round()as i32{let _=self.player.tx.send(1000+value);}
 }}
 }else{info(268.,y,"Микшер недоступен");}
 p.rect_filled(rect(168.,178.,64.,3.),2,Color32::from_gray(91));
 if ctx.input(|i|i.pointer.primary_clicked()&&i.pointer.hover_pos().is_some_and(|pt|rect(140.,164.,120.,24.).contains(pt))){self.expanded=false;}
 }
 if track.playing||expanded{ctx.request_repaint_after(Duration::from_millis(40));}
 }
 */
 pub(super) fn overlay(&mut self,ctx:&Context,s:&V){
 let bounds=ctx.screen_rect();
 let h=bounds.height();let w=bounds.width();let k=h/1080.;
 let edit=self.editing;let urgent=s["urgent"]==true;
 let tone=if urgent{HOT}else{SAND};
 let t=n(&s["t"]);
 let skill=st(&s["skill"]);let talent=st(&s["talent"]);
 let log:Vec<_>=rows(&s["events"]).skip(1).filter(|e|e["text"]!="Добивай крипов. Не преследуй героя.").take(3).collect();
 let hist=self.o.layout.history&&!log.is_empty()&&!self.game.draft;
 let remaining:Vec<_>=rows(&s["times"]).filter(|v|v["actual"].is_null()).take(5).collect();
 if !edit&&self.o.layout.show[2]&&n(&s["hp"])>0&&self.o.layout.opacity[2]>0.{
 if let Some(offset)=s["button_x"].as_i64(){
 let center=bounds.min+vec2(w/2.+offset as f32*k,h-109.*k);
 let frame=Rect::from_center_size(center,Vec2::splat(if offset.abs()<=10||offset.abs()==65{54.}else{56.}*k));
 ctx.layer_painter(LayerId::background()).rect_stroke(frame,6,(1.6*k,GOLD.gamma_multiply(self.o.layout.opacity[2])),StrokeKind::Inside);
 }}
 let caption=if edit||self.preview{st(&s["tip"])}else if let Some((text,until))=&self.caption{
 if *until>Instant::now()&&self.o.voice>0&&self.o.volume>0.&&s["paused"]!=true{
 ctx.request_repaint_after(until.saturating_duration_since(Instant::now()));text.as_str()
 }else{""}
 }else{""};
 let caption=caption.to_owned();let blur=self.o.layout.blur;
 let backdrop=if blur&&!self.preview&&self.o.vision{
 if let Some(img)=self.glass.lock().unwrap().take(){
 if let Some(tex)=self.textures.get_mut("glass"){tex.set(img,TextureOptions::LINEAR)}
 else{self.textures.insert("glass".into(),ctx.load_texture("glass",img,TextureOptions::LINEAR));}
 }
 self.textures.get("glass").map(TextureHandle::id)
 }else{None};
 let plate=|p:&Painter,r:Rect,rad:u8,c:Color32|{
 surface(p,r,rad,c,blur);
 if let Some(id)=backdrop{
 let uv=|pt:Pos2|((pt-bounds.min)/bounds.size()).to_pos2();
 let inner=r.shrink(1.);

 let mut shape=epaint::RectShape::filled(inner,rad,Color32::from_white_alpha(42));
 shape.brush=Some(std::sync::Arc::new(epaint::Brush{fill_texture_id:id,uv:Rect::from_min_max(uv(inner.min),uv(inner.max))}));
 p.add(shape);
 }
 };
 for i in 0..8{
 if !edit&&(!self.o.layout.show[i]||self.game.draft&&i!=0||match i{
 1=>remaining.is_empty(),2=>skill.is_empty()&&talent.is_empty(),3=>st(&s["neutral"]).is_empty(),
 4=>s["lane"].is_null()||t>625,7=>caption.is_empty(),_=>false}){continue}
 let z=k*self.o.layout.scale[i];
 let sz=[vec2(418.,if hist{273.}else{112.}),vec2(323.,80.),vec2(306.,76.),vec2(203.,122.),vec2(310.,103.),Vec2::splat(281.),vec2(88.,28.),vec2(412.,82.)][i]*z;
 let x=w/2.;
 let anchor=match i{
 0=>vec2(w-sz.x-24.*k,13.*k),1=>vec2(x+200.*k,h-184.*k),2=>vec2(x-218.*k-sz.x/2.,h-273.*k),
 3=>vec2(x+200.*k,h-315.*k),4=>vec2(20.*k,155.*k),
 5=>vec2(if self.o.right{w-sz.x}else{0.},h-sz.y),6=>vec2(x-sz.x/2.,49.*k),
 _=>vec2(x-218.*k-sz.x/2.,h-365.*k)};
 let max=(bounds.size()-sz).max(Vec2::ZERO);
 let start=self.o.layout.pos[i].map_or(anchor,|a|vec2(a[0],a[1])*bounds.size()).clamp(Vec2::ZERO,max);
 Area::new(Id::new(("block",i))).fixed_pos(bounds.min+start).movable(false).interactable(edit).order(Order::Middle).show(ctx,|ui|{
 let (r,response)=ui.allocate_exact_size(sz,if edit{Sense::click_and_drag()}else{Sense::hover()});
 if edit&&(response.clicked()||response.dragged()){self.active=i;if response.dragged(){
 let dest=(start+ui.input(|a|a.pointer.delta())).clamp(Vec2::ZERO,max)/bounds.size();
 self.o.layout.pos[i]=Some([dest.x,dest.y]);}}
 ui.set_opacity(self.o.layout.opacity[i].max(if edit{0.4}else{0.}));
 let p=ui.painter();
 let at=|x,y|r.min+vec2(x,y)*z;
 let rect=|x,y,w,h|Rect::from_min_size(at(x,y),vec2(w,h)*z);
 let txt=|x,y,v:&str,size,c|{p.text(at(x,y),Align2::LEFT_CENTER,v,bold(size*z),c);};
 let mid=|x,y,v:&str,size,c|{p.text(at(x,y),Align2::CENTER_CENTER,v,bold(size*z),c);};
 match i{
 0=>{
 let head=rect(0.,0.,418.,108.);
 plate(p,head,19,RIM);
 for j in 0..3{let a=at(310.+j as f32*31.,102.);p.line_segment([a,a+vec2(29.,-93.)*z],(15.*z,Color32::from_rgb(44,37,28)));}
 p.line_segment([at(22.,2.),at(396.,2.)],(3.*z,tone));
 if self.game.draft{
 txt(20.,20.,"ВЫБОР ГЕРОЯ",14.,SAND);
 for (j,(key,_)) in self.db.picks(self.o.role,&self.game.ally,&self.game.enemy,&self.o.pool).iter().take(4).enumerate(){
 self.pic(ui,&format!("heroes/{}.png",short(key)),rect(19.+j as f32*97.,38.,90.,51.),FG);}
 }else{
 txt(21.,21.,if urgent{"ОПАСНОСТЬ"}else if s["rune"].is_string(){"РУНЫ"}else if !st(&s["matchup"]).is_empty(){"НА ЛИНИИ"}else{"ЦЕЛЬ"},14.,tone);
 let goal=if urgent&&!st(&s["matchup"]).is_empty()&&n(&s["hp"])>30&&s["danger"]!=true{st(&s["matchup"])}else if urgent{st(&s["tip"])}else if !st(&s["objective"]).is_empty(){st(&s["objective"])}else if s["rune"].is_string(){st(&s["rune"])}else if !st(&s["matchup"]).is_empty(){st(&s["matchup"])}else if t<600{match n(&s["position"]){1=>"Получать золото и опыт на миде",3|4=>"Защищать кора и держать обзор",_=>"Стабильно добивать крипов на линии"}}else if n(&s["position"])>=3{"Держать обзор рядом с командой"}else{"Фармить безопасные волны и лес"};
 words(p,rect(20.,34.,380.,62.),goal,if goal.chars().count()>95{14.}else if goal.chars().count()>50{16.}else{20.}*z,FG,3);
 if hist{
 plate(p,rect(0.,116.,418.,154.),16,Color32::from_gray(53));
 for (j,v) in log.iter().enumerate(){let y=124.+j as f32*48.;
 txt(16.,y+11.,&clock(n(&v["t"])),13.,SAND);
 words(p,rect(70.,y,332.,42.),st(&v["text"]),15.*z,[FG,DIM,Color32::from_gray(149)][j],2);
 if j<2{p.line_segment([at(16.,y+43.),at(402.,y+43.)],(1.,Color32::from_gray(42)));}}
 }
 }}
 1=>{
 if remaining.is_empty(){plate(p,r,12,RIM);txt(14.,38.,"План покупок выполнен",16.,SAND);}
 else{
 p.line_segment([at(20.,34.),at(64.+(remaining.len()-1) as f32*60.,34.)],(2.*z,RIM));
 for (j,v) in remaining.iter().enumerate(){
 let x=if j==0{0.}else{94.+(j-1)as f32*59.};
 let a=if j==0{62.}else{46.-(j-1)as f32*4.};
 let b=rect(x,34.-a*0.35,a,a*0.7);
 plate(p,b.expand(3.*z),9,if j==0{SAND}else{RIM});
 self.icon(ui,b,st(&v["key"]),st(&v["name"]),1.-j as f32*0.12);
 let eta=if v["eta"].is_number(){format!("≈ {}",clock(n(&v["eta"])))}else{"—".into()};
 plate(p,rect(x+a/2.-27.,60.,54.,19.),6,INK);
 mid(x+a/2.,69.,&eta,12.,if j==0{SAND}else{FG});
 if j==0{let c=at(64.,20.);p.circle_filled(c,20.*z,INK);p.circle_stroke(c,19.*z,(2.*z,RIM));
 let cost=n(&s["gold"])+n(&v["left"]);
 let f=n(&s["gold"]) as f32/cost.max(1)as f32;
 p.add(Shape::line((0..=32).map(|l|c+Vec2::angled(-1.57+6.283*f*l as f32/32.)*19.*z).collect(),Stroke::new(2.5*z,SAND)));
 mid(64.,20.,&n(&v["left"]).to_string(),12.,GOLD);}
 }
 }}
 2=>{
 let name=skill.split_once("· ").map_or(skill,|(_,n)|n.trim());
 let talent_only=!talent.is_empty()&&skill.is_empty();
 if !talent_only{
 let title=if skill.is_empty(){"Прокачка".into()}else{format!("Прокачай: {name}")};
 let width=(p.layout_no_wrap(title.clone(),bold(14.*z),FG).size().x/z+50.).min(280.);
 let x=(306.-width)/2.;
 plate(p,rect(x,0.,width,33.),16,RIM);
 if skill.is_empty(){mid(x+17.,16.,"+",18.,SAND);}else{self.icon(ui,rect(x+5.,5.,23.,23.),st(&s["ability"]),name,1.);}
 words(p,rect(x+34.,6.,width-39.,22.),&title,14.*z,FG,1);
 }
 if !talent.is_empty(){
 let width=(p.layout_no_wrap(talent.into(),bold(13.*z),SAND).size().x/z+26.).min(255.);
 let x=(306.-width)/2.;let y=if talent_only{1.}else{37.};
 plate(p,rect(x,y,width,32.),15,RIM);words(p,rect(x+12.,y+6.,width-24.,21.),talent,13.*z,SAND,1);}
 }
 3=>{
 plate(p,r,17,Color32::from_gray(58));
 txt(9.,14.,&format!("ТИР {}  Приоритет →",n(&s["tier"])),12.,FG);
 txt(155.,14.,"ЧАРЫ",12.,DIM);
 p.line_segment([at(149.,7.),at(149.,115.)],(1.,Color32::from_gray(49)));
 for (j,v) in rows(&s["priority"]).enumerate(){
 let x=9.+(j%4) as f32*35.;let y=27.+(j/4) as f32*46.;
 self.icon(ui,rect(x,y,29.,26.),st(&v["icon"]),st(&v["name"]),1.);
 mid(x+14.,y+34.,&v["points"].to_string(),13.,if j==0{GREEN}else{SAND});}
 if rows(&s["priority"]).next().is_none(){txt(12.,57.,"Нет данных о тире",13.,DIM);}
 if let Some(v)=rows(&s["enchant"]).next(){self.icon(ui,rect(160.,27.,32.,29.),st(&v["icon"]),st(&v["name"]),1.);}
 }
 4=>{
 plate(p,r,16,RIM);txt(15.,18.,"ЛИНИЯ    /    10:00",13.,SAND);
 let lane=&s["lane"];
 if lane.is_null(){txt(15.,55.,"Итог появится на 10-й минуте",16.,DIM);}else{
 for (j,(title,field)) in [("Добивания","lh"),("Денаи","dn"),("Смерти","deaths")].iter().enumerate(){
 let x=15.+j as f32*100.;txt(x,51.,&lane[*field].to_string(),24.,if j==0&&n(&lane["lh"])<n(&lane["goal"]){HOT}else{FG});txt(x,81.,title,13.,DIM);}}
 }
 5=>self.map(ui,r,s,true),
 6=>{
 plate(p,r,16,RIM);
 let c=at(17.,12.);
 p.add(Shape::line(vec![at(12.,7.),at(22.,7.),at(21.,14.),at(17.,17.),at(13.,14.),at(12.,7.)],Stroke::new(1.5*z,SAND)));
 for x in [-5.,5.]{p.circle_stroke(c+vec2(x,-2.)*z,3.*z,(1.*z,SAND));}
 p.line_segment([at(17.,17.),at(17.,21.)],(1.5*z,SAND));p.line_segment([at(13.,21.),at(21.,21.)],(1.5*z,SAND));
 mid(55.,14.,&format!("≈{}%",n(&s["chance"])),16.,FG);
 }
 _=>{
 let tip=caption.as_str();
 let galley=p.layout(tip.into(),bold(17.*z),FG,351.*z);
 let height=(galley.size().y+18.*z).min(r.height());
 plate(p,Rect::from_min_size(r.min,vec2(r.width(),height)),13,if urgent{HOT}else{Color32::from_gray(42)});
 wave(p,at(15.,20.),z,tone);
 words(p,rect(45.,8.,351.,73.),tip,17.*z,FG,3);
 }
 }
 if edit{self.clip_rects.push(r.expand(4.));p.rect_stroke(r,10,(if i==self.active{2.}else{1.},if i==self.active{GOLD}else{DIM}),StrokeKind::Inside);}
 });
 }
 }
}
