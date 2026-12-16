"""Run in private scratch. Only publish a report for one consistent compiler."""
from pathlib import Path
import csv, hashlib, json, os, platform, re, shutil, subprocess, sys
from stage import work, overlay, stage, lower, oracle
from join_design import build, root, siblings, fingerprints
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
    compiled=run('library',[laser,'build','design.lsrk','--release','--lean','--static-lib','libdesign.a','--emit-abi','abi'])
    approved,sites=map(int,re.search(r'LEAN (\d+)/(\d+)',compiled).groups())
    return dict(approved=ok,total=total,residual=total-ok,
                linked=dict(approved=approved,total=sites,residual=sites-approved))

def check(source,rows):
    suite=source+replay(rows)
    (work/'parity.lsrk').write_text(suite)
    from test_report import checked_tests
    log=run('parity',[laser,'test','parity.lsrk','--json'])
    passed=checked_tests(log,'parity.lsrk')
    n=len(passed)
    suite=suite.replace('pub fn test_cl_design_', '@export_abi\npub fn test_cl_design_')
    (work/'suite.lsrk').write_text(suite)
    exports=re.findall(r'^(?:pub )?fn (test_(?:cl_design_|sc_)\w+)\(',suite,re.M)
    assert len(exports)==n and set(exports)==passed
    args=[laser,'build','suite.lsrk','--target=wasm32','--release','--lean']
    for name in exports:
        args+=['--wasm-export','laser_'+name]
    run('wasm',args)
    commands['wasm']=commands['wasm'].split(' --wasm-export')[0]+' --wasm-export laser_<each design and schema test>'
    print(run('node',['node',oracle/'wasm.js',str(n)]),flush=True)
    return dict(vectors=len(rows),tests=n,wasm=n)

def mutate(source,rows,selected=None):
    from sweep import sweep
    return sweep(work,source,rows,pin,commands,selected)

def base_snapshot():
    snapshots=root.parents[2]/'base/snapshot'
    latest=max(d for d in snapshots.iterdir() if d.is_dir() and d.name.isdigit())
    files={}
    for p in sorted((root.parent/'vendor/base').glob('*.lsrk')):
        contents=p.read_bytes()
        if contents!=(latest/p.name).read_bytes():
            sys.exit(f'{p.name} differs from published snapshot {latest.name}')
        files[p.name]=hashlib.sha256(contents).hexdigest()
    assert 'table.lsrk' in files
    print('base snapshot',latest.name,len(files),'matching files',flush=True)
    return dict(snapshot=latest.name,files=files)

mode=sys.argv[1:]
base=base_snapshot()
source=build(work)
modules=fingerprints(work)
verified=native(source)
if mode==['overflow']:
    from overflow import overflow
    overflow(run)
    sys.exit()
if mode==['generated']:
    from generated import generated
    print(generated(run))
    sys.exit()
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
    if mode in (['bench-fonts'],['bench-lookups']):
        from bench import fonts
        fonts(run,mode==['bench-lookups'])
        sys.exit()
    if mode==['bench']:
        from bench import bench
        bench(run)
        sys.exit()
    from harvest import harvest
    harvest(run,'reference')
rows=store.read_text().splitlines()+(oracle/'private.jsonl').read_text().splitlines()
evidence=dict(pin,base=base,imports=modules,host=platform.platform(),rustc=run('rustc',['rustc','--version']).strip(),
    compiler=run('compiler',[laser,'--version']).strip(),commands=commands,
    source_sha256=hashlib.sha256(source.encode()).hexdigest(),
    vectors_sha256=hashlib.sha256(store.read_bytes()+(oracle/'private.jsonl').read_bytes()).hexdigest(),rung1=verified)
assert pin['pins']['laser'] in evidence['compiler']
if mode[:1]==['mutate']:
    print(mutate(source,rows,mode[1:]))
    sys.exit()
evidence['rung2']=check(source,rows)
if mode==['replay']: sys.exit()
from overflow import overflow
evidence["rung2"]["overflow"]=overflow(run)
from generated import generated
evidence['rung2']['generated']=generated(run)
from integrate import integrate
from concurrent.futures import ThreadPoolExecutor
# Seeded copies never use the Cargo overlay or its ABI.
with ThreadPoolExecutor(max_workers=1) as worker:
    trials=worker.submit(mutate,source,rows)
    evidence['rung3']=integrate(run)
    evidence['rung2']['mutations']=trials.result()
from challenge import challenge
evidence['rung2']['challenge']=challenge(work,source,rows,pin)
evidence['rung2']['sampling']={name:dict(execution=commands['mutate_'+name].split()[0],
    compiler_rejected=sum(c['result']=='rejected' for c in record['cases'])) for name,record in json.loads((oracle/'mutations.json').read_text()).items()}
evidence['rung2']['faults']=json.loads((oracle/'faults.json').read_text())['refused']
evidence['rung2']['loans']=json.loads((work.parent/'lower_design_loans/evidence.json').read_text())
(oracle/'loans.json').write_text(json.dumps(evidence['rung2']['loans'],indent=2)+'\n')
assert base==base_snapshot()
assert source==build(work) and modules==fingerprints(work)
evidence['types_sha256']=hashlib.sha256((work/'types.lsrk').read_bytes()).hexdigest()
require_unchanged(pin,'design')
(root/'evidence.json').write_text(json.dumps(evidence,indent=2).replace(str(work),'$WORK')+'\n')
