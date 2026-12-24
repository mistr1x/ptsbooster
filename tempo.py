import json, time, threading, queue, subprocess, os, copy
from pathlib import Path
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
import tkinter as tk
from tkinter import ttk
base=Path(__file__).parent
def read(p):
    return json.loads(p.read_text(encoding='utf8'))
items=read(base/'items.json')
heroes={x['localized_name']:x for x in read(base/'heroes.json').values()}
names={x['name']:n for n,x in heroes.items()}
roles=['Керри','Мид','Офлейн','Поддержка','Полная поддержка']
plans=['power_treads bfury manta black_king_bar','power_treads cyclone black_king_bar shivas_guard','phase_boots blink pipe shivas_guard','arcane_boots force_staff glimmer_cape blink','arcane_boots glimmer_cape force_staff guardian_greaves']
targets=[60,55,45,15,10]
def clock(t):
    return ('−' if t<0 else '')+f'{abs(t)//60:02}:{abs(t)%60:02}'
def remaining(key,bag):
    if key in bag:
        bag.remove(key)
        return 0
    d=items[key]
    parts=d.get('components') or []
    if not parts or any(i not in items for i in parts):return d['cost'] or 0
    return max(0,d['cost']-sum((items[i]['cost'] or 0)-remaining(i,bag) for i in parts))
q=queue.Queue(100)
class Receiver(BaseHTTPRequestHandler):
    def log_message(self,*a):pass
    def do_POST(self):
        try:
            n=int(self.headers['Content-Length'])
            if self.path!='/gsi' or not 0<n<=2000000 or self.headers.get('Origin'):raise ValueError
            d=json.loads(self.rfile.read(n))
            if not isinstance(d,dict):raise ValueError
            q.put_nowait(d)
        except Exception:return self.send_error(400)
        self.send_response(200);self.send_header('Content-Length','0');self.end_headers()
def merge(a,b):
    for k,v in b.items():
        if k in ('previously','added'):continue
        if isinstance(v,dict) and isinstance(a.get(k),dict):merge(a[k],v)
        elif v is None:a.pop(k,None)
        else:a[k]=copy.deepcopy(v)
def speak(msg):
    script="Add-Type -AssemblyName System.Speech; $s=New-Object System.Speech.Synthesis.SpeechSynthesizer; try{$s.SelectVoiceByHints([System.Speech.Synthesis.VoiceGender]::NotSet,[System.Speech.Synthesis.VoiceAge]::NotSet,0,[cultureinfo]'ru-RU')}catch{}; $s.Speak($env:TEMPO_TEXT)"
    subprocess.Popen(['powershell.exe','-NoProfile','-Command',script],env=dict(os.environ,TEMPO_TEXT=msg),creationflags=subprocess.CREATE_NO_WINDOW)
from PIL import Image,ImageTk,ImageDraw
import customtkinter as ct
ct.set_appearance_mode('dark')
bg='#101114';panel='#1b1d23';mint='#ff8267';white='#f6f5fa'
root=tk.Tk();root.title('Tempo   /   Dota 2');root.geometry('1060x810');root.minsize(1000,780);root.configure(bg=bg)
style=ttk.Style();style.theme_use('clam')
style.configure('.',bordercolor=bg,lightcolor=bg,darkcolor=bg)
style.configure('TNotebook',background=bg,borderwidth=0)
style.configure('TNotebook.Tab',background=bg,foreground='#989eac',padding=(18,10),font=('Segoe UI',11,'bold'),borderwidth=0)
style.map('TNotebook.Tab',background=[('selected',panel)],foreground=[('selected',mint)])
for control in ['TCombobox','TEntry']:
    style.configure(control,fieldbackground=panel,background=panel,foreground=white,bordercolor='#30323c',lightcolor=panel,darkcolor=panel,arrowcolor=mint,padding=6,insertcolor=white)
style.map('TCombobox',fieldbackground=[('readonly',panel)],foreground=[('readonly',white)])
root.option_add('*Font','{Segoe UI} 11')
def label(p,s='',size=11,color=white):
    w=tk.Label(p,text=s,bg=p['bg'],fg=color,font=('Segoe UI',size),anchor='w',justify='left')
    w.pack(fill='x',padx=16,pady=5);return w
def button(p,s,f):
    ct.CTkButton(p,text=s,command=f,fg_color=('#e33d66' if s=='Демо' else '#292c35'),hover_color='#ac3856',text_color=white,font=('Segoe UI',14,'bold'),width=85,height=36,corner_radius=10).pack(side='left',padx=5)
