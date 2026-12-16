"""One independent build and replay per seeded change, in kmutate's copy."""
from concurrent.futures import ThreadPoolExecutor
import csv
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys

def replay_copy():
    import native
    root=Path.cwd()
    log=Path(os.environ['CLI_MUTATION_LOG'])
    original=Path(os.environ['CLI_ORIGINAL'])
    a=original.read_text().splitlines()
    b=Path(original.name).read_text().splitlines()
    assert len(a)==len(b)
    changes=[(i,y.strip()) for i,(x,y) in enumerate(zip(a,b),1) if x!=y]
    assert len(changes)<=1
    def run(rung,name,args):
        if '--release' in args:
            args[args.index('--release')]='--dev'
        p=subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        if p.returncode or name=='wasm':
            result=dict(step=name,exit=p.returncode)
            if changes:
                result['line'],result['changed']=changes[0]
            failed=re.search('FAIL (test_cli_\\w+)',p.stdout)
            if failed:
                result['test']=failed[1]
                if 'ERR_SCRIPT_EXECUTION_TIMEOUT' in p.stdout:
                    result['timeout_ms']=10000
                elif 'RuntimeError:' in p.stdout:
                    result['trap']=True
            else:
                result['message']=p.stdout.strip()[:240]
            with log.open('a') as f:
                print(json.dumps(result),file=f)
        if p.returncode:
            sys.exit(1)
        return p.stdout
    native.wasm(root,root,os.environ['LASER'],run)

def retained_samples(files):
    # Opt in only when the caller can identify which files gained tests.
    # An ordinary checkout always runs the entire sweep.
    revision=os.environ.get('CLI_MODULES_AUDIT_FROM')
    if not revision:
        return {}
    commit=subprocess.check_output(['git','rev-parse','--verify',revision+'^{commit}'],text=True).strip()
    def previous(path):
        return subprocess.check_output(['git','show',commit+':./'+path])
    old=json.loads(previous('evidence.json'))
    assert old['exact3_pin']==os.environ['EXACT3_PIN']
    assert Path('oracle/vectors.tsv').read_bytes().startswith(previous('oracle/vectors.tsv'))
    changed=set(os.environ['CLI_MODULES_RESAMPLE'].split(','))
    assert changed and changed<=set(files)
    retained={}
    for record in old['rungs']['2']:
        if not record['name'].startswith('audit_'):
            continue
        name=record['name'][6:]
        if name in files and name not in changed and previous(name)==Path(name).read_bytes():
            assert record['baseline']['exit']==0 and record['results']
            record.setdefault('retained_from',commit)
            record.setdefault('compiler_pin',old['compiler_pin'])
            retained[name]=record
    return retained

def audit(w,code,replay,slots):
    root=w/'audit'
    root.mkdir(exist_ok=True)
    files=Path('sources.txt').read_text().splitlines()
    retained=retained_samples(files)
    own='\n'.join(Path(f).read_text() for f in files)
    assert code.endswith(own)
    for f in files:
        shutil.copyfile(f,root/f)
    for name in ['audit.py','native.py','wasm.js']:
        shutil.copyfile(Path('oracle')/name,root/name)
    (root/'prelude.lsrk').write_text(code[:-len(own)])
    (root/'suite.lsrk').write_text(replay)
    cmd='if [ -f "${LANE_ROOT:-}/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    cmd+='cat prelude.lsrk '+' '.join(files)+' suite.lsrk > tests.lsrk && exec python3 -B audit.py copy'
    def sample(f):
        if f in retained:
            print('retaining',f,retained[f]['compiler_pin'],flush=True)
            return retained[f]
        path=w/(f+'.tsv')
        path.unlink(missing_ok=True)
        log=w/(f+'.test.jsonl')
        log.unlink(missing_ok=True)
        args=['kmutate',f,'--root','.','--run',cmd,'--max','6','--seed','1','--timeout','240','--out',str(path)]
        env=dict(os.environ,CLI_MUTATION_LOG=str(log),CLI_ORIGINAL=str(root/f))
        with slots:
            print('sampling',f,flush=True)
            p=subprocess.run(args,cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (w/(f+'.log')).write_bytes(p.stdout)
        results=list(csv.DictReader(path.open(),delimiter='\t')) if path.exists() else []
        runs=[json.loads(line) for line in log.read_text().splitlines()] if log.exists() else []
        if not results or len(runs)!=len(results)+1 or runs[0]['exit']!=0:
            raise RuntimeError(f+' incomplete audit: '+p.stdout.decode(errors='replace')[-400:])
        # kmutate writes TSV in source order but executes in seed order.
        pending=runs[1:]
        for result in results:
            options=[r for r in pending if str(r['line'])==result['line'] and
                     (r['exit']==0)==(result['result']=='SURVIVED')]
            if len(options)>1:
                expected=result['source'].replace(result['was'],result['became'],1)
                options=[r for r in options if r['changed']==expected]
            if len(options)!=1:
                raise RuntimeError(str((result,options)))
            run=options[0]
            pending.remove(run)
            result['replay']=run
            if run['step']=='wasm' and run['exit'] and 'test' not in run:
                raise RuntimeError(str(result))
        return dict(name='audit_'+f,command=shlex.join(args).replace(str(w),'$WORK'),
                    cwd='$WORK/audit',compiler_pin=env['K_PIN'],exit=p.returncode,baseline=runs[0],results=results)
    with ThreadPoolExecutor(max_workers=4) as pool:
        yield from pool.map(sample,files)

if __name__=='__main__':
    if sys.argv[1:]==['copy']:
        replay_copy()
    else:
        import check
        import threading
        code,replay=check.stage()
        with (check.w/'audit.jsonl').open('w') as stream:
            for record in audit(check.w,code,replay,threading.Semaphore(4)):
                print(record['name'],[r['result'] for r in record['results']],flush=True)
                print(json.dumps(record),file=stream,flush=True)
