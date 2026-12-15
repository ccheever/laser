"""Run in private scratch. Only publish a report for one consistent compiler."""
from pathlib import Path
import csv, hashlib, json, os, platform, re, shutil, subprocess, sys
from stage import work, overlay, stage, lower, oracle
from join_design import build, root
from tool_identity import identity, require_unchanged
from design_replay import replay

if not __debug__:
    sys.exit('Checks require Python assertions')
laser=os.environ['LASER']
pin=identity()
commands={}
def run(name,args,cwd=work):
    cmd=list(map(str,args))
    commands[name]=' '.join(cmd).replace(str(oracle),'oracle').replace(laser,'laser')
    proc=subprocess.run(cmd,cwd=cwd,capture_output=True,text=True)
    log=proc.stdout+proc.stderr
    (work/(name+'.log')).write_text(log)
    if proc.returncode:
        sys.exit(name+' failed\n'+log[-3500:])
    return log

def native(source):
    (work/'design.lsrk').write_text(source)
    log=run('verify',[laser,'verify','design.lsrk','--lean'])
    ok,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',log).groups())
    run('library',[laser,'build','design.lsrk','--release','--lean','--static-lib','libdesign.a','--emit-abi','abi'])
    return dict(approved=ok,total=total,residual=total-ok)

def check(source,rows):
    suite=source+replay(rows)
    (work/'parity.lsrk').write_text(suite)
    log=run('parity',[laser,'test','parity.lsrk'])
    print(log[-350:],flush=True)
    passed,n=map(int,re.search(r'(\d+)/(\d+) passed',log).groups())
    assert n==passed and n>0 and '3-arm parity' in log
    suite=suite.replace('pub fn test_cl_design_', '@export_abi\npub fn test_cl_design_')
    (work/'suite.lsrk').write_text(suite)
    exports=re.findall(r'^(?:pub )?fn (test_(?:cl_design_|sc_)\w+)\(',suite,re.M)
    assert len(exports)==n
    args=[laser,'build','suite.lsrk','--target=wasm32','--release','--lean']
    for name in exports:
        args+=['--wasm-export','laser_'+name]
    run('wasm',args)
    commands['wasm']=commands['wasm'].split(' --wasm-export')[0]+' --wasm-export laser_<each design and schema test>'
    print(run('node',['node',oracle/'wasm.js',str(n)]),flush=True)
    return dict(vectors=len(rows),tests=n,wasm=n)

def mutate(source,rows,selected=None):
    parts=(root/'sources.txt').read_text().split()
    body='\n'.join((root/p).read_text() for p in parts)
    assert source.endswith(body)
    trial=work/'seed'
    trial.mkdir(exist_ok=True)
    for name in parts+['types.lsrk']:
        shutil.copyfile((work if name=='types.lsrk' else root)/name,trial/name)
    (trial/'prefix').write_text(source[:-len(body)])

    action='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat prefix '+' '.join(parts)+' tests > trial.lsrk && "$LASER" test trial.lsrk'
    stats={}
    failures=[]
    # Check the latest modules first. Keep only successes with the
    # same compiler, full implementation and exact generated test text.
    for p in selected or reversed(parts):
        tag={'packages':'span base ns merge reference','retained':'retain','bind':'fold bind profiles','roles':'role admit mode','literals':'literals','scheme':'scheme','theme':'pins leaves kind number measure profile','scan':'words expr selected'}[Path(p).stem]
        chosen=[row for row in rows if (json.loads(row)[0] in (tag or '').split() if row.startswith('[') else p=="packages.lsrk")]
        assert chosen
        (trial/'tests').write_text(replay(chosen))
        table=work/(p+'.tsv')
        args=['kmutate',p,'--root','.','--seed','1121','--max','4','--out',table,'--run',action]
        stamp=work/(p+'.stamp')
        key=hashlib.sha256(json.dumps([pin,source,(work/'types.lsrk').read_text(),
            (trial/'tests').read_text(),list(map(str,args))]).encode()).hexdigest()
        def fingerprint():
            return key+' '+hashlib.sha256(table.read_bytes()).hexdigest()
        if selected is None and table.exists() and stamp.exists() and stamp.read_text()==fingerprint():
            commands['mutate_'+p]=' '.join(map(str,args))+' (reused exact inputs)'
        else:
            stamp.unlink(missing_ok=True)
            try:
                run('mutate_'+p,args,trial)
            except SystemExit as exc:
                print(str(exc),flush=True)
                failures.append(p)
                continue
        cases=list(csv.DictReader(table.open(),delimiter='\t'))
        assert len(cases)==4 and all(r['result']=='refused' and r['file']==p for r in cases)
        stamp.write_text(fingerprint())
        stats[p]=len(cases)
        print(p,stats[p],'mutations refused',flush=True)
    if failures: sys.exit("Failed mutation checks: "+", ".join(failures))
    return stats

mode=sys.argv[1:]
source=build(work)
verified=native(source)
if mode==['integrate']:
    from integrate import integrate
    print(integrate(run))
    sys.exit()
if mode==['k-only']:
    print(verified)
    sys.exit()
store=oracle/'vectors.tsv'
if mode[:1] not in (['replay'],['mutate']):
    stage()
    if mode==['bench']:
        from bench import bench
        bench(run)
        sys.exit()
    from harvest import harvest
    harvest(run,'reference')
rows=store.read_text().splitlines()+(oracle/'private.jsonl').read_text().splitlines()
evidence=dict(pin,host=platform.platform(),rustc=run('rustc',['rustc','--version']).strip(),
    compiler=run('compiler',[laser,'--version']).strip(),commands=commands,
    source_sha256=hashlib.sha256(source.encode()).hexdigest(),
    vectors_sha256=hashlib.sha256(store.read_bytes()+(oracle/'private.jsonl').read_bytes()).hexdigest(),rung1=verified)
assert pin['pins']['laser'] in evidence['compiler']
if mode[:1]==['mutate']:
    print(mutate(source,rows,mode[1:]))
    sys.exit()
evidence['rung2']=check(source,rows)
if mode==['replay']: sys.exit()
from integrate import integrate
from concurrent.futures import ThreadPoolExecutor
# Seeded copies never use the Cargo overlay or its ABI.
with ThreadPoolExecutor(max_workers=1) as worker:
    trials=worker.submit(mutate,source,rows)
    evidence['rung3']=integrate(run)
    evidence['rung2']['mutations']=trials.result()
assert source==build(work)
evidence['types_sha256']=hashlib.sha256((work/'types.lsrk').read_bytes()).hexdigest()
require_unchanged(pin,'design')
(root/'evidence.json').write_text(json.dumps(evidence,indent=2).replace(str(work),'$WORK')+'\n')
