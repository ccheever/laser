"""Measure the same release binary entry over stock and adapted exact-text."""
import contextlib
import sys
import hashlib
import json
import os
from pathlib import Path
import runpy
import statistics
import subprocess
from workspace import prepare

def measure(root, work):
    binaries=[]
    for arm in ('stock','adapted'):
        stage=prepare('measure/'+arm)
        if arm=='adapted':
            os.environ['TE_PAINT_BENCH']='1'
            with contextlib.redirect_stdout(sys.stderr):
                runpy.run_path(str(root/'oracle/stage.py'))['stage'](stage/'text/engine/src')
        examples=stage/'text/engine/examples'
        examples.mkdir(exist_ok=True)
        (examples/'paint_sample.rs').write_bytes((root/'oracle/layout.rs').read_bytes())
        env=dict(os.environ,CARGO_TARGET_DIR=str(work/('build_'+arm)))
        if arm=='adapted':
            env['RUSTFLAGS']=f'--extern engine_k={work}/libengine_k.rlib -L native={work} -L dependency={work} -L dependency={work.parent} -L native={work.parent}'
        log=subprocess.check_output(['cargo','build','--offline','--locked','--release','-p','exact-text',
                        '--example','paint_sample','--message-format=json-render-diagnostics'],cwd=stage,env=env,text=True)
        binary,=[Path(row['executable']) for row in map(json.loads,log.splitlines())
                 if row.get('executable') and row['target']['name']=='paint_sample']
        binaries.append(binary)
    samples={}
    for name in ['cached','mixed']:
        rows=[]
        memory=[]
        reference=None
        for i in range(10):
            times=[0]*3
            rss=[0]*3
            for j in ([0,1,2] if i%2 else [1,0,2]):
                with (work/'result').open('w+b') as output:
                    proc=subprocess.Popen([binaries[j%2],name],cwd=work,stdout=output)
                    _,status,usage=os.wait4(proc.pid,0)
                    proc.returncode=os.waitstatus_to_exitcode(status)
                    if proc.returncode: raise RuntimeError((name,status))
                    output.seek(0)
                    ns,count,data=output.read().split(b' ',2)
                    if reference is None: reference=data
                    assert reference==data,(name,i,j)
                    times[j]=int(ns)
                    rss[j]=usage.ru_maxrss*(1 if os.uname().sysname=='Darwin' else 1024)
            if i:
                rows.append(times)
                memory.append(rss)
        ratios={}
        for key,j in [('adapter',1),('noise',2)]:
            pairs=[r[j]/r[0] for r in rows]
            ratios[key]=[min(pairs),statistics.median(pairs),max(pairs)]
        samples[name]=dict(columns=['stock','adapted','stock_control'],ns=rows,rss_bytes=memory,
            iterations=2048,lines=int(count),reference=hashlib.sha256(reference).hexdigest(),min_median_max=ratios)
    return samples
