use super::*;
#[path="hud.rs"] mod hud;
const BG:Color32=Color32::from_rgb(13,15,21);
const PANEL:Color32=Color32::from_rgb(25,28,37);
const EDGE:Color32=Color32::from_rgb(46,50,62);
const DIM:Color32=Color32::from_rgb(166,173,193);
const FG:Color32=Color32::from_rgb(245,245,251);
const HOT:Color32=Color32::from_rgb(255,104,101);
const GOLD:Color32=Color32::from_rgb(252,199,95);
const GREEN:Color32=Color32::from_rgb(97,219,177);
const PAGES:[&str;9]=["Матч","Драфт","Разборы","ИИ-тренер","Статистика","Прокачка","Тренировки","Сборка","Настройки"];
const BLOCKS:[&str;8]=["Цель","Покупки","Прокачка","Нейтралки","Итог линии","Миникарта","Победа","Совет"];
const VOICES:[&str;5]=["Выкл.","Аки","Ирина","Денис","Руслан"];
const RANKS:[&str;9]=["Свои игры","Рекрут","Страж","Рыцарь","Герой","Легенда","Властелин","Божество","Титан"];
fn label(s:impl Into<String>,size:f32,c:Color32)->RichText{RichText::new(s).size(size).color(c)}
fn card()->Frame{Frame::new().fill(PANEL).inner_margin(18).corner_radius(15).stroke(Stroke::new(1_f32,EDGE))}
fn pair(ui:&mut Ui,a:&str,b:impl Into<String>,color:Color32){ui.vertical(|ui|{ui.label(label(a,12.,DIM));ui.label(label(b,20.,color).strong());});}
fn caption(ui:&mut Ui,s:&str){ui.label(label(s,12.,GOLD).strong());}
fn action(ui:&mut Ui,s:&str)->bool{ui.add(Button::new(label(s,14.,Color32::BLACK).strong()).fill(GOLD).corner_radius(8)).clicked()}
pub fn style(ctx:&Context){
 let mut f=FontDefinitions::default();
 if let Ok(bytes)=fs::read("C:/Windows/Fonts/segoeui.ttf"){f.font_data.insert("segoe".into(),FontData::from_owned(bytes).into());f.families.get_mut(&FontFamily::Proportional).unwrap().insert(0,"segoe".into());}
 if let Ok(bytes)=fs::read("C:/Windows/Fonts/segoeuib.ttf"){
 f.font_data.insert("bold".into(),FontData::from_owned(bytes).into());
 let mut family=f.families[&FontFamily::Proportional].clone();family.insert(0,"bold".into());
 f.families.insert(FontFamily::Name("hud".into()),family);
 }ctx.set_fonts(f);
 let mut v=Visuals::dark();v.panel_fill=BG;v.window_fill=PANEL;v.extreme_bg_color=BG;v.override_text_color=Some(FG);
 v.widgets.inactive.bg_fill=EDGE;v.widgets.inactive.weak_bg_fill=EDGE;v.widgets.hovered.weak_bg_fill=Color32::from_rgb(65,64,82);v.selection.bg_fill=Color32::from_rgb(111,51,63);v.selection.stroke=Stroke::new(1_f32,HOT);ctx.set_visuals(v);
 ctx.style_mut(|s|{s.spacing.item_spacing=vec2(9.,9.);s.spacing.button_padding=vec2(12.,7.);s.text_styles.insert(TextStyle::Body,FontId::proportional(15.));s.text_styles.insert(TextStyle::Button,FontId::proportional(14.));})
}
fn draw(p:&Painter,r:Rect,s:&str,size:f32,c:Color32){p.text(r.left_center(),Align2::LEFT_CENTER,s,FontId::proportional(size),c);}
impl App{
 fn pic(&mut self,ui:&Ui,path:&str,r:Rect,c:Color32){
 if !self.textures.contains_key(path){
 if !path.chars().all(|c|c.is_ascii_alphanumeric()||"/_.".contains(c))||path.contains(".."){return}
 let source=path.strip_prefix("lost/").or_else(||path.strip_prefix("dead/")).unwrap_or(path);
 let Ok(img)=image::open(root().join("assets").join(source))else{return};
 let mut im=img.to_rgba8();
 if source!=path{
 for pixel in im.pixels_mut(){
 let [r,g,b,a]=pixel.0;
 let light=r.max(g).max(b);
 let bright=light.saturating_add(light/3);
 pixel.0=if path.starts_with("lost/"){[bright,light/4,light/5,a]}else{[light,light,light,a]};
 }}
 let tex=ui.ctx().load_texture(path,ColorImage::from_rgba_unmultiplied([im.width()as _,im.height()as _],&im),TextureOptions::LINEAR);self.textures.insert(path.into(),tex);}
 let tex=&self.textures[path];ui.painter().image(tex.id(),r,Rect::from_min_max(Pos2::ZERO,pos2(1.,1.)),c);
 }
 fn hero(&mut self,ui:&Ui,r:Rect,k:&str){
 let p=ui.painter();p.rect_filled(r,18,Color32::from_rgb(37,34,48));
 let end=r.right();let mut mesh=Mesh::default();for (pos,color) in [(r.left_top(),PANEL),(r.right_top(),Color32::from_rgb(133,49,60)),(r.right_bottom(),Color32::from_rgb(201,68,64)),(r.left_bottom(),PANEL)]{mesh.colored_vertex(pos,color)}mesh.add_triangle(0,1,2);mesh.add_triangle(0,2,3);p.add(mesh);
 for i in 0..10{let x=end-36.*i as f32;p.line_segment([pos2(x,r.top()),pos2(x-78.,r.bottom())],Stroke::new(1_f32,Color32::from_white_alpha(18)));}
 let art=match short(k){"slark"=>"slark.png".to_string(),"juggernaut"|""=>"jug.png".into(),name=>format!("heroes/{name}.png")};
 let w=r.height()*if art.starts_with("heroes"){1.77}else{1.15};let rect=Rect::from_min_size(pos2(end-w-16.,r.top()),vec2(w,r.height()));
 self.pic(ui,&art,rect,Color32::WHITE);
 let s=&self.game.s;let idle=s.is_null();
 let text=|x,y,s:&str,z,c|{p.text(r.min+vec2(x,y),Align2::LEFT_TOP,s,FontId::proportional(z),c);};
 text(24.,17.,if idle{"TEMPO    /    ПОДГОТОВКА"}else{st(&s["role"])},14.,GOLD);
 text(24.,42.,if idle{"Готов к линии"}else{st(&s["hero"])},34.,FG);
 if idle{text(24.,105.,"Выбери героя в Dota 2 или открой демо",16.,DIM)}else{
 for (i,(a,b)) in [("У / С / П",kda(s)),("Крипы",format!("{} / {}",s["lh"],s["dn"])),("Золото",s["gold"].to_string()),("GPM",s["gpm"].to_string()),("HP",format!("{}%",s["hp"])),("Мана",format!("{}%",s["mp"]))].iter().enumerate(){let x=24.+i as f32*87.;text(x,94.,a,12.,DIM);text(x,113.,b,18.,FG)}
 }
 }
 fn map(&mut self,ui:&Ui,r:Rect,s:&V,hud:bool){
 if !hud{self.pic(ui,if s["mapName"]=="hero_demo_frostivus"{"frost.png"}else{"map.png"},r,Color32::from_gray(200))}
 let p=ui.painter().with_clip_rect(r);let sz=r.width();let (x,y,w)=match st(&s["mapName"]){"hero_demo_main"=>(5312.,4448.,8896.),"hero_demo_frostivus"=>(4416.,3968.,7999.),_=>(9472.,9472.,18944.)};
 let pos=|v:&V|r.min+vec2((n(&v["x"])as f32+x)/w,(y-n(&v["y"])as f32)/w)*sz;
 let al=self.o.alpha;let on=self.o.layers;
 if on[1]&&!matches!(st(&s["call"]["kind"]),"Назад"|"Атака"){let mut a=pos(&s["me"]);for (i,v) in rows(&s["path"]).enumerate(){let b=pos(v);let c=GOLD.gamma_multiply(al[1]);p.line_segment([a,b],(2.,c));p.circle_filled(b,9.,c);p.text(b,Align2::CENTER_CENTER,i+1,FontId::proportional(12.),BG);a=b}
 let trail=rows(&s["trail"]).map(pos).collect::<Vec<_>>();for pair in trail.windows(2){p.line_segment([pair[0],pair[1]],(2.,GOLD));}}
 if on[2]{for v in rows(&s["wards"]).chain(rows(&s["spots"])){let c=if v["key"].is_null(){GOLD}else if v["team"]==s["me"]["team"]{GREEN}else{HOT};p.circle_stroke(pos(v),8.,(2.,c.gamma_multiply(al[2])));p.circle_filled(pos(v),2.,c);}}
 if on[3]&&s["call"].is_null()&&!s["end"].is_null(){let c=if s["danger"]==true{HOT}else{GREEN};p.arrow(pos(&s["me"]),pos(&s["end"])-pos(&s["me"]),(2.,c.gamma_multiply(al[3])));}
 if !hud{for v in rows(&s["visible"]).chain(std::iter::once(&s["me"])){if !v["key"].is_string(){continue}let b=pos(v);p.circle_filled(b,14.,if v["team"]==s["me"]["team"]{GREEN}else{HOT});self.pic(ui,&format!("markers/{}.png",short(st(&v["key"]))),Rect::from_center_size(b,Vec2::splat(25.)),Color32::WHITE);}}
 for v in rows(&s["missing"]){let dead=v["dead"]==true;let layer=if dead{4}else{0};if !on[layer]{continue}
 let d=(sz*0.113).clamp(23.,43.);let a=al[layer];if a<=0.{continue}
 let b=pos(v).clamp(r.min+Vec2::splat(d*0.53),r.max-vec2(d*0.53,d*1.22));
 let color=if dead{Color32::from_gray(174)}else{Color32::WHITE};
 p.circle_filled(b,d*0.49,Color32::from_rgb(38,11,13).gamma_multiply(a));
 self.pic(ui,&format!("{}/markers/{}.png",if dead{"dead"}else{"lost"},short(st(&v["key"]))),Rect::from_center_size(b,Vec2::splat(d)),color.gamma_multiply(a));
 let num=if dead{if v["until"].is_null(){"☠".into()}else{format!("☠ {}",(n(&v["until"])-n(&s["t"])).max(0))}}else{(n(&s["t"])-n(&v["t"])).to_string()};
 let c=b+vec2(0.,d*0.81);let font=FontId::new(d*0.56,FontFamily::Name("hud".into()));
 let text=p.layout_no_wrap(num,font,if dead{DIM}else{FG}.gamma_multiply(a));
 let badge=Rect::from_center_size(c,vec2(text.size().x+d*0.32,d*0.78));
 p.rect_filled(badge,16,Color32::from_gray(15).gamma_multiply(a));p.galley(c-text.size()*0.5,text,FG);}
 if on[3]&&s["call"].is_object(){
 let dest=pos(&s["call"]);let kind=st(&s["call"]["kind"]);
 let col=match kind{"Назад"=>GREEN,"Атака"=>HOT,_=>GOLD}.gamma_multiply(al[3]);
 let from=pos(&s["me"]);if dest.distance(from)>14.{p.arrow(from,dest-from,(1.8,col));}
 p.circle_stroke(dest,11.,(2.,col));p.circle_filled(dest,3.,col);
 let c=[vec2(0.,-23.),vec2(0.,23.),vec2(43.,0.),vec2(-43.,0.)].into_iter().map(|d|dest+d)
 .find(|&c|r.shrink2(vec2(28.,10.)).contains(c)&&!rows(&s["missing"]).any(|v|Rect::from_center_size(c,vec2(82.,58.)).contains(pos(v)+vec2(0.,10.))))
 .unwrap_or_else(||pos2(r.center().x,r.top()+10.));
 p.rect_filled(Rect::from_center_size(c,vec2(55.,19.)),9,BG.gamma_multiply(al[3]));
 p.text(c,Align2::CENTER_CENTER,kind,FontId::proportional(13.),col);}
 }
 fn buys(&mut self,ui:&Ui,r:Rect,s:&V,scale:f32){
 for (i,v) in rows(&s["times"]).take(6).enumerate(){let w=(r.width()/6.).min(66.*scale);let x=r.left()+w*(i as f32+0.5);let b=Rect::from_center_size(pos2(x,r.top()+w*0.35),vec2(w*0.89,w*0.63));let k=st(&v["key"]);
 let path=format!("icons/{k}.png");
 self.pic(ui,&path,b,FG);
 if !self.textures.contains_key(&path){ui.painter().rect_filled(b,4,EDGE);ui.painter().text(b.center(),Align2::CENTER_CENTER,st(&v["name"]).split_whitespace().filter_map(|s|s.chars().next()).collect::<String>(),FontId::proportional(14.),FG);}
 let actual=v["actual"].is_number();let time=if actual{clock(n(&v["actual"]))}else if v["eta"].is_number(){clock(n(&v["eta"]))}else{"—".into()};
 ui.painter().text(b.center_bottom()+vec2(0.,4.),Align2::CENTER_TOP,time,FontId::proportional(12.*scale),if actual{GREEN}else{GOLD});}
 }
 fn live(&mut self,ui:&mut Ui){
 let s=self.game.s.clone();let (r,_)=ui.allocate_exact_size(vec2(ui.available_width(),158.),Sense::hover());self.hero(ui,r,st(&s["me"]["key"]));
 ui.add_space(5.);
 let width=ui.available_width();let map=(width*0.38).min(410.);
 ui.horizontal_top(|ui|{
 ui.allocate_ui_with_layout(vec2(width-map-12.,0.),Layout::top_down(Align::Min),|ui|{
 card().show(ui,|ui|{ui.set_min_width(ui.available_width());caption(ui,if s["urgent"]==true{"●  ОПАСНОСТЬ"}else{"ТРЕНЕР    /    СЕЙЧАС"});
 ui.label(label(if s.is_null(){"Жду данные матча"}else{st(&s["tip"])},22.,FG).strong());
 ui.label(label(if s.is_null(){"В демо можно проверить подсказки, карту и разбор линии."}else{st(&s["why"])},14.,DIM));
 if s.is_null(){ui.horizontal(|ui|{if action(ui,"Открыть демо"){self.demo()}if ui.button("Подобрать героя").clicked(){self.page=1}});}
 });
 card().show(ui,|ui|{ui.set_min_width(ui.available_width());caption(ui,"СЛЕДУЮЩАЯ ПОКУПКА");
 if let Some(v)=rows(&s["times"]).find(|v|v["actual"].is_null()){ui.horizontal(|ui|{ui.label(label(st(&v["name"]),19.,FG));ui.label(label(format!("ещё {} золота",v["left"]),14.,GOLD));});
 let (r,_)=ui.allocate_exact_size(vec2(ui.available_width(),66.),Sense::hover());self.buys(ui,r,&s,1.);
 for v in rows(&s["reasons"]).take(2){ui.label(label(st(v),13.,DIM));}
 }else{ui.label("План появится после выбора героя.");}if ui.button("Настроить сборку   →").clicked(){self.page=7}});
 card().show(ui,|ui|{ui.set_min_width(ui.available_width());caption(ui,"СПОСОБНОСТИ И НЕЙТРАЛКИ");
 for k in ["skill","talent","neutral"]{if !st(&s[k]).is_empty(){ui.label(st(&s[k]));}}
 if ui.button("Сравнить варианты   →").clicked(){self.page=5}});
 });
 ui.vertical(|ui|{card().show(ui,|ui|{caption(ui,"ТАКТИЧЕСКАЯ КАРТА");let (r,_)=ui.allocate_exact_size(Vec2::splat(map-40.),Sense::hover());self.map(ui,r,&s,false);
 ui.set_width(map-40.);ui.label(label("Золото — маршрут фарма. Под портретом указано время с последнего появления.",13.,DIM));
 if ui.button("Настроить оверлей").clicked(){self.editing=true}
 });});
 });
 }