def row(p):
    w=tk.Frame(p,bg=bg);w.pack(fill='x',padx=16,pady=7);return w
def area(p):
    w=tk.Text(p,bg=panel,fg='#d6d9e3',relief='flat',padx=18,pady=12,spacing3=5,wrap='word',state='disabled',height=5)
    w.pack(fill='both',expand=True,padx=15,pady=8);return w
def show(w,s):
    w.configure(state='normal');w.delete('1.0','end');w.insert('end',s);w.configure(state='disabled')
top=row(root)
tk.Label(top,text='◢  TEMPO',font=('Segoe UI Black',21),bg=bg,fg='#fc586d').pack(side='left')
status=tk.Label(top,text='●    Ожидание Dota 2',font=('Segoe UI',11),fg='#8adbab',bg=bg);status.pack(side='right',padx=10)

bar=row(root)
role=ttk.Combobox(bar,values=roles,state='readonly',width=19);role.current(0);role.pack(side='left')
voice=tk.BooleanVar()
tk.Checkbutton(bar,text='Озвучка',variable=voice,bg=bg,fg=white,selectcolor=panel).pack(side='left')
button(bar,'Проверить голос',lambda:speak('Тренер подключён'))
overlay=tk.Toplevel(root);overlay.withdraw();overlay.attributes('-topmost',True);overlay.configure(bg=panel);overlay.geometry('405x180+30+60');overlay.title('Tempo');overlay.protocol('WM_DELETE_WINDOW',overlay.withdraw)
overlay.attributes('-alpha',0.94);label(overlay,'◢  TEMPO     /     В МАТЧЕ',10,mint)
sub=label(overlay,'Ожидание матча',12,white);sub.configure(wraplength=350)
button(bar,'Поверх игры',overlay.deiconify)
book=ttk.Notebook(root);book.pack(fill='both',expand=True,padx=12,pady=8)
def tab(s):
    f=tk.Frame(book,bg=bg);book.add(f,text=s);return f
live,draft,review,settings=map(tab,['Матч','Драфт','Разборы','Сборка и подключение'])
heroart=Image.open(base/'jug.png').convert('RGBA').resize((530,530),Image.Resampling.LANCZOS)
def bannerimage(width):
    img=Image.new('RGBA',(width,170))
    draw=ImageDraw.Draw(img)
    for x in range(width):
        v=x/width
        draw.line((x,0,x,170),fill=(28+int(125*v**3),30+int(18*v),40+int(31*v)))
    for x in range(width-390,width+50,43):
        draw.line((x,170,x+110,0),fill='#923950',width=2)
    img.alpha_composite(heroart,(width-435,-20))
    mask=Image.new('L',img.size);ImageDraw.Draw(mask).rounded_rectangle((0,0,width-1,169),radius=20,fill=255);img.putalpha(mask)
    return ImageTk.PhotoImage(img)
banner=tk.Canvas(live,height=170,bg=bg,highlightthickness=0);banner.pack(fill='x',padx=15,pady=(14,6))
art=banner.create_image(0,0,anchor='nw')
def resize(e):
    banner.photo=bannerimage(e.width);banner.itemconfigure(art,image=banner.photo)
banner.bind('<Configure>',resize)
banner.create_text(26,30,text='●   DOTA 2     /     ТРЕНЕР В МАТЧЕ',anchor='w',font=('Segoe UI',10,'bold'),fill='#ff9178')
class BannerText:
    def __init__(self,y,s,size,c):
        self.id=banner.create_text(25,y,text=s,font=('Segoe UI',size,'bold'),anchor='w',fill=c)
    def config(self,**kw):banner.itemconfigure(self.id,**kw)
headline=BannerText(75,'Готов к игре',23,white)
stats=BannerText(128,'Запусти Dota 2 или нажми «Демо», чтобы увидеть подсказки',11,'#d7cbd4')
def card(p,heading,accent):
    box=ct.CTkFrame(p,fg_color=panel,corner_radius=16)
    box.pack(side='left',fill='both',expand=True,padx=5)
    ct.CTkLabel(box,text=heading,text_color=accent,font=('Segoe UI',13,'bold')).pack(anchor='w',padx=20,pady=(12,0))
    return box
