"""Interactive smoke test. Run only on an idle Pluto desktop with two occupied targets."""
from pathlib import Path
import json, subprocess as sp, tempfile, time, sys
binpath=Path.home()/'.local/bin'
def query(item):
    return json.loads(sp.check_output([binpath/'yabai','-m','query','--'+item]))
def wait(predicate):
    for _ in range(70):
        if predicate():return
        time.sleep(.1)
    raise AssertionError('Timed out waiting for verified desktop state')
def focused():
    return next(s['id'] for s in query('spaces') if s['has-focus'])
def windows():
    return {w['id']:w for w in query('windows')}
def active():
    return next((k for k,v in windows().items() if v['has-focus']),None)
slots=json.loads((Path.home()/'.config/pluto-mac/slots.json').read_text())
rows=query('spaces')
ids={slots[r['uuid']]:r['id'] for r in rows if r['uuid'] in slots and r['windows']}
origin=next(slot for slot,id_ in ids.items() if id_==focused())
near,far=map(int,sys.argv[1:])
assert len({near,far,origin})==3 and near in ids and far in ids
before={k:v['space'] for k,v in windows().items()}
def check(slot,send=False):
    assert active()==selected
    chord=('alt + ctrl + shift' if send else 'alt + shift')+' - '+str(slot%10)
    sp.run([binpath/'skhd','-k',chord],check=True)
    def correct():
        spaces=query('spaces')
        positions={win:s['id'] for s in spaces for win in s['windows']}
        return (positions.get(selected)==ids[slot] and positions.get(other)==ids[origin]
            and focused()==ids[origin if send else slot]
            and not windows()[selected]['is-floating'] and (send or active()==selected))
    wait(correct)
    time.sleep(.4)
    assert correct()
    print('PASS',chord,flush=True)
with tempfile.TemporaryDirectory() as d:
    app=Path(d)/'Two'
    sp.run(['clang',Path(__file__).with_name('Two.m'),'-framework','Cocoa','-o',app],check=True)
    proc=sp.Popen([app])
    try:
        time.sleep(1)
        selected=active()
        pair=[k for k,w in windows().items() if w['pid']==proc.pid]
        assert selected in pair and len(pair)==2
        other=next(k for k in pair if k!=selected)
        check(near)
        check(origin)
        check(far,True)
    finally:
        proc.terminate()
        proc.wait()
    time.sleep(1)
    after=windows()
    assert all(after[k]['space']==s for k,s in before.items())
    print('PASS original window assignments')