 fn hud(&mut self,ctx:&Context){
 // Color-key fallback: some Windows OpenGL drivers present transparent pixels as black.
 unsafe {
 use windows_sys::Win32::UI::WindowsAndMessaging::*;
 let title:Vec<u16>="Tempo HUD\0".encode_utf16().collect();
 let hwnd=FindWindowW(std::ptr::null(),title.as_ptr());
 let mut pid=0;GetWindowThreadProcessId(hwnd,&mut pid);
 if !hwnd.is_null()&&pid==std::process::id(){
 let (mut color,mut alpha,mut flags)=(0,0,0);
 let opacity=if self.editing{255}else{(self.o.layout.glass.clamp(0.35,1.)*255.).round() as u8};
 if GetLayeredWindowAttributes(hwnd,&mut color,&mut alpha,&mut flags)==0||flags!=(LWA_COLORKEY|LWA_ALPHA)||alpha!=opacity {
 let style=GetWindowLongW(hwnd,GWL_EXSTYLE);
 SetWindowLongW(hwnd,GWL_EXSTYLE,style|WS_EX_LAYERED as i32);
 if SetLayeredWindowAttributes(hwnd,0,opacity,LWA_COLORKEY|LWA_ALPHA)==0{ctx.send_viewport_cmd(ViewportCommand::Visible(false));}
 }
 }
 }
 let bounds=ctx.screen_rect();let edit=self.editing;let mut s=self.game.s.clone();
 if edit&&s.is_null(){let mut g=Game::default();g.tick(&self.db,&sample(),&self.o,&V::Null);s=g.s}
 self.clip_rects.clear();
 self.overlay(ctx,&s);
 if edit{
 let menu=Window::new("TEMPO  /  РАССТАНОВКА").collapsible(false).resizable(false).default_pos(bounds.center()-vec2(180.,160.)).frame(Frame::window(&ctx.style()).fill(Color32::from_rgb(23,26,38)).stroke(Stroke::new(1_f32,GOLD)).corner_radius(16).inner_margin(20)).show(ctx,|ui|{
 ui.label(label("Перетащи карточку в нужное место",14.,DIM));ui.add_space(8.);
 let o=&mut self.o.layout;
 ui.horizontal_wrapped(|ui|{ui.set_max_width(360.);for (i,b) in BLOCKS.iter().enumerate(){ui.selectable_value(&mut self.active,i,*b);}});
 ui.add(Slider::new(&mut o.glass,0.35..=1.).text("Непрозрачность HUD"));ui.checkbox(&mut o.blur,"Блюр и мягкие края");
 ui.checkbox(&mut o.history,"Последние советы под целью");
 if ui.button("Вернуть прежнюю расстановку").clicked(){for j in 0..6{o.pos[j]=Some(self.o.pos[j]);o.scale[j]=self.o.scale[j];}}
 if self.active==3{ui.label("Приоритет от 0 до 100 по герою и соперникам. 100 — лучший вариант.");}
 if self.active==6{ui.label("≈ Оценка по счёту команд или личным убийствам, смертям и помощи.");}
 let i=self.active;ui.checkbox(&mut o.show[i],"Показывать");ui.add(Slider::new(&mut o.opacity[i],0.0..=1.).text("Непрозрачность"));ui.add(Slider::new(&mut o.scale[i],0.55..=1.6).text("Масштаб"));
 ui.horizontal(|ui|{if ui.button("Сбросить блок").clicked(){o.pos[i]=None;o.scale[i]=1.;o.opacity[i]=0.96;o.show[i]=true}
 if ui.button("Сбросить позиции").clicked(){o.pos=[None;8];o.scale=[1.;8];}
 if action(ui,"Готово"){self.editing=false}});
 });
 if let Some(menu)=menu{self.clip_rects.push(menu.response.rect.expand(5.));}
 if ctx.input(|i|i.key_pressed(Key::Escape)){self.editing=false}
 }
 // Restrict the editor at the compositor level, even if a drag invalidates the GL surface.
 unsafe{
 use windows_sys::Win32::{Graphics::Gdi::*,UI::WindowsAndMessaging::*};
 let hwnd=FindWindowW(std::ptr::null(),"Tempo HUD\0".encode_utf16().collect::<Vec<_>>().as_ptr());
 let mut pid=0;GetWindowThreadProcessId(hwnd,&mut pid);
 if pid!=std::process::id(){return}
 if edit{
 let scale=ctx.pixels_per_point();
 let regions=self.clip_rects.iter().map(|r|[(r.left()*scale).floor() as i32,(r.top()*scale).floor() as i32,(r.right()*scale).ceil() as i32,(r.bottom()*scale).ceil() as i32]).collect::<Vec<_>>();
 if self.last_clip.0!=hwnd as usize||self.last_clip.1!=regions{
 let union=CreateRectRgn(0,0,0,0);
 for &[x,y,w,h] in &regions{
 let piece=CreateRoundRectRgn(x,y,w,h,12,12);
 CombineRgn(union,union,piece,RGN_OR);DeleteObject(piece);
 }
 if SetWindowRgn(hwnd,union,1)==0{DeleteObject(union);self.editing=false;ctx.send_viewport_cmd(ViewportCommand::Visible(false));}else{self.last_clip=(hwnd as usize,regions);}
 }
 }else if self.last_clip.0!=0{SetWindowRgn(hwnd,std::ptr::null_mut(),1);self.last_clip=Default::default();}
 }
 }
 fn draft(&mut self,ui:&mut Ui){
 let picks=self.db.picks(self.o.role,&self.game.ally,&self.game.enemy,&self.o.pool);
 card().show(ui,|ui|{caption(ui,"ПОДХОДЯТ КОМАНДЕ");ui.horizontal_wrapped(|ui|{for (k,score) in picks{
 ui.vertical(|ui|{let (r,_)=ui.allocate_exact_size(vec2(122.,66.),Sense::hover());self.pic(ui,&format!("heroes/{}.png",short(&k)),r,FG);
 ui.label(label(self.db.name(&k),13.,FG));
 let matches=rows(&self.remote).filter(|m|m["heroId"]==self.db.heroes[&k]["id"]&&m["win"].is_boolean()).collect::<Vec<_>>();
 if !matches.is_empty(){ui.label(label(format!("{} / {} побед",matches.iter().filter(|v|v["win"]==true).count(),matches.len()),12.,GOLD));}
 ui.add(ProgressBar::new((score as f32/11.).min(1.)).desired_width(120.).desired_height(4.).fill(GREEN));});}});ui.label(label("Полоски показывают соответствие роли и потребностям команды.",13.,DIM));});
 ui.horizontal(|ui|{for (i,s) in ["Мой пул","Союзники","Противники"].iter().enumerate(){ui.selectable_value(&mut self.group,i,*s);}ui.add(TextEdit::singleline(&mut self.search).hint_text("Найти героя"));});
 let group=self.group;
 let chosen=match group{0=>&mut self.o.pool,1=>&mut self.game.ally,_=>&mut self.game.enemy};
 ui.horizontal_wrapped(|ui|{for k in chosen.clone(){if ui.button(format!("{}  ×",self.db.name(&k))).clicked(){chosen.remove(&k);}}});
 let list=rows(&self.db.heroes).filter(|v|st(&v["localized_name"]).to_lowercase().contains(&self.search.to_lowercase())).map(|v|st(&v["name"]).to_string()).collect::<Vec<_>>();
 ui.horizontal_wrapped(|ui|{for k in list{if group>0&&(self.game.ally.contains(&k)||self.game.enemy.contains(&k)){continue}
 let (r,res)=ui.allocate_exact_size(vec2(119.,66.),Sense::click());if ui.is_rect_visible(r){self.pic(ui,&format!("heroes/{}.png",short(&k)),r,FG);let b=Rect::from_min_max(r.left_bottom()-vec2(0.,21.),r.max);ui.painter().rect_filled(b,0,Color32::from_black_alpha(190));draw(ui.painter(),b.shrink(4.),self.db.name(&k),12.,FG);}
 if res.clicked(){let group=match group{0=>&mut self.o.pool,1=>&mut self.game.ally,_=>&mut self.game.enemy};if self.group==0||group.len()<5{group.insert(k);}}}});
 }
 fn review(&mut self,ui:&mut Ui){
 let s=self.selected();
 if s.is_null(){ui.label("Здесь появятся эпизоды первого матча.");return}
 let mut list=rows(&s["issues"]).collect::<Vec<_>>();
 list.sort_by_key(|v|std::cmp::Reverse(rows(&s["issues"]).filter(|a|a["title"]==v["title"]).count()*if st(&v["title"]).starts_with("Смерть"){3}else{1}));
 ui.horizontal(|ui|{ComboBox::from_id_salt("records").selected_text(format!("{}    ·    {}    ·    {}",st(&s["hero"]),clock(n(&s["t"])),kda(&s))).show_ui(ui,|ui|{
 if self.demo&&ui.selectable_value(&mut self.record,0,"Демонстрация").clicked(){self.issue=0}
 for (i,g) in self.history.iter().enumerate(){if ui.selectable_value(&mut self.record,i+self.demo as usize,format!("{}   {}    {}   {}",st(&g["hero"]),clock(n(&g["t"])),kda(g),outcome(g))).clicked(){self.issue=0}}});
 if action(ui,"Спросить тренера"){self.page=3;self.query="Что мне изменить в следующей игре? Разбери главную ошибку.".into();self.chat.clear();}
 });
 ui.horizontal_wrapped(|ui|{for (i,v) in list.iter().enumerate(){ui.selectable_value(&mut self.issue,i,clock(n(&v["t"])));}});
 if let Some(v)=list.get(self.issue).or_else(||list.first()){card().show(ui,|ui|{ui.columns(2,|cols|{
 let left=&mut cols[0];caption(left,if self.issue==0{"ГЛАВНЫЙ ЭПИЗОД"}else{"ЭПИЗОД"});left.label(label(clock(n(&v["t"])),38.,FG));left.label(label(st(&v["title"]),23.,HOT));left.label(st(&v["reason"]));left.separator();caption(left,"ЧТО СТОИЛО СДЕЛАТЬ");left.label(label(st(&v["action"]),18.,FG));
 left.label(label(format!("Таких эпизодов за матч · {}",list.iter().filter(|a|a["title"]==v["title"]).count()),14.,DIM));
 let right=&mut cols[1];let (r,_)=right.allocate_exact_size(Vec2::splat(right.available_width().min(360.)),Sense::hover());let mut snap=v["frame"].clone();if snap.is_object(){snap["trail"]=v["trail"].clone();snap["mapName"]=s["mapName"].clone();self.map(right,r,&snap,false);}
 });});}else{ui.label("Нет эпизодов с достаточными данными.");}
 caption(ui,"ХРОНОЛОГИЯ");for e in rows(&s["events"]).take(40){ui.horizontal(|ui|{ui.label(label(clock(n(&e["t"])),14.,GOLD));ui.label(st(&e["text"]));});}
 }
 fn selected(&self)->V{if self.demo&&self.record==0{return self.game.s.clone()}self.history.get(self.record.saturating_sub(self.demo as usize)).unwrap_or(&self.game.s).clone()}
 fn chat(&mut self,ui:&mut Ui){
 let s=self.selected();
 card().show(ui,|ui|{caption(ui,"QWEN 3   /   ЛОКАЛЬНАЯ МОДЕЛЬ");ui.label(label(if s.is_null(){"Включи демо или открой запись матча"}else{st(&s["hero"])},24.,FG));ui.label("Ответы учитывают эпизоды и инвентарь. Во время игры запрос может временно нагрузить процессор.");});
 for (i,m) in self.chat.iter().enumerate(){ui.label(label(m,16.,if i%2==0{GOLD}else{FG}));}
 if self.thinking{ui.spinner();}else{ui.horizontal(|ui|{let r=ui.add(TextEdit::singleline(&mut self.query).desired_width(510.).char_limit(350).hint_text("Как выиграть линию?"));
 if (action(ui,"Спросить")||r.lost_focus()&&ui.input(|i|i.key_pressed(Key::Enter)))&&!s.is_null()&&!self.query.trim().is_empty(){let q=std::mem::take(&mut self.query);self.chat.push(q.clone());self.thinking=true;let tx=self.tx.clone();std::thread::spawn(move||{let _=tx.send(Event::Chat(services::ask(q,s)));});}});}
 }