cards=tk.Frame(live,bg=bg,height=157);cards.pack(fill='x',padx=10,pady=6);cards.pack_propagate(False)
left=card(cards,'◆    СОВЕТ ТРЕНЕРА','#ff776c')
right=card(cards,'◈    СЛЕДУЮЩАЯ ПОКУПКА','#efbe70')
tip=tk.Label(left,text='Жду данные матча',font=('Segoe UI',15,'bold'),bg=panel,fg=white,wraplength=415,justify='left',anchor='w',width=33);tip.pack(padx=18,pady=10,fill='x')
shop=tk.Label(right,text='Сборка по роли',font=('Segoe UI',12,'bold'),bg=panel,fg=white,anchor='w',width=48);shop.pack(padx=18,pady=3,fill='x')
strip=tk.Frame(right,bg=panel);strip.pack(anchor='w',padx=18,pady=5)
pics={p.stem:ImageTk.PhotoImage(Image.open(p).resize((58,42),Image.Resampling.LANCZOS)) for p in (base/'icons').glob('*.png')}
def icons(keys):
    for w in strip.winfo_children():w.destroy()
    for k in keys[:6]:
        tk.Label(strip,image=pics.get(k),text=items[k].get('dname',k)[:10],bg='#282b34',fg=white,borderwidth=0).pack(side='left',padx=(0,8))
icons(plans[0].split())
skills=label(live,'Способности появятся после выбора героя',10,'#9da6b6')
label(live,'Ход матча',14)
log=area(live);show(log,'Здесь появятся события матча и советы с отметками времени.')

label(settings,'Порядок покупок для выбранной роли',15,mint)
label(settings,'Введите ключи предметов через пробел. Стартовые планы — примеры для роли.')
entry=ttk.Entry(settings);entry.pack(fill='x',padx=15)
def change(e=None):
    icons(plans[role.current()].split());entry.delete(0,'end');entry.insert(0,plans[role.current()])
role.bind('<<ComboboxSelected>>',change)
folder=Path(os.environ['LOCALAPPDATA'])/'TempoCoach';folder.mkdir(exist_ok=True)
prefs=folder/'plans.json'
if prefs.exists():plans=read(prefs)
change()
def save():
    keys=entry.get().split()
    if not keys or any(k not in items or not items[k].get('cost') for k in keys):return result.config(text='Проверьте ключи предметов')
    icons(keys);plans[role.current()]=' '.join(keys);prefs.write_text(json.dumps(plans));result.config(text='Сохранено')
button(row(settings),'Сохранить',save);result=label(settings)
label(settings,'Добавьте -gamestateintegration в параметры запуска Dota 2 в Steam.\nПерезапустите игру. Для окна поверх игры выберите безрамочный режим.\nИстория хранится в '+str(folder))
search=ttk.Entry(settings);search.pack(fill='x',padx=15)
catalog=area(settings)
def lookup(e=None):
    show(catalog,'\n'.join(f"{k}    ·    {v.get('dname')}    ·    {v['cost']}" for k,v in items.items() if v.get('cost') and search.get().lower() in (k+' '+str(v.get('dname'))).lower()))
search.bind('<KeyRelease>',lookup);lookup()
label(draft,'Укажите составы через запятую на английском',15,mint)
fields=[]
for s in ['Мой пул   ·   пусто = все герои','Союзники','Противники']:
    label(draft,s);w=ttk.Entry(draft);w.pack(fill='x',padx=15);fields.append(w)
def rank():
    index={n.lower():n for n in heroes}
    try:pool,ally,enemy=[[index[n.strip().lower()] for n in w.get().split(',') if n.strip()] for w in fields]
    except KeyError as e:return show(picks,'Неизвестный герой '+str(e))
    need=[['Carry'],['Nuker','Carry'],['Durable','Initiator'],['Support','Disabler'],['Support']][role.current()].copy()
    if any('Escape' in heroes[n]['roles'] for n in enemy):need.append('Disabler')
    if not any('Initiator' in heroes[n]['roles'] for n in ally):need.append('Initiator')
    scores=sorted([(sum(x in heroes[n]['roles'] for x in need),n) for n in set(pool or heroes)-set(ally+enemy)],reverse=True)
    show(picks,'По тегам роли и состава    /    '+', '.join(need)+'\n\n'+'\n'.join(f"{v}    {n}     ·     "+', '.join(heroes[n]['roles']) for v,n in scores[:12]))
