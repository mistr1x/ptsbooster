import tempo as t, tempfile,threading,urllib.request,json
with tempfile.TemporaryDirectory() as temp:
    t.folder=t.Path(temp)
    t.sample()
    assert '3100' in t.shop['text']
    t.rank()
    s=t.ThreadingHTTPServer(('127.0.0.1',0),t.Receiver)
    threading.Thread(target=s.serve_forever,daemon=True).start()
    def send(d):
        with urllib.request.urlopen(f'http://127.0.0.1:{s.server_port}/gsi',json.dumps(d).encode()) as res:assert res.status==200
        t.update(t.q.get_nowait())
    send(dict(map=dict(matchid='123',clock_time=599),player=dict(team_name='radiant',deaths=0),hero=dict(name='npc_dota_hero_axe'),minimap=dict(icon0=dict(xpos=10,ypos=10,name='npc_dota_hero_axe',team=2))))
    send(dict(map=dict(clock_time=600),player=dict(deaths=1)))
    send(dict(map=dict(clock_time=601,win_team='radiant')))
    game=t.read(t.last['file'])
    assert game['win'] and any('Линия' in e for e in game['events']) and any('Смерть' in e for e in game['events'])
    t.refresh();t.root.update();s.shutdown();t.root.destroy()
    print('OK')
