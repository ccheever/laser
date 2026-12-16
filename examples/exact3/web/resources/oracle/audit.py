"""Run kmutate in copies of the crate. Cache only matching inputs and results."""
import hashlib, os, subprocess, sys, json, re
from pathlib import Path as P
import check, pilot

out=P('oracle/mutations')
pins=out/'pins.json'
work=check.work
def digest(data):
    return hashlib.sha256(data).hexdigest()

def receipt(path,tests,fast):
    # Hash the actual expanded K, including the byte vectors and selected tests.
    providers=['text','types','plan_view','bytes','number_rows','diagnostic','sanitize','expr_print']
    files=[work/(s+'.lsrk') for s in providers]+[work/p.name for p in P('vendor/base/007').glob('*.lsrk')]
    return dict(pin=os.environ['K_PIN'],source=digest(path.read_bytes()),
        vectors=digest(tests.encode()),fast=digest(fast.encode()),
        providers=digest(b''.join(p.read_bytes() for p in sorted(set(files)))+P('oracle/adapter/siblings.lsrk').read_bytes()),
        scripts={p:digest(P('oracle/'+p).read_bytes()) for p in ['pilot.py','pilot.rs','audit.py','script.py','plans.py','shards.py','regions.py']},
        join=digest(P('oracle/check.py').read_bytes().split(b'def main():')[0]),
        results=digest((out/(path.stem+'.tsv')).read_bytes()))

def inputs(path,cases):
    names=re.findall(r'pub fn (web_resource\w+)\(',path.read_text())
    extra=P('oracle/guards')/path
    if extra.exists():
        cases=cases+['pub fn test_web_'+t for t in extra.read_text().split('pub fn test_web_')[1:]]
    focused=[t for t in cases if any(f+'(' in t for f in names)]
    assert focused,path
    return '\n'.join(cases),'\n'.join(focused)

def sweep():
    check.prepare()
    check.mode='audit'
    cases=check.vectors()
    pilot.build(work,check.run)
    env=dict(os.environ,RESOURCE_STAGE=str(work))
    prefix='if [ -n "$RESOURCE_SHELL_ENV" ]; then . "$RESOURCE_SHELL_ENV"; fi; exec "$RESOURCE_STAGE/pilot" "$RESOURCE_STAGE" '
    failures=[]
    for path in sorted(map(P,sys.argv[1:]) if sys.argv[1:] else P('.').glob('*.lsrk')):
        data=json.loads(pins.read_text()) if pins.exists() else {}
        tests,fast=inputs(path,cases)
        target=out/(path.stem+'.tsv')
        if target.exists() and data.get(path.stem)==receipt(path,tests,fast):
            print(path,'current',flush=True)
            continue
        (work/'all.k').write_text(tests)
        (work/'fast.k').write_text(fast)
        args=['kmutate',str(path),'--root','.','--max','40','--jobs','2','--timeout','1200','--seed','1',
              '--out',str(target.resolve()),'--fast',prefix+'fast.k','--run',prefix+'all.k']
        tmp=work/'result.tsv'
        tmp.unlink(missing_ok=True)
        args[args.index('--out')+1]=str(tmp)
        task=subprocess.run(args,env=env)
        if not tmp.exists(): raise SystemExit('baseline failed for '+str(path))
        target.write_bytes(tmp.read_bytes())
        data[path.stem]=receipt(path,tests,fast)
        pins.write_text(json.dumps(data,sort_keys=True,indent=2)+'\n')
        if task.returncode: failures.append(path.name)
    if failures: raise SystemExit('inspect '+str(failures))

if __name__=='__main__': sweep()