button(row(draft),'Подобрать героев',rank);picks=area(draft)
history=area(review)
def refresh(e=None):
    games=[read(p) for p in sorted(folder.glob('game*.json'),key=lambda p:p.stat().st_mtime,reverse=True)]
    finished=[g for g in games if g['win'] is not None]
    show(history,f"Записей {len(games)}   ·   Завершено {len(finished)}   ·   Побед {sum(g['win'] for g in finished)}"+'\n\n'+'\n\n'.join(g['summary']+'\n'+'\n'.join(g['events']) for g in games))
book.bind('<<NotebookTabChanged>>',lambda e:refresh() if book.select()==str(review) else None)
maptab=tab('Карта')
label(maptab,'Схема GSI   /   Radiant — зелёный, Dire — красный, неизвестно — серый')
canvas=tk.Canvas(maptab,width=440,height=440,bg=panel,highlightthickness=0);canvas.pack()
seen={}
def drawmap(t):
    canvas.delete('all')
    for points in [(24,416,24,24,416,24),(24,416,416,24),(24,416,416,416,416,24)]:
        canvas.create_line(*points,fill='#435566',width=4)
    canvas.create_line(0,0,440,440,fill='#254965',width=14)
    for v in state.get('minimap',{}).values():
        if not isinstance(v,dict):continue
        n=v.get('name','')
        if not isinstance(n,str) or not (n in names or 'ward' in n):continue
        if not all(isinstance(v.get(k),(float,int)) for k in ('xpos','ypos')):continue
        x,y=220+v['xpos']/38,220-v['ypos']/38
        team=str(v.get('team','')).lower()
        color=mint if team in ('2','radiant') else '#ff857d' if team in ('3','dire') else '#bcc7d7'
        if n in names:seen[n]=(x,y,t,color)
        else:canvas.create_rectangle(x-4,y-4,x+4,y+4,fill=color)
    for n,(x,y,when,c) in seen.items():
        age=t-when
        if 0<=age<=30:
            canvas.create_oval(x-5,y-5,x+5,y+5,fill=c if not age else panel,outline=c)
            canvas.create_text(x,y-13,text=names[n]+(f' {age}с' if age else ''),fill=c)
label(maptab,'Квадраты — варды. Время у героя показывает давность последней отметки.')