 fn stats(&mut self,ui:&mut Ui){
 ui.horizontal_wrapped(|ui|{ui.selectable_value(&mut self.filter,0,"Все роли");for (i,r) in ROLES.iter().enumerate(){ui.selectable_value(&mut self.filter,i+1,*r);}});
 let games=self.history.iter().filter(|v|self.filter==0||v["position"]==self.filter-1).collect::<Vec<_>>();
 let wins=games.iter().filter(|v|v["win"]==true).count();let total=games.iter().filter(|v|v["win"].is_boolean()).count();
 card().show(ui,|ui|{
 ui.horizontal(|ui|{pair(ui,"Записи",games.len().to_string(),FG);pair(ui,"Победы",wins.to_string(),GREEN);pair(ui,"Винрейт",if total>0{format!("{:.1}%",wins as f32*100./total as f32)}else{"—".into()},GOLD);
 pair(ui,"Разборы",games.iter().map(|g|rows(&g["issues"]).count()).sum::<usize>().to_string(),FG);});
 let (r,_)=ui.allocate_exact_size(vec2(ui.available_width(),122.),Sense::hover());let p=ui.painter();
 for (i,s) in games.iter().take(30).rev().enumerate(){let w=r.width()/30.;let h=(n(&s["gpm"])as f32/9.).clamp(3.,110.);let col=if s["win"]==true{GREEN}else if s["win"]==false{HOT}else{DIM};p.rect_filled(Rect::from_min_size(r.left_bottom()+vec2(w*i as f32,-h),vec2(w-5.,h)),3,col);}
 ui.label(label("GPM за последние 30 игр   ·   зелёный — победа, красный — поражение, серый — нет результата",13.,DIM));});
 let mut heroes=std::collections::BTreeMap::new();for v in games{let a=heroes.entry(st(&v["hero"])).or_insert((0,0));a.0+=1;a.1+=(v["win"]==true)as i32;}
 ui.horizontal_wrapped(|ui|{for (k,(count,w)) in heroes{ui.label(format!("{k}   ·   {w} побед / {count} игр"));}});
 ui.separator();ui.horizontal(|ui|{caption(ui,"STRATZ   /   ПОСЛЕДНИЕ МАТЧИ");if self.online{ui.spinner();}else if ui.button("Обновить").clicked(){self.sync()}});
 if rows(&self.remote).next().is_none(){ui.label("В настройках укажи ключ и номер аккаунта Steam.");}
 for m in rows(&self.remote){let name=rows(&self.db.heroes).find(|h|h["id"]==m["heroId"]).map(|h|st(&h["localized_name"])).unwrap_or("—");
 ui.horizontal(|ui|{ui.label(label(outcome(m),14.,if m["win"]==true{GREEN}else{HOT}));ui.label(format!("{}    {}    {}    {}    {} золота",name,st(&m["role"]),clock(n(&m["t"])),kda(m),m["net"]));ui.hyperlink_to("Матч",format!("https://stratz.com/matches/{}",m["match"]));});}
 }
 pub fn sync(&mut self){
 let Ok(mut id)=self.o.account.trim().parse::<u64>()else{self.notice="Нужен номер аккаунта Steam".into();return};
 if id>76561197960265728{id-=76561197960265728}if id==0||id>u32::MAX as u64{self.notice="Проверь номер аккаунта Steam".into();return}
 self.online=true;let tx=self.tx.clone();std::thread::spawn(move||{let _=tx.send(Event::Stratz(services::stratz(id)));});
 }
 fn guide(&mut self,ui:&mut Ui){
 let s=&self.game.s;let key=st(&s["me"]["key"]);let meta=&self.db.meta[key];
 if meta.is_null(){ui.label("Статистика появится после выбора героя и загрузки данных.");if !key.is_empty()&&ui.button("Повторить загрузку").clicked(){self.requested.clear()}return}
 caption(ui,"DOTAFUEL   /   ПОРЯДОК ПРОКАЧКИ");
 ui.label(label(st(&s["skill"]),21.,FG));
 ui.horizontal_wrapped(|ui|{for l in 1..=25{if let Some(v)=rows(&meta["skills"]).find(|v|rows(&v["levels"]).any(|n|n==l)){ui.label(label(format!("{l}  {}",st(&v["hotkey"])),16.,if s["level"]==l{GOLD}else{FG})).on_hover_text(st(&v["name"]));}}});
 card().show(ui,|ui|{caption(ui,"ТАЛАНТЫ    /    ЧАСТОТА ВЫБОРА");for v in rows(&meta["talents"]){ui.horizontal_wrapped(|ui|{ui.label(label(v["level"].to_string(),16.,GOLD));for a in rows(&v["opts"]){ui.label(label(format!("{}  {}%",st(&a["name"]),a["share"]),14.,if n(&a["share"])>50{GREEN}else{DIM}));}});}});
 ui.label("Отметь доступные варианты. WR указан для каждого предмета отдельно.");ui.label(label(st(&s["neutral"]),18.,GOLD));
 ui.horizontal(|ui|{ui.selectable_value(&mut self.o.tier,0,"Авто");for i in 1..=5{if ui.selectable_value(&mut self.o.tier,i,format!("Тир {i}")).clicked(){self.o.options.clear()}}if ui.button("Сбросить").clicked(){self.o.options.clear()}});
 for (k,name) in [("neutral","НЕЙТРАЛЬНЫЕ ПРЕДМЕТЫ"),("enchants","ЧАРЫ")]{caption(ui,name);
 ui.horizontal_wrapped(|ui|{for v in rows(&meta[k]).filter(|v|k=="enchants"||self.o.tier==0||v["tier"]==self.o.tier){let id=st(&v["icon"]);if ui.selectable_label(self.o.options.contains(id),format!("{}  ·  {} WR",st(&v["name"]),st(&v["win"]))).clicked()&&!self.o.options.remove(id){self.o.options.insert(id.into());}}});}
 }
 fn training(&self,ui:&mut Ui){
 let s=&self.game.s;let r=if s.is_null(){self.o.role}else{n(&s["position"])as usize};let l=&s["lane"];
 let rank=&self.db.ranks["r"][format!("{}-{r}",self.o.rank)];let games=self.history.iter().filter(|g|g["id"]!=s["id"]&&g["lane"].is_object()&&g["position"]==r).take(10).collect::<Vec<_>>();
 let benchmark=|k:&str,default:i32|if n(&rank["n"])>=5{n(&rank[k])/n(&rank["n"])}else if games.is_empty(){default}else{games.iter().map(|g|n(&g["lane"][k])).sum::<i32>()/games.len()as i32};
 card().show(ui,|ui|{caption(ui,"ЛИНИЯ     /     10:00");ui.label(label(ROLES[r],25.,FG));ui.label(if n(&rank["n"])>=5{format!("{} · выборка OpenDota, игр {}",RANKS[self.o.rank],rank["n"])}else if games.is_empty(){"Ориентиры по роли".into()}else{format!("Последние линии за роль · {}",games.len())});
 for (name,k,actual,base) in [("Добивания","lh",n(&s["lh"]),n(&s["goal"])),("Денаи","dn",n(&s["dn"]),[7,8,6,3,3][r]),("Смерти","deaths",n(&s["kda"][1]),1)]{
 let v=if l.is_null(){actual}else{n(&l[k])};let aim=benchmark(k,base);let ok=if k=="deaths"{v<=aim}else{v>=aim};ui.label(format!("{name}    {v}   /   {aim}"));ui.add(ProgressBar::new((v as f32/aim.max(1)as f32).min(1.)).fill(if ok{GREEN}else{HOT}));}
 if l.is_null(){ui.label("Снимка на десятой минуте ещё нет. Показаны текущие значения.");}});
 }
 fn build_page(&mut self,ui:&mut Ui){
 caption(ui,"ПЛАН ПОКУПОК");for v in rows(&self.game.s["reasons"]){ui.label(st(v));}
 if ui.button("Вернуть автоплан").clicked(){self.o.build.clear()}
 if self.o.build.is_empty(){ui.label("Автоплан учитывает героя, роль и замеченных соперников.");}
 ui.horizontal_wrapped(|ui|{for k in self.o.build.clone(){if ui.button(format!("{} ×",st(&self.db.items[&k]["dname"]))).clicked(){self.o.build.retain(|v|*v!=k)}}});
 ui.add(TextEdit::singleline(&mut self.search).hint_text("Найти предмет"));ui.horizontal_wrapped(|ui|{for (k,item) in self.db.items.as_object().into_iter().flatten(){let name=st(&item["dname"]);if name.is_empty()||n(&item["cost"])<=0||!name.to_lowercase().contains(&self.search.to_lowercase())||self.o.build.contains(k){continue}
 if ui.button(name).clicked()&&self.o.build.len()<6{self.o.build.push(k.clone())}}});
 }
 fn settings(&mut self,ui:&mut Ui){
 let key=if self.hero_selected.is_empty(){let current=st(&self.game.s["me"]["key"]);if current.is_empty(){"npc_dota_hero_templar_assassin".to_owned()}else{current.to_owned()}}else{self.hero_selected.clone()};
 let hero=self.db.name(&key).to_owned();
 let mut heroes=self.db.heroes.as_object().into_iter().flatten().map(|(k,v)|(k.clone(),st(&v["localized_name"]).to_owned())).filter(|(_,name)|!name.is_empty()).collect::<Vec<_>>();
 heroes.sort_by(|a,b|a.1.cmp(&b.1));
 let filter=self.hero_filter.to_lowercase();
 let r=ui.available_rect_before_wrap();let mut mesh=Mesh::default();for (p,c) in [(r.left_top(),Color32::from_rgb(25,18,24)),(r.right_top(),BG),(r.right_bottom(),Color32::from_rgb(13,15,22)),(r.left_bottom(),Color32::from_rgb(31,20,29))]{mesh.colored_vertex(p,c)}mesh.add_triangle(0,1,2);mesh.add_triangle(0,2,3);ui.painter().add(mesh);
 ui.horizontal_top(|ui|{
 Frame::new().fill(Color32::from_rgb(20,21,27)).stroke(Stroke::new(1_f32,EDGE)).inner_margin(10).show(ui,|ui|{
 ui.set_width(202.);ui.with_layout(Layout::top_down(Align::Min),|ui|{ui.label(label("ГЕРОИ  /  СПИСОК",12.,HOT).strong());
 ui.add(TextEdit::singleline(&mut self.hero_filter).hint_text("Поиск героя"));ui.separator();
 ScrollArea::vertical().id_salt("settings_heroes").max_height(670.).show(ui,|ui|{
 for (k,name) in heroes.iter().filter(|(_,name)|name.to_lowercase().contains(&filter)){
 let selected=*k==key;let (r,res)=ui.allocate_exact_size(vec2(196.,37.),Sense::click());
 if selected||res.hovered(){ui.painter().rect_filled(r,5,if selected{Color32::from_rgb(60,31,37)}else{Color32::from_rgb(35,36,43)});}
 if selected{ui.painter().rect_filled(Rect::from_min_size(r.min,vec2(2.,r.height())),0,HOT);}
 self.pic(ui,&format!("heroes/{}.png",short(k)),Rect::from_min_size(r.min+vec2(7.,4.),vec2(31.,29.)),Color32::WHITE);
 ui.painter().text(r.min+vec2(46.,18.),Align2::LEFT_CENTER,name,FontId::proportional(14.),if selected{HOT}else{FG});
 if res.clicked(){self.hero_selected=k.clone();}
 }
 });
 });
 });
 ui.vertical(|ui|{
 ui.set_width(ui.available_width());
 ui.horizontal(|ui|{ui.label(label("Hero List  /",14.,DIM));ui.label(label(&hero,14.,HOT).strong());});
 ui.add_space(5.);
 let (banner,_)=ui.allocate_exact_size(vec2(ui.available_width(),116.),Sense::hover());
 let mut mesh=Mesh::default();for (p,c) in [(banner.left_top(),Color32::from_rgb(90,35,43)),(banner.right_top(),Color32::from_rgb(25,27,37)),(banner.right_bottom(),Color32::from_rgb(18,20,28)),(banner.left_bottom(),Color32::from_rgb(48,27,37))]{mesh.colored_vertex(p,c)}mesh.add_triangle(0,1,2);mesh.add_triangle(0,2,3);ui.painter().add(mesh);
 for x in 0..7{let right=banner.right()-x as f32*54.;ui.painter().line_segment([pos2(right,banner.top()),pos2(right-86.,banner.bottom())],Stroke::new(1_f32,Color32::from_white_alpha(12)));}
 ui.painter().rect_stroke(banner,8,Stroke::new(1_f32,Color32::from_rgb(99,55,64)),StrokeKind::Inside);
 self.pic(ui,&format!("heroes/{}.png",short(&key)),Rect::from_min_size(banner.min+vec2(14.,16.),vec2(105.,84.)),Color32::WHITE);
 ui.painter().text(banner.min+vec2(137.,19.),Align2::LEFT_TOP,"ГЕРОЙ  /  НАСТРОЙКИ",FontId::proportional(12.),GOLD);
 ui.painter().text(banner.min+vec2(137.,43.),Align2::LEFT_TOP,&hero,FontId::proportional(29.),FG);
 ui.painter().text(banner.min+vec2(139.,85.),Align2::LEFT_TOP,"Советы · драфт · оверлей",FontId::proportional(13.),DIM);
 ui.horizontal(|ui|{let in_pool=self.o.pool.contains(&key);if ui.selectable_label(in_pool,if in_pool{"✓ В пуле героев"}else{"+ В пул героев"}).clicked(){if !self.o.pool.remove(&key){self.o.pool.insert(key.clone());}}ui.label(label("Влияет на рекомендации в драфте",12.,DIM));});ui.add_space(8.);
 ui.columns(2,|cols|{
 card().show(&mut cols[0],|ui|{caption(ui,"ТРЕНЕР");ui.checkbox(&mut self.o.auto,"Определять роль на линии");ui.checkbox(&mut self.o.safety,"Предупреждать об опасном пути");ui.checkbox(&mut self.o.vision,"Зрение на линии");ui.add(Slider::new(&mut self.o.bar,0..=300).text("Ширина HP · 0 авто"));ui.add(Slider::new(&mut self.o.goal,0..=120).text("Крипы · 0 авто"));
 ComboBox::from_label("Сравнение").selected_text(RANKS[self.o.rank]).show_ui(ui,|ui|{for (i,v) in RANKS.iter().enumerate(){ui.selectable_value(&mut self.o.rank,i,*v);}});
 ui.separator();caption(ui,"ГОЛОС");ui.horizontal_wrapped(|ui|{for (i,v) in VOICES.iter().enumerate(){ui.selectable_value(&mut self.o.voice,i,*v);}});ui.add(Slider::new(&mut self.o.volume,0.0..=1.).text("Громкость"));
 if ui.button("Послушать").clicked()&&self.o.voice!=0{self.speak("Проверка голоса. Удачи на линии!")}
 ui.separator();caption(ui,"STRATZ");ui.add(TextEdit::singleline(&mut self.o.account).hint_text("ID аккаунта Steam"));ui.add(TextEdit::singleline(&mut self.token).password(true).hint_text("Новый токен STRATZ"));
 if ui.button("Сохранить в Windows и обновить").clicked(){let token=std::mem::take(&mut self.token);if !token.is_empty()&&services::token(Some(token.trim())).is_none(){self.notice="Не удалось сохранить токен".into()}else{self.sync()}}
 if ui.button("Удалить сохранённый ключ").clicked(){services::token(Some(""));self.notice="Ключ удалён из хранилища Windows".into()}
 });
 card().show(&mut cols[1],|ui|{caption(ui,"ОВЕРЛЕЙ");ui.checkbox(&mut self.o.hud,"Показывать в игре");if action(ui,"Расстановка    Alt Shift E"){self.editing=true}
 ui.label(label("Alt Shift T    Оверлей       Alt Shift V    Голос",14.,DIM));ui.separator();caption(ui,"МИНИКАРТА");
 if ui.checkbox(&mut self.o.right,"Справа").changed(){self.o.layout.pos[5]=None}
 for (i,name) in ["Пропавшие враги","Маршрут","Обзор","Прогноз и коллы","Погибшие герои"].iter().enumerate(){ui.checkbox(&mut self.o.layers[i],*name);ui.add(Slider::new(&mut self.o.alpha[i],0.0..=1.).text("Непрозрачность"));}
 ui.label(label("Для работы поверх игры выбери безрамочный режим в Dota 2.",14.,DIM));});
 });
 });
 });
 }
}
fn kda(s:&V)->String{rows(&s["kda"]).map(V::to_string).collect::<Vec<_>>().join(" / ")}
fn outcome(s:&V)->&'static str{match s["win"].as_bool(){Some(true)=>"Победа",Some(false)=>"Поражение",None=>"Запись"}}

