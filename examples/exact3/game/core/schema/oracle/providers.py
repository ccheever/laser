"""Build schema bodies with the lead's published sibling modules."""
from hashlib import sha256
from pathlib import Path
import json
import os
import subprocess
import sys


def imports(root, name, modules, provider):
    core = root.parent
    here = root/'oracle'
    laser = os.environ['LASER']
    work = Path.cwd()/('import-'+name)
    work.mkdir()
    subprocess.run([sys.executable, core/'oracle/base'/provider, core], cwd=work, check=True)
    for module in modules:
        (work/module).write_bytes((core/'shared'/module).read_bytes())
    dependencies = {p.name:sha256(p.read_bytes()).hexdigest() for p in work.glob('*.lsrk')}
    entry = name+'.lsrk'
    tests = (here/(name+'_test.lsrk')).read_text()
    (work/entry).write_text((here/(name+'_import.txt')).read_text()+(root/entry).read_text()+tests)
    out = subprocess.check_output([laser,'test',entry,'--target=native64','--json'],cwd=work,text=True)
    (work/'test.json').write_text(out)
    report = json.loads(out)
    assert report['ok'] and report['passed']==tests.count('pub fn test_gc_')>0
    assert len(report['entries'])==1 and report['entries'][0]['status']=='complete'
    subprocess.run([laser,'build',entry,'--target=wasm32','--release','-o',name+'.wasm'],
                   cwd=work,check=True)
    return dict(native=report['passed'], wasm_build=True, sha256=dependencies)


def compare_games(root, rust, game):
    work = Path.cwd()
    subprocess.run([sys.executable,root.parent/'oracle/base/calls_fixture.py'],check=True)
    (work/'registration.rs').write_bytes((root/'oracle/adapter/games.rs').read_bytes())
    env = dict(os.environ, CARGO_PKG_NAME='exact-game-core', SCHEMA_ABI=str(work/'abi/schema.rs'))
    for mode in ('stock','closed'):
        flags = [] if mode=='stock' else ['--cfg','schema_closed','-Lnative='+str(work),'-lstatic=schema']
        subprocess.run([*rust,*flags,work/'registration.rs','-o',work/('games-'+mode)],cwd=game,env=env,check=True)
    def observe(mode, **control):
        out = subprocess.check_output([work/('games-'+mode)],env=dict(env,**control),text=True)
        (work/('games-'+next(iter(control),mode)+'.log')).write_text(out)
        return out
    stock = observe('stock')
    assert observe('closed')==stock
    count = sum(s.startswith('game ') for s in stock.splitlines())
    assert count==4
    for control in ('SKIP_BIND','ALTER_BIND'):
        changed = observe('closed',**{control:'1'})
        assert changed!=stock and not set(stock.splitlines()).intersection(
            row for row in changed.splitlines() if row.startswith('game '))
    assert observe("closed",DISCARD_BIND="1",ALTER_BIND="1")==stock
    return dict(games=count, discard_refused=True, skip_refused=True, alteration_refused=True, sha256=sha256(stock.encode()).hexdigest())