state={};events=[];last={};lastpacket=0;demo=False;written=-100;current=None
def update(d,test=False):
    global state,events,last,lastpacket,demo,written,current
    m=d.get('map',{})
    mid=str(m.get('matchid') or current or '0')
    if not mid.isdecimal():mid='0'
    if test!=demo or current!=mid or m.get('clock_time',99999)<state.get('map',{}).get('clock_time',0)-120:
        seen.clear();state={};events=[];last={};written=-100;current=mid
        last['file']=folder/f'game-{mid}-{time.time_ns()}.json'
    demo=test;lastpacket=time.monotonic();state.pop('minimap',None) if 'minimap' in d else None;merge(state,d)
    m=state.get('map',{});p=state.get('player',{});h=state.get('hero',{})
    status.config(text='●    '+('Демонстрация' if test else 'GSI подключён    •    '+mid))
    if not h.get('name') or not 'clock_time' in m:return
    t=int(m['clock_time']);r=role.current();name=names.get(h['name'],h['name'])
    k,a,de,lh,dn,g,gpm=[int(p.get(x,0)) for x in 'kills assists deaths last_hits denies gold gpm'.split()]
    hp=h.get('health_percent',100);mana=h.get('mana_percent',100)
    headline.config(text=f'{clock(t)}     {name}     /     {k} · {de} · {a}')
    stats.config(text=f'Здоровье {hp}%     Мана {mana}%     Добивания {lh} / {dn}     Золото {g}     GPM {gpm}')
    inv=state.get('items',{})
    bag=[v.get('name','').removeprefix('item_') for v in inv.values() if isinstance(v,dict)]
    last.setdefault('owned',set()).update(bag)
    plan=plans[r].split()
    pending=[i for i in plan if i not in last['owned']]
    purchase='План выполнен'
    if pending:
        i=pending[0];left=max(0,remaining(i,bag.copy())-g)
        purchase=f"{items[i]['dname']}   ·   "+(f'осталось {left}' if left else 'хватает золота')
        if left and gpm>0:purchase+='   ·   примерно к '+clock(t+round(60*left/gpm))
    shop.config(text=purchase)
    if last.get('plan')!=plan:icons(plan);last['plan']=plan
    spells=[v for v in state.get('abilities',{}).values() if isinstance(v,dict) and v.get('level') and not v.get('passive')]
    skills.config(text='    '.join(v.get('name','').replace(h['name'].removeprefix('npc_dota_hero_')+'_','')+' '+(str(v.get('cooldown',0))+'с' if v.get('cooldown') else '✓') for v in spells[:5]))
    drawmap(t)
    count=len(events)
    def note(s):events.append(clock(t)+'    '+s)
    if de>last.get('de',de):note(f'Смерть №{de}. Проверь обзор и позицию перед дракой.')
    last['de']=de
    if 600<=t<610 and not last.get('lane'):
        note(f'Линия   {lh} добиваний из цели {targets[r]}, {dn} денаев, {de} смертей. '+('Цель достигнута' if lh>=targets[r] else 'Потренируй последний удар.'));last['lane']=True
    if 'aegis' in bag:last.setdefault('aegis',t)
    else:last.pop('aegis',None)
    msg='Следи за линиями и фарми рядом с командой.' if r<3 else 'Обеспечь обзор у следующей цели команды.'
    if not h.get('alive',True):msg='Проверь карту и покупки до возрождения.'
    elif hp<30:msg='Мало здоровья. Отойди в безопасное место.'
    elif hp<55 and any(v.get('name')=='item_black_king_bar' and v.get('can_cast') for x,v in inv.items() if x in ['slot'+str(j) for j in range(6)]):msg='БКБ готов. Оцени угрозу контроля.'
    elif 'aegis' in last and 270<=t-last['aegis']<300:msg='Проверь время до конца Аегиса.'
    elif t>1800 and p.get('buyback_cost',0)>g and not p.get('buyback_cooldown'):msg='Сохрани золото на выкуп.'
    elif mana<15:msg='Мало маны. Восстановись перед дракой.'
    elif t>=0 and t%60 in range(49,54) and r>=3:msg='Проверь возможность сделать стак.'
    elif 'aegis' in bag:msg='Используй Аегис для давления с командой.'
    elif t<600:msg='Контролируй равновесие линии.' if r<3 else 'Защищай союзника и контролируй отводы.'
    tip.config(text=msg);sub.config(text=clock(t)+'   '+name+'\n'+msg+'\n'+purchase)
    if msg!=last.get('msg') and t-last.get(msg,-999)>40:
        note(msg);last[msg]=t
        if voice.get() and time.monotonic()-last.get('speech',-100)>6:speak(msg);last['speech']=time.monotonic()
    last['msg']=msg
    if t//60!=last.get('minute'):
        note(f'{lh} добиваний    {gpm} GPM    {k}/{de}/{a}');last['minute']=t//60
    if len(events)!=count:show(log,'\n'.join(reversed(events)))
    winner=str(m.get('win_team','')).lower()
    win=winner==str(p.get('team_name','')).lower() if winner in ('radiant','dire') and p.get('team_name') else None
    if not test and (len(events)!=count or t-written>=15 or win!=last.get('win')):
        summary=f"{mid}   {name}   {roles[r]}   {clock(t)}   {k}/{de}/{a}   "+{True:'Победа',False:'Поражение',None:'Запись'}[win]
        path=last['file'];tmp=path.with_suffix('.tmp');tmp.write_text(json.dumps(dict(summary=summary,events=events,win=win)));tmp.replace(path);written=t;last['win']=win
def sample():
    if not demo and time.monotonic()-lastpacket<15:return
    update(dict(map=dict(clock_time=600,matchid='0'),player=dict(last_hits=49,denies=6,gold=800,gpm=440),hero=dict(name='npc_dota_hero_juggernaut',health_percent=26),items=dict(slot0=dict(name='item_power_treads'))),True)
button(bar,'Демо',sample)
def poll():
    try:
        for i in range(20):
            if q.empty():break
            update(q.get_nowait())
        if lastpacket and not demo and time.monotonic()-lastpacket>15:
            status.config(text='TEMPO    /    Нет новых данных GSI');sub.config(text='Нет новых данных GSI')
    except Exception as e:status.config(text='Ошибка GSI   '+str(e))
    root.after(150,poll)
if __name__=='__main__':
    try:
        server=ThreadingHTTPServer(('127.0.0.1',39172),Receiver)
        threading.Thread(target=server.serve_forever,daemon=True).start();poll()
    except OSError:status.config(text='Порт 39172 занят. Проверьте другой экземпляр Tempo.')
    root.mainloop()