impl eframe::App for App{
 fn clear_color(&self,_:&Visuals)->[f32;4]{[0.;4]}
 fn update(&mut self,ctx:&Context,_:&mut eframe::Frame){
 let before=self.o.clone();self.update_data();
 let music=false;
 ctx.request_repaint_after(Duration::from_millis(if music{100}else if self.game_rect.is_some(){300}else{450}));
 
 if self.preview&&self.page==9{
 CentralPanel::default().frame(Frame::new().fill(Color32::from_rgb(44,59,54))).show(ctx,|_|{});
 let mut demo=self.game.s.clone();
 demo["missing"]=json!([{"key":"npc_dota_hero_pudge","x":-5500,"y":5800,"t":571},{"key":"npc_dota_hero_muerta","x":-1200,"y":800,"t":595},{"key":"npc_dota_hero_doom_bringer","x":5600,"y":3000,"t":600}]);
 demo["call"]=json!({"x":-2900,"y":-3400,"kind":"Назад"});
 demo["events"]=json!([{},{"t":590,"text":"Вернись к своей башне. Рядом пропал враг."},{"t":570,"text":"Выйди из-под вражеской башни."},{"t":551,"text":"Держи дистанцию до следующей волны."}]);
 self.overlay(ctx,&demo);
 }else{
 SidePanel::left("nav").exact_width(197.).resizable(false).frame(Frame::new().fill(Color32::from_rgb(19,21,29)).inner_margin(16)).show(ctx,|ui|{
 ui.add_space(6.);ui.horizontal(|ui|{ui.label(label("//",31.,HOT).italics().strong());ui.label(label("tempo.",29.,FG).strong().italics());});
 ui.add_space(18.);
 for (i,s) in PAGES.iter().enumerate(){if i==0||i==4{ui.add_space(7.);ui.label(label(if i==0{"ИГРА"}else{"ПРОФИЛЬ"},11.,DIM));}
 let active=i==self.page;let (r,res)=ui.allocate_exact_size(vec2(ui.available_width(),36.),Sense::click());
 if active||res.hovered(){ui.painter().rect_filled(r,9,if active{Color32::from_rgb(62,37,48)}else{EDGE});}
 let c=if active{HOT}else{DIM};draw(ui.painter(),r.shrink(10.),&format!("{:02}",i+1),12.,c);draw(ui.painter(),r.translate(vec2(40.,0.)),s,16.,if active{FG}else{DIM});
 if res.clicked(){self.page=i;self.search.clear();self.record=0;self.issue=0;}
 }
 ui.with_layout(Layout::bottom_up(Align::Min),|ui|{ui.label(label("TEMPO   /   RUST    3.0",11.,DIM));
 if ui.add_sized([ui.available_width(),39.],Button::new(label("Запустить Dota 2",15.,BG).strong()).fill(HOT).corner_radius(10)).clicked(){
 if std::process::Command::new("C:/Program Files (x86)/Steam/steam.exe").args(["-applaunch","570","-gamestateintegration"]).spawn().is_err(){self.notice="Steam не найден".into()}
 }
 ui.label(label(format!("Голос    ·    {}",VOICES[self.o.voice]),14.,DIM));});
 });
 CentralPanel::default().frame(Frame::new().fill(BG).inner_margin(24)).show(ctx,|ui|{
 ui.horizontal(|ui|{ui.label(label(PAGES[self.page],25.,FG).strong());
 ui.label(label(if self.demo{"●  Демо".into()}else if self.game.draft{"●  Драфт".into()}else if self.game.s.is_null(){"○  Ожидание Dota 2".into()}else{format!("●  {}",clock(n(&self.game.s["t"])))},14.,GREEN));
 ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
 if ui.button(if self.o.hud{"Оверлей вкл."}else{"Оверлей выкл."}).clicked(){self.o.hud=!self.o.hud}
 if ui.add_enabled(self.demo||self.game.s.is_null()&&!self.game.draft,Button::new(if self.demo{"Выйти из демо"}else{"Демо"})).clicked(){self.demo();self.record=0;self.issue=0}
 ComboBox::from_id_salt("role").selected_text(ROLES[self.o.role]).show_ui(ui,|ui|{for (i,r) in ROLES.iter().enumerate(){if ui.selectable_value(&mut self.o.role,i,*r).clicked(){self.o.auto=false}}});
 });});ui.add_space(9.);
 if !self.status.is_empty(){ui.horizontal(|ui|{ui.label(label(&self.status,15.,HOT));if ui.button("Подключиться").clicked(){self.connect()}});}
 if !self.notice.is_empty(){ui.horizontal(|ui|{ui.label(label(&self.notice,14.,GOLD));if ui.button("×").clicked(){self.notice.clear()}});}
 ScrollArea::vertical().id_salt(self.page).auto_shrink([false,false]).show(ui,|ui|match self.page{0=>self.live(ui),1=>self.draft(ui),2=>self.review(ui),3=>self.chat(ui),4=>self.stats(ui),5=>self.guide(ui),6=>self.training(ui),7=>self.build_page(ui),_=>self.settings(ui)});
 });
 }
 if !self.preview&&(self.editing||self.o.hud&&self.game_rect.is_some()&&!self.demo&&(self.game.draft||!self.game.s.is_null())){
 let scale=ctx.pixels_per_point();let rect=self.game_rect.map(|r|Rect::from_min_size((r.min.to_vec2()/scale).to_pos2(),r.size()/scale)).unwrap_or_else(||Rect::from_min_size(Pos2::ZERO,ctx.input(|i|i.viewport().monitor_size.unwrap_or(vec2(1280.,720.)))));
 let viewport=ViewportBuilder::default().with_title("Tempo HUD").with_inner_size(rect.size()).with_position(rect.min).with_decorations(false).with_transparent(true).with_always_on_top().with_taskbar(false).with_active(self.editing).with_mouse_passthrough(!self.editing).with_resizable(false).with_visible(true);
 ctx.show_viewport_immediate(ViewportId::from_hash_of("tempo-hud"),viewport,|ctx,_|self.hud(ctx));
 }
 if self.o!=before{
 if self.demo&&!self.editing{self.demo();self.demo()}
 if !self.preview&&!ctx.input(|i|i.pointer.any_down()){save("settings.json",&self.o);}
 }
 if self.preview{
 let frame=ctx.cumulative_pass_nr();
 if frame>=4&&frame%5==4{ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));}
 let shot=ctx.input(|i|i.events.iter().find_map(|e|if let EventEgui::Screenshot{image,..}=e{Some(image.clone())}else{None}));
 if let Some(image)=shot{
 let rgba=image.pixels.iter().flat_map(|c|c.to_array()).collect::<Vec<_>>();
 let _=image::save_buffer(data().join(format!("preview-{}.png",self.page)),&rgba,image.width()as _,image.height()as _,image::ColorType::Rgba8);
 if self.page==9{ctx.send_viewport_cmd(ViewportCommand::Close)}else{self.page+=1}
 }
 ctx.request_repaint();
 }
 }
}
use eframe::egui::Event as EventEgui;
