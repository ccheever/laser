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
    parts=(root/'sources.txt').read_text().split()
    body='\n'.join((root/p).read_text() for p in parts)
    assert source.endswith(body)
    trial=work/'seed'
    trial.mkdir(exist_ok=True)
    for name in parts+siblings():
        shutil.copyfile((root if name in parts else work)/name,trial/name)
    (trial/'prefix').write_text(source[:-len(body)])

    action='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat prefix '+' '.join(parts)+' tests > trial.lsrk && "$LASER" test trial.lsrk'
    stats={}
    failures=[]
    # Update 6 preserves a sweep by implementation file and the exact
    # observations and test source it used. Record the original pin.
    store=oracle/'mutations.json'
    receipts=json.loads(store.read_text()) if store.exists() else {}
    def digest(data):
        return hashlib.sha256(data).hexdigest()
    for p in selected or reversed(parts):
        tag={'file_input':'document','forest':'walk classrows','visits':'read','conditions':'condition','mentions':'mentions','messages':'pkgerr','origins':'origin','index':'keys','read':'read','packages':'span base ns merge reference','retained':'retain carry','bind':'fold bind profiles','roles':'role admit mode','literals':'literals','scheme':'scheme','theme':'lint pins leaves kind number measure profile','scan':'words expr selected'}[Path(p).stem]
        chosen=[row for row in rows if (json.loads(row)[0] in (tag or '').split() if row.startswith('[') else p=="packages.lsrk")]
        assert chosen
        (trial/'tests').write_text(replay(chosen))
        table=work/(p+'.tsv')
        args=['kmutate',p,'--root','.','--seed','1121','--max','4','--out',table,'--run',action]
        inputs=dict(source=digest((root/p).read_bytes()),tests=digest((trial/'tests').read_bytes()),
                    vectors=digest('\n'.join(chosen).encode()))
        previous=receipts.get(p,{})
        if selected is None and all(previous.get(k)==v for k,v in inputs.items()):
            cases=previous['cases']
            commands['mutate_'+p]=previous['command']+' (recorded at '+previous['pin']+')'
        else:
            try:
                run('mutate_'+p,args,trial)
            except SystemExit as exc:
                print(str(exc),flush=True)
                failures.append(p)
                continue
            cases=list(csv.DictReader(table.open(),delimiter='\t'))
        assert len(cases)==4 and all(r['result']=='refused' and r['file']==p for r in cases)
        if ' (recorded at ' not in commands['mutate_'+p]:
            receipts[p]=dict(pin=pin['pins']['laser'],**inputs,
                command=commands['mutate_'+p].replace(str(work),'$WORK'),cases=cases)
            store.write_text(json.dumps(receipts,indent=2)+'\n')
        stats[p]=len(cases)
        print(p,stats[p],'mutations refused',flush=True)
    if failures: sys.exit("Failed mutation checks: "+", ".join(failures))
    return stats

mode=sys.argv[1:]
source=build(work)
modules=fingerprints(work)
verified=native(source)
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
    if mode==['bench']:
        from bench import bench
        bench(run)
        sys.exit()
    from harvest import harvest
    harvest(run,'reference')
rows=store.read_text().splitlines()+(oracle/'private.jsonl').read_text().splitlines()
evidence=dict(pin,imports=modules,host=platform.platform(),rustc=run('rustc',['rustc','--version']).strip(),
    compiler=run('compiler',[laser,'--version']).strip(),commands=commands,
    source_sha256=hashlib.sha256(source.encode()).hexdigest(),
    vectors_sha256=hashlib.sha256(store.read_bytes()+(oracle/'private.jsonl').read_bytes()).hexdigest(),rung1=verified)
assert pin['pins']['laser'] in evidence['compiler']
if mode[:1]==['mutate']:
    print(mutate(source,rows,mode[1:]))
    sys.exit()
evidence['rung2']=check(source,rows)
if mode==['replay']: sys.exit()
from generated import generated
evidence['rung2']['generated']=generated(run)
from integrate import integrate
from concurrent.futures import ThreadPoolExecutor
# Seeded copies never use the Cargo overlay or its ABI.
with ThreadPoolExecutor(max_workers=1) as worker:
    trials=worker.submit(mutate,source,rows)
    evidence['rung3']=integrate(run)
    evidence['rung2']['mutations']=trials.result()
assert source==build(work) and modules==fingerprints(work)
evidence['types_sha256']=hashlib.sha256((work/'types.lsrk').read_bytes()).hexdigest()
require_unchanged(pin,'design')
(root/'evidence.json').write_text(json.dumps(evidence,indent=2).replace(str(work),'$WORK')+'\n')
