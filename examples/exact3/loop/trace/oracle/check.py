"""Rebuild from pinned inputs and compare at the native and portable boundaries."""
import json, shutil, focus
import os
from pathlib import Path
import re
import sys
import subprocess
import controls
import integration
import reservations
import sweep
from replay import stage,build,harvest,evidence,tree,work,run,replay


def main():
    assert __debug__ and sys.argv[1:] in ([],['bench'])
    stage()
    build()
    if sys.argv[1:]:
        data=harvest('bench')
        print(data,end='')
        return
    shutil.copy('owner/trace_store.lsrk',work)
    cmd=['build','trace_store.lsrk','--owner','TraceStore','--release','--lean','--static-lib','libstore.a','--emit-abi','abi','--json']
    owner=json.loads(run([os.environ['LASER']]+cmd))
    assert owner['verification_mode']=='lean4' and owner['owner']=='TraceStore'
    evidence['rung1']['owner']=dict(command='laser '+' '.join(cmd),**owner['lean_ir'])
    evidence['focused']={}
    for name in ['trace_store','project','publish','codec']:
        n=focus.check(name,'both')
        evidence['focused'][name]=dict(command='python3 -B oracle/focus.py '+name+' both',three_arm=n,wasm=n)
    print(evidence['focused'],flush=True)
    cmd=['cargo','metadata','--offline','--locked','--no-deps','--format-version','1']
    meta=json.loads(run(cmd,cwd=tree))
    dependents=[pkg['name'] for pkg in meta['packages']
                if any(d['name']=='exact-loop' for d in pkg['dependencies'])]
    evidence['workspace']=dict(command=' '.join(cmd),dependents=dependents)
    data=harvest('vectors')
    assert data==Path('oracle/messages.jsonl').read_text()
    dispatch=subprocess.run([work.parent/'release/examples/trace','dispatch'],text=True,capture_output=True)
    if dispatch.returncode: print(dispatch.stderr)
    dispatch.check_returncode()
    assert dispatch.stdout==Path('oracle/dispatch.jsonl').read_text()
    n=int(re.search(r'dispatch trials (\d+)',dispatch.stderr)[1])
    assert n>=4096
    evidence['dispatch']=dict(command='trace dispatch',generated=n,fixed=len(dispatch.stdout.splitlines()))
    parse=subprocess.run([work.parent/'release/examples/trace','parse'],text=True,capture_output=True)
    if parse.returncode: print(parse.stderr)
    parse.check_returncode()
    assert parse.stdout==Path('oracle/parse.jsonl').read_text()
    counts=re.search(r'generated (\d+) accepted (\d+) refused',parse.stderr)
    assert sum(map(int,counts.groups()))>=1000000
    evidence['parser']=dict(command='trace parse',accepted=int(counts[1]),refused=int(counts[2]),fixed=len(parse.stdout.splitlines()))
    events=re.search(r'events (\d+) accepted (\d+) refused',parse.stderr)
    assert sum(map(int,events.groups()))>=1000000
    evidence['events']=dict(command='trace parse',accepted=int(events[1]),refused=int(events[2]))
    print(evidence['parser'],evidence['events'],flush=True)
    replay(data)
    print(evidence['differential'],flush=True)
    evidence['controls']=controls.exercise(work)
    stock=integration.test(tree,work,'stock')
    evidence['stock']=stock
    evidence['harvest']=integration.capture(tree,work)
    for name in ['audit.jsonl','capture.json']:
        assert (work/name).read_bytes()==Path('oracle',name).read_bytes(),name
    integration.install(tree,work)
    evidence['schedule']=reservations.install(work)
    adapter=integration.test(tree,work,'adapter')
    evidence['rung3']=dict(claimed=False,adapter=adapter,reason='Group overlay only. No dependent at the workspace pin.')
    for field in ['passed','failed']:
        assert sorted(stock[field])==sorted(adapter[field]),field
    if all(Path('..',g).is_dir() for g in ['schedule','units','process']):
        probe=['python3','-B','oracle/join.py']
        result=json.loads(subprocess.check_output(probe))
        evidence['staging_probe']=dict(command=' '.join(probe),**result)
    sweep.sweep()
    evidence['mutations']=sweep.verify()
    evidence['passed']=True
    print('Trace checks completed',flush=True)

if __name__=='__main__':
    try:
        main()
    except Exception as e:
        evidence['failure']=str(e)
        raise
    finally:
        if not sys.argv[1:]:
            Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
