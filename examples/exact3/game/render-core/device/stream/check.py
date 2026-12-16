"""Compare the actual linked module publisher with the pinned GPU codec."""
from hashlib import sha256
from pathlib import Path
import json
import os
import random
import re
import shutil
import statistics
import subprocess
import sys

import sweep
from sweep import ROOT, HERE
sys.path.insert(0,str(ROOT/'oracle'))
from test_report import OPTIONS, validate
from key_contract import modules as key_modules


def vectors(work):
    code=(HERE/'vectors.lsrk').read_text()
    selected=0
    for p in sorted((work/'frames').glob('*.bin')):
        n,width,mode,live=map(int,p.stem.split('-'))
        if n>7 or width>255:
            continue
        data=''.join(f'\\x{b:02x}' for b in p.read_bytes())
        truth='true' if live else 'false'
        code+=f'''\npub fn test_rc_packet_{selected}() -> bool:
	facets no_gc, fuel
	return rc_replay_packet(n: {n},width: {width},mode: {mode},live: {truth},expected: b"{data}")
'''
        selected+=1
    assert selected==72
    (work/'packet_test.lsrk').write_text(code)


def summarize(raw):
    results={}
    for line in raw.splitlines():
        kind,case,*values=line.split()
        if kind=='capacity':
            results[case]={'bytes':list(map(int,values)),'ns':[]}
        else:
            assert kind=='sample'
            results[case]['ns'].append(list(map(int,values)))
    assert len(results)==3
    rng=random.Random(20261215)
    for data in results.values():
        rows=data['ns']
        assert len(rows)==30 and all(len(r)==3 and min(r)>0 for r in rows)
        data['medians_ns']=list(map(statistics.median,zip(*rows)))
        for j,label in ((1,'matched'),(2,'device')):
            deltas=[100*(r[0]/r[j]-1) for r in rows]
            stats=sorted(statistics.median(rng.choices(deltas,k=len(rows))) for _ in range(5000))
            data[label+'_delta_percent']=[round(v,2) for v in (statistics.median(deltas),stats[125],stats[4874])]
    return results


def check(joined,bench):
    work=joined/('stream-bench' if bench else 'stream')
    sweep.stage(work)
    for name,data in key_modules().items():
        (work/name).write_bytes(data)
    shutil.copyfile(ROOT/'types.lsrk',work/'types.lsrk')
    shutil.copyfile(ROOT/'shared/contracts/key_sessions.lsrk',work/'key_sessions.lsrk')
    shutil.copyfile(HERE/'install_test.lsrk',work/'install_test.lsrk')
    (work/'binding').mkdir()
    (work/'frames').mkdir()
    shutil.copyfile(joined/'joined-abi/joined.rs',work/'binding/module.rs')
    shutil.copyfile(joined/'joined.wasm',work/'module.wasm')
    for filename in ('reference.rs','profile.rs'):
        shutil.copyfile(HERE/filename,work/filename)
    rust=Path(os.environ['RUST_TREE']).resolve()
    target=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'render-stream-gpu'
    laser=os.environ['LASER']
    def run(*cmd,cwd=work):
        process=subprocess.run(cmd,cwd=cwd,text=True,stdout=subprocess.PIPE)
        if process.returncode:
            print(process.stdout[:2200], file=sys.stderr)
            process.check_returncode()
        return process.stdout
    run('cargo','build','--offline','--locked','--release','--lib','--target-dir',target,
        cwd=rust/'gpu/device')
    run('rustc','--edition=2024','-C','opt-level=3','reference.rs','--extern',
        'exact_gpu_device='+str(target/'release/libexact_gpu_device.rlib'),
        '-Lnative='+str(joined),'-lstatic=joined','-o','reference',cwd=work)
    lines=run('./reference')
    (work/'cases').write_text(lines)
    frames=json.loads(run('node',HERE/'frames.js'))
    assert frames==dict(frames=120,size=1146408,commands=1776)
    vectors(work)
    proof=dict(compiler=os.environ['K_PIN'],frames=frames,refused=sweep.verify(),
               tests={},archive_sha256=sha256((joined/'libjoined.a').read_bytes()).hexdigest(),
               wire_sha256=sha256(b''.join(p.read_bytes() for p in sorted((work/'frames').glob('*.bin')))).hexdigest())
    for name in ('module_test.lsrk','packet_test.lsrk','install_test.lsrk'):
        count=validate(run(laser,'test',name,*OPTIONS),name)
        report=run(laser,'build',name,'--target=wasm32','--lean','--release','-o','tests.wasm')
        approved,total=map(int,re.search(r'LEAN (\d+)/(\d+)',report).groups())
        assert int(run('node','wasm.js'))==count
        proof['tests'][name]=dict(native=count,wasm=count,arms=3,lean=approved,sites=total)
    if bench:
        raw=run('./reference','bench')
        (work/'timings').write_text(raw)
        proof['timings']=summarize(raw)
        phases=run('./reference','profile')
        proof['phase_medians_ns']={line.split()[0]:list(map(int,line.split()[1:]))
                                   for line in phases.splitlines()}
        assert proof['phase_medians_ns'].keys()==proof['timings'].keys()
    (work/'result.json').write_text(json.dumps(proof,indent=2)+'\n')
    print('Joined shader module packets',proof['frames'],flush=True)


if __name__=='__main__':
    check(Path(sys.argv[1]).resolve(),'bench' in sys.argv)
