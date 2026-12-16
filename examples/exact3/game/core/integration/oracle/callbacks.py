"""Exercise typed setup and tick callbacks against unmodified fixture games."""
from pathlib import Path
from replay import literal
from acceptance import verify, wasm
from faults import sweep
import json
import os
import shutil
import subprocess
import sys

folder=Path('oracle/callbacks')


def tests(rows):
    yield (folder/'client.lsrk').read_text()
    for i,line in enumerate(rows):
        kind,*args=line.split()
        yield f'pub fn test_gc_integration_callback_{i}() -> bool:'
        if kind=='orbit':
            n,m,t=args[:3]
            blob=literal(bytes.fromhex(args[3] if int(n) else ''))
            yield f'\treturn check_orbit(bodies: {n}, movers: {m}, ticks: {t}, expected: {blob})'
        elif kind=='bell':
            p,t,r,h,e,taps,gusts=args
            yield f'\tlet state=fixture_bell(player: {p}, tap: {t}, release: {r}, hold: {h}, end: {e})'
            yield f'\treturn state.taps=={taps} and state.gusts=={gusts}'
        else:
            if kind=='ship':
                game,count,*values=args
                assert len(values)==int(count)*2
                yield '\tvar rows: Arena[FixtureHull]=arena_new(0)'
                yield f'\tif not fixture_ship(edit hulls: rows, game: {game}): return false'
                left,right='armor','plating'
            else:
                assert kind=='speed'
                a,b,*values=args
                assert len(values)==6
                yield '\tvar rows: Arena[FixturePulse]=arena_new(0)'
                yield f'\tif not fixture_tuned(edit pulses: rows, first: {a}, next: {b}): return false'
                left,right='tick','speed'
            yield f'\tif rows.len!={len(values)//2}: return false'
            for j,(x,y) in enumerate(zip(values[::2],values[1::2])):
                yield f'\tif rows.at({j}).{left}!={x} or rows.at({j}).{right}!={y}: return false'
            yield '\treturn true'
        yield ''


def prepare(work,game,core,flags):
    d=work/'callbacks'
    d.mkdir(exist_ok=True)
    shutil.copytree(game/'core/tests/games',d/'games',dirs_exist_ok=True)
    shutil.copyfile(folder/'oracle.rs',d/'oracle.rs')
    subprocess.run([*flags,'oracle.rs','--crate-name','suite','-o','capture'],check=True,cwd=d,
                   env=dict(os.environ,CARGO_PKG_NAME='exact-game-core'))
    raw=subprocess.check_output(['./capture'],cwd=d,text=True)
    rows=[s.rstrip() for s in raw.splitlines()]
    (d/'vectors.tsv').write_text('\n'.join(rows)+'\n')
    sys.path.insert(0,str(core/'oracle'))
    from imports import provider
    fields=provider(['GcTransform'])+(core/'shared/arguments.lsrk').read_text()
    (d/'rows.lsrk').write_text(fields+'\n'+(folder/'rows.lsrk').read_text())
    names='FixtureHull, FixturePulse, FixtureBell, GcTransform, GcPose, GcVec3, GcQuat, GcQueuedArgs, GcArgumentState, GcArgumentPreview, gc_args_new, gc_args_insert, gc_args_preview, gc_args_admit'
    prefix=f'from "rows.lsrk" import {names}\n'
    (d/'prelude').write_text(prefix)
    shutil.copyfile(folder/'step.lsrk',d/'step.lsrk')
    (d/'engine.lsrk').write_text(prefix+(d/'step.lsrk').read_text())
    (d/'client.lsrk').write_text('\n'.join(tests(rows)))
    return d,len(rows)+(folder/'client.lsrk').read_text().count('pub fn test_')


def run(work,game,core,flags,laser,pin):
    d,count=prepare(work,game,core,flags)
    assert (d/'vectors.tsv').read_bytes()==(folder/'vectors.tsv').read_bytes()
    test=['test','client.lsrk','--json']
    r=json.loads(subprocess.check_output([laser,*test],cwd=d))
    assert r['ok'] and r['test_report_version']==2 and r['passed']==count
    assert [(x['path'],x['status']) for x in r['entries']]==[('client.lsrk','complete')]
    return dict(passed=count,lean=verify(d,laser,'client.lsrk'),wasm=wasm(d,laser,'client',count),
                commands=['laser test client.lsrk --json','laser verify client.lsrk --lean --target=TARGET --json',
                          'laser build client.lsrk --lean --release --target=wasm32 -o client.wasm','node wasm.mjs client'],
                sweep=sweep(d,folder,'step.lsrk',pin,test))
